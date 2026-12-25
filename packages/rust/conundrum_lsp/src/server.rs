//! The Conundrum language server: snippet completions (see [`crate::snippets`]), Rhai completions,
//! including the modules a note imports (see [`crate::rhai_completion`] and
//! [`crate::rhai_modules`]), and Rhai errors (see [`crate::rhai_diagnostics`]), in `<Logic>` blocks
//! and arrow-function properties, and in `.rhai` modules.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::RwLock;
use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer, LspService, Server};

use conundrum_lang::{ecosystem::modules::builtin::reference::{ReferenceItem, ReferenceKind, array_reference, symbolic_reference}, parsers::conundrum::rhai::physical_constants};

use crate::rhai_completion::{self, RhaiFunction};
use crate::rhai_diagnostics::{import_errors, rhai_engine, rhai_errors, rhai_regions, whole_text};
use crate::rhai_modules::{self, ModuleMember};
use crate::snippets::{Snippet, enclosing_node_kinds, load_snippets, matching_snippets, parse};

/// An open file.
struct Document {
    text: String,
    /// A Rhai module, rather than a note.
    is_rhai: bool,
}

pub struct Backend {
    client: Client,
    documents: RwLock<HashMap<Url, Document>>,
    snippets: Vec<Snippet>,
    /// The engine notes run with, for checking their Rhai.
    engine: rhai::Engine,
    /// Everything registered on `engine`, for Rhai completion.
    engine_functions: Vec<RhaiFunction>,
    /// Whether positions are in UTF-8 bytes (negotiated) rather than LSP's default UTF-16 units.
    utf8_positions: RwLock<bool>,
    /// Off when the editor brings its own Conundrum snippets (Fluster does): the
    /// `{"snippets": false}` initialization option.
    snippets_enabled: AtomicBool,
}

impl Backend {
    pub fn new(client: Client, snippets: Vec<Snippet>) -> Self {
        let engine = rhai_engine();
        Self { client,
               documents: RwLock::new(HashMap::new()),
               snippets,
               engine_functions: rhai_completion::engine_functions(&engine),
               engine,
               utf8_positions: RwLock::new(false),
               snippets_enabled: AtomicBool::new(true) }
    }
}

/// Byte offsets of the start of `position`'s line and of `position` itself.
fn byte_offsets(text: &str, position: Position, utf8: bool) -> Option<(usize, usize)> {
    let mut line_start = 0;
    for _ in 0..position.line {
        line_start += text[line_start..].find('\n')? + 1;
    }
    let line_end = text[line_start..].find('\n').map(|i| line_start + i).unwrap_or(text.len());
    let line = &text[line_start..line_end];
    let wanted = position.character as usize;
    let mut units = 0;
    for (byte, c) in line.char_indices() {
        if units >= wanted {
            return Some((line_start, line_start + byte));
        }
        units += if utf8 { c.len_utf8() } else { c.len_utf16() };
    }
    Some((line_start, line_end))
}

/// The LSP position of a byte offset.
fn position_at(text: &str, byte: usize, utf8: bool) -> Position {
    let mut byte = byte.min(text.len());
    while !text.is_char_boundary(byte) {
        byte -= 1;
    }
    let before = &text[..byte];
    let line_start = before.rfind('\n').map(|i| i + 1).unwrap_or(0);
    Position::new(before.matches('\n').count() as u32, position_units(&before[line_start..], utf8))
}

fn position_units(text: &str, utf8: bool) -> u32 {
    if utf8 { text.len() as u32 } else { text.encode_utf16().count() as u32 }
}

impl Backend {
    /// Checks the document's Rhai and publishes the errors (an empty list clears old ones).
    async fn publish_diagnostics(&self, uri: Url, text: &str, is_rhai: bool, version: Option<i32>) {
        let utf8 = *self.utf8_positions.read().await;
        let regions = if is_rhai { vec![whole_text(text)] } else { parse(text).map(|tree| rhai_regions(&tree)).unwrap_or_default() };
        let diagnostics = rhai_errors(&self.engine, text, &regions)
                                     .into_iter()
                                     .chain(import_errors(text, &regions))
                                     .map(|error| Diagnostic { range: Range::new(position_at(text, error.start_byte, utf8),
                                                                                 position_at(text, error.end_byte, utf8)),
                                                               severity: Some(DiagnosticSeverity::ERROR),
                                                               source: Some("rhai".to_string()),
                                                               message: error.message,
                                                               ..Default::default() })
                                     .collect();
        self.client.publish_diagnostics(uri, diagnostics, version).await;
    }
}

/// A function to insert, with the cursor between its parentheses if it takes anything.
fn function_item(name: &str, signature: &str, detail: String, documentation: String, range: Range) -> CompletionItem {
    let call = if signature.contains("()") { format!("{}()$0", name) } else { format!("{}($0)", name) };
    CompletionItem { label: name.to_string(),
                     kind: Some(CompletionItemKind::FUNCTION),
                     detail: Some(detail),
                     documentation: Some(markdown(documentation)),
                     insert_text_format: Some(InsertTextFormat::SNIPPET),
                     text_edit: Some(CompletionTextEdit::Edit(TextEdit::new(range, call))),
                     ..Default::default() }
}

fn markdown(value: String) -> Documentation {
    Documentation::MarkupContent(MarkupContent { kind: MarkupKind::Markdown,
                                                 value })
}

/// A member of a module, or of a value one of its functions gave.
fn member_item(member: &ModuleMember, range: Range) -> CompletionItem {
    let detail = if member.on.is_empty() { member.signature.clone() } else { format!("{}: {}", member.on, member.signature) };
    let documentation = format!("```rhai\n{}\n```\n{}", member.signature, member.summary);
    if member.kind != ReferenceKind::Property {
        return function_item(&member.name, &member.signature, detail, documentation, range);
    }
    CompletionItem { label: member.name.clone(),
                     kind: Some(if member.on.is_empty() { CompletionItemKind::CONSTANT } else { CompletionItemKind::PROPERTY }),
                     detail: Some(detail),
                     documentation: Some(markdown(documentation)),
                     text_edit: Some(CompletionTextEdit::Edit(TextEdit::new(range, member.name.clone()))),
                     ..Default::default() }
}

/// Described functions that need no import.
fn built_in() -> impl Iterator<Item = &'static ReferenceItem> {
    symbolic_reference().iter().chain(array_reference())
}

/// `Const::`: the physical constants and the functions about them.
fn constant_items(range: Range) -> Vec<CompletionItem> {
    let mut items: Vec<CompletionItem> =
        physical_constants::PHYSICAL_CONSTANTS.iter()
                                              .map(|constant| CompletionItem {
                                                  label: constant.name.to_string(),
                                                  kind: Some(CompletionItemKind::CONSTANT),
                                                  detail: Some(if constant.unit.is_empty() {
                                                                   format!("{}", constant.value)
                                                               } else {
                                                                   format!("{} {}", constant.value, constant.unit)
                                                               }),
                                                  documentation: Some(Documentation::String(physical_constants::describe(constant))),
                                                  text_edit: Some(CompletionTextEdit::Edit(TextEdit::new(range, constant.name.to_string()))),
                                                  ..Default::default()
                                              })
                                              .collect();
    for (name, detail) in [("unit", "unit(name) -> String: the constant's SI unit"),
                           ("uncertainty", "uncertainty(name) -> f64: its standard uncertainty"),
                           ("describe", "describe(name) -> String: value, unit, uncertainty and source")] {
        items.push(CompletionItem { label: name.to_string(),
                                    kind: Some(CompletionItemKind::FUNCTION),
                                    detail: Some(detail.to_string()),
                                    insert_text_format: Some(InsertTextFormat::SNIPPET),
                                    text_edit: Some(CompletionTextEdit::Edit(TextEdit::new(range, format!("{}(\"$0\")", name)))),
                                    ..Default::default() });
    }
    items
}

impl Backend {
    /// What can be written at the cursor in Rhai. `sources` is all the code whose functions and
    /// imports count there.
    fn rhai_items(&self, sources: &[&str], before_cursor: &str, position: Position, utf8: bool) -> Option<Vec<CompletionItem>> {
        // The text before the cursor that an item replaces.
        let replacing = |typed: &str| {
            let start = Position { line: position.line,
                                   character: position.character.saturating_sub(position_units(typed, utf8)) };
            Range::new(start, position)
        };

        if let Some(typed) = rhai_modules::import_path_prefix(before_cursor) {
            let range = replacing(typed);
            return Some(rhai_modules::importable_modules().into_iter()
                                                          .map(|module| CompletionItem {
                                                              label: module.path.clone(),
                                                              kind: Some(CompletionItemKind::MODULE),
                                                              detail: Some(module.summary),
                                                              text_edit: Some(CompletionTextEdit::Edit(TextEdit::new(range, module.path))),
                                                              ..Default::default()
                                                          })
                                                          .collect());
        }

        if rhai_completion::in_text(before_cursor) {
            return None;
        }

        let prefix = rhai_completion::identifier_prefix(before_cursor);
        let range = replacing(prefix);
        let imports = rhai_modules::imported_modules(sources);

        if let Some(alias) = rhai_completion::module_before(before_cursor, prefix) {
            if let Some(path) = imports.get(alias) {
                return Some(rhai_modules::module_members(path).iter().map(|member| member_item(member, range)).collect());
            }
            // Nothing else follows a module's name.
            return (alias == physical_constants::MODULE_NAME).then(|| constant_items(range));
        }

        let mut items: Vec<CompletionItem> = Vec::new();
        let on_value = before_cursor[..before_cursor.len() - prefix.len()].strip_suffix('.');
        if let Some(value) = on_value {
            let number = rhai_completion::identifier_prefix(value);
            // `0.5` and `0..5` aren't about to call anything.
            if value.ends_with('.') || (!number.is_empty() && number.chars().all(|c| c.is_ascii_digit())) {
                return None;
            }
            // These come first: they belong to what the note imported.
            items.extend(rhai_modules::value_members(imports.values()).iter().map(|member| {
                let item = member_item(member, range);
                CompletionItem { sort_text: Some(format!("0{}", member.name)),
                                 ..item }
            }));
            items.extend(array_reference().iter().filter(|item| item.kind == ReferenceKind::Property).map(|item| {
                CompletionItem { sort_text: Some(format!("1{}", item.name())),
                                 ..member_item(&item.into(), range) }
            }));
        }

        let defined = rhai_completion::defined_functions(sources);
        let functions = defined.iter().chain(self.engine_functions.iter().filter(|f| !defined.iter().any(|d| d.name == f.name)));
        items.extend(functions.map(|function| {
            let signature = &function.signatures[0];
            // Rhai doesn't know what a function's arguments are called or what it's for.
            let described = built_in().find(|item| !function.from_note && item.name() == function.name);
            if let Some(item) = described {
                return CompletionItem { sort_text: Some(format!("1{}", function.name)),
                                        ..function_item(&function.name,
                                                        "",
                                                        item.signature.to_string(),
                                                        format!("```rhai\n{}\n```\n\n{}", item.signature, item.summary),
                                                        range) };
            }
            let detail = if function.from_note { format!("{} (defined here)", signature) } else { signature.clone() };
            CompletionItem { sort_text: Some(format!("1{}", function.name)),
                             ..function_item(&function.name,
                                             "",
                                             detail,
                                             format!("```rhai\n{}\n```", function.signatures.join("\n")),
                                             range) }
        }));
        if on_value.is_some() {
            return Some(items);
        }

        // `import "stats" as stats;`, found by typing `import` or the module's name.
        items.extend(rhai_modules::importable_modules().into_iter()
                                                       .filter(|module| !imports.values().any(|path| *path == module.path))
                                                       .map(|module| {
                                                           let statement = module.statement();
                                                           CompletionItem { label: statement.trim_end_matches(';').to_string(),
                                                                            kind: Some(CompletionItemKind::MODULE),
                                                                            detail: Some(module.summary),
                                                                            sort_text: Some(format!("2{}", module.path)),
                                                                            text_edit: Some(CompletionTextEdit::Edit(TextEdit::new(range, statement))),
                                                                            ..Default::default() }
                                                       }));
        items.extend(rhai_completion::keywords().iter().map(|keyword| CompletionItem {
            label: keyword.to_string(),
            kind: Some(CompletionItemKind::KEYWORD),
            sort_text: Some(format!("3{}", keyword)),
            text_edit: Some(CompletionTextEdit::Edit(TextEdit::new(range, keyword.to_string()))),
            ..Default::default()
        }));
        Some(items)
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, params: InitializeParams) -> Result<InitializeResult> {
        let utf8 = params.capabilities
                         .general
                         .as_ref()
                         .and_then(|general| general.position_encodings.as_ref())
                         .is_some_and(|encodings| encodings.contains(&PositionEncodingKind::UTF8));
        *self.utf8_positions.write().await = utf8;
        let snippets = params.initialization_options
                             .as_ref()
                             .and_then(|options| options.get("snippets"))
                             .and_then(|enabled| enabled.as_bool())
                             .unwrap_or(true);
        self.snippets_enabled.store(snippets, Ordering::Relaxed);
        Ok(InitializeResult { capabilities: ServerCapabilities {
                                  position_encoding: Some(if utf8 {
                                                              PositionEncodingKind::UTF8
                                                          } else {
                                                              PositionEncodingKind::UTF16
                                                          }),
                                  text_document_sync: Some(TextDocumentSyncCapability::Kind(TextDocumentSyncKind::FULL)),
                                  completion_provider: Some(CompletionOptions {
                                      // `*`, `_`, `=`, `>`: the menu opens for `**`, `__` and `=>` in math.
                                      trigger_characters: Some(["<", "\\", "@", ":", "$", "*", "_", "=", ">", ".", "\""].iter()
                                                                                                          .map(|c| c.to_string())
                                                                                                          .collect()),
                                      ..Default::default()
                                  }),
                                  ..Default::default()
                              },
                              server_info: Some(ServerInfo { name: "conundrum-lsp".to_string(),
                                                             version: Some(env!("CARGO_PKG_VERSION").to_string()) }) })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, format!("conundrum-lsp ready ({} snippets)", self.snippets.len()))
            .await;
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let document = params.text_document;
        let is_rhai = document.language_id == "rhai" || document.uri.path().ends_with(".rhai");
        self.publish_diagnostics(document.uri.clone(), &document.text, is_rhai, Some(document.version)).await;
        self.documents.write().await.insert(document.uri,
                                            Document { text: document.text,
                                                       is_rhai });
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        // Full sync: the last change is the whole document.
        if let Some(change) = params.content_changes.into_iter().last() {
            let uri = params.text_document.uri;
            let is_rhai = self.documents.read().await.get(&uri).is_some_and(|document| document.is_rhai);
            self.publish_diagnostics(uri.clone(), &change.text, is_rhai, Some(params.text_document.version)).await;
            self.documents.write().await.insert(uri,
                                                Document { text: change.text,
                                                           is_rhai });
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        self.documents.write().await.remove(&params.text_document.uri);
    }

    async fn completion(&self, params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let position = params.text_document_position.position;
        let documents = self.documents.read().await;
        let Some(document) = documents.get(&params.text_document_position.text_document.uri) else {
            return Ok(None);
        };
        let text = &document.text;
        let utf8 = *self.utf8_positions.read().await;
        let Some((line_start, cursor)) = byte_offsets(text, position, utf8) else {
            return Ok(None);
        };
        let before_cursor = &text[line_start..cursor];
        let tree = if document.is_rhai { None } else { parse(text) };

        let sources = match (document.is_rhai, tree.as_ref()) {
            (true, _) => Some(vec![text.as_str()]),
            (false, Some(tree)) if rhai_completion::in_rhai_region(tree, cursor) => Some(rhai_completion::logic_sources(text, tree)),
            _ => None,
        };
        if let Some(sources) = sources {
            let items = self.rhai_items(&sources, before_cursor, position, utf8);
            return Ok(items.map(|items| CompletionResponse::List(CompletionList { is_incomplete: false, items })));
        }
        // These only open the menu for Rhai: a sentence can end in either.
        let typed = params.context.and_then(|context| context.trigger_character);
        if matches!(typed.as_deref(), Some("." | "\"")) {
            return Ok(None);
        }

        if !self.snippets_enabled.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let kinds = tree.map(|tree| enclosing_node_kinds(&tree, cursor)).unwrap_or_default();

        let items = matching_snippets(&self.snippets, before_cursor, &kinds)
            .into_iter()
            .map(|m| {
                let start = Position { line: position.line,
                                       character: position.character.saturating_sub(position_units(m.replace, utf8)) };
                CompletionItem { label: m.snippet.label.clone(),
                                 kind: Some(CompletionItemKind::SNIPPET),
                                 detail: Some(m.snippet.detail.clone()),
                                 documentation: Some(Documentation::MarkupContent(MarkupContent {
                                     kind: MarkupKind::Markdown,
                                     value: format!("{}\n\n```\n{}\n```", m.snippet.detail, m.snippet.body),
                                 })),
                                 insert_text_format: Some(InsertTextFormat::SNIPPET),
                                 text_edit: Some(CompletionTextEdit::Edit(TextEdit::new(Range::new(start, position),
                                                                                        m.snippet.body.clone()))),
                                 // Snippets matching what was just typed come first: after `**` there's
                                 // no word to filter by, so every math snippet applies. An exact match
                                 // (`**`, `__`, `=>`, which Fluster expands as they're typed) is selected,
                                 // so Enter takes it.
                                 sort_text: Some(format!("{}{}", if m.replace.is_empty() { "1" } else { "0" }, m.snippet.label)),
                                 preselect: Some(m.replace == m.snippet.label),
                                 ..Default::default() }
            })
            .collect();
        // Which snippets apply depends on what's typed, so ask the editor to re-request.
        Ok(Some(CompletionResponse::List(CompletionList { is_incomplete: true, items })))
    }
}

/// Runs the server over stdin/stdout.
pub async fn run() {
    serve(tokio::io::stdin(), tokio::io::stdout()).await;
}

/// Runs the server over any byte streams, such as an in-memory pipe when the editor embeds the
/// server instead of starting it as a process (Fluster's Helix editor does, since iOS can't spawn
/// processes).
pub async fn serve<I, O>(input: I, output: O)
    where I: AsyncRead + Unpin,
          O: AsyncWrite
{
    let snippets = load_snippets().unwrap_or_else(|err| {
                                      eprintln!("conundrum-lsp: {err}");
                                      Vec::new()
                                  });
    let (service, socket) = LspService::new(|client| Backend::new(client, snippets));
    Server::new(input, output, socket).serve(service).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The labels offered at the `|` in a file.
    async fn offered(file: &str, marked: &str, typed: Option<&str>) -> Vec<String> {
        let at = marked.find('|').unwrap();
        let line = marked[..at].matches('\n').count() as u32;
        let character = marked[..at].rsplit('\n').next().unwrap().len() as u32;
        let uri = Url::parse(&format!("file:///{file}")).unwrap();
        let (service, _socket) = LspService::new(|client| Backend::new(client, load_snippets().unwrap()));
        let backend = service.inner();
        backend.documents.write().await.insert(uri.clone(),
                                               Document { text: marked.replacen('|', "", 1),
                                                          is_rhai: file.ends_with(".rhai") });
        let params = CompletionParams { text_document_position: TextDocumentPositionParams::new(TextDocumentIdentifier::new(uri),
                                                                                                Position::new(line, character)),
                                        work_done_progress_params: Default::default(),
                                        partial_result_params: Default::default(),
                                        context: typed.map(|c| CompletionContext { trigger_kind: CompletionTriggerKind::TRIGGER_CHARACTER,
                                                                                   trigger_character: Some(c.to_string()) }) };
        match backend.completion(params).await.unwrap() {
            Some(CompletionResponse::List(list)) => list.items.into_iter().map(|item| item.label).collect(),
            _ => Vec::new(),
        }
    }

    fn has(offered: &[String], label: &str) -> bool {
        offered.iter().any(|o| o == label)
    }

    #[tokio::test]
    async fn completes_what_a_note_imports() {
        // The only test that sets these: they're shared by the whole process.
        rhai_modules::set_user_modules([("fluster/lab".to_string(), "fn gravity(slope) { 2.0 * slope }".to_string())]);

        let names = offered("a.cdrm", "<Logic>\nimport \"|\" as x;\n</Logic>\n", Some("\"")).await;
        assert!(has(&names, "stats") && has(&names, "fluster/lab"), "{names:?}");

        let functions = offered("a.cdrm", "<Logic>\nimport \"stats\" as s;\n</Logic>\n\n<Logic>\ns::me|\n</Logic>\n", None).await;
        assert!(has(&functions, "median") && !has(&functions, "sin"), "{functions:?}");

        let own = offered("a.cdrm", "<Logic>\nimport \"fluster/lab\" as lab;\nlab::|\n</Logic>\n", Some(":")).await;
        assert_eq!(own, ["gravity"]);

        let methods = offered("a.cdrm", "<Logic>\nimport \"table\" as table;\nlet t = 1;\nt.|\n</Logic>\n", Some(".")).await;
        assert!(has(&methods, "head") && has(&methods, "rows") && !has(&methods, "eigen") && !has(&methods, "let"), "{methods:?}");

        let whole = offered("a.cdrm", "<Logic>\nimp|\n</Logic>\n", None).await;
        assert!(has(&whole, "import \"table\" as table") && has(&whole, "import \"fluster/lab\" as lab"), "{whole:?}");
        assert!(has(&whole, "import"), "{whole:?}");
    }

    #[tokio::test]
    async fn completes_code_from_symbolic_math() {
        let names = offered("a.cdrm", "<Logic>\nlet x = sym(\"x\");\nsin(x).to_nu|\n</Logic>\n", None).await;
        assert!(has(&names, "to_numpy") && has(&names, "to_numpy_fn"), "{names:?}");
        let names = offered("a.cdrm", "<Logic>\nrat|\n</Logic>\n", None).await;
        assert!(has(&names, "rational"), "{names:?}");
    }

    /// Everything described is registered, so nothing described is a mistake.
    #[test]
    fn the_symbolic_reference_describes_real_functions() {
        let registered = rhai_completion::engine_functions(&rhai_engine());
        for item in symbolic_reference() {
            assert!(registered.iter().any(|f| f.name == item.name()), "{}", item.name());
        }
    }

    #[tokio::test]
    async fn completes_arrays_without_an_import() {
        let names = offered("a.cdrm", "<Logic>\nlet a = arr|\n</Logic>\n", None).await;
        assert!(has(&names, "array"), "{names:?}");
        let names = offered("a.cdrm", "<Logic>\nlet a = array(\"x\");\na.sh|\n</Logic>\n", None).await;
        assert!(has(&names, "shape") && has(&names, "reshape"), "{names:?}");
    }

    /// Everything described is registered, so nothing described is a mistake.
    #[test]
    fn the_array_reference_describes_real_functions() {
        let engine = rhai_engine();
        let registered = rhai_completion::engine_functions(&engine);
        let signatures = engine.gen_fn_signatures(true);
        for item in array_reference() {
            let found = match item.kind {
                ReferenceKind::Property => signatures.iter().any(|s| s.contains(&format!("get${}(", item.name()))),
                _ => registered.iter().any(|f| f.name == item.name()),
            };
            assert!(found, "{}", item.name());
        }
    }

    /// And everything that works on an array is described.
    #[test]
    fn every_array_function_is_described() {
        let described: Vec<&str> = array_reference().iter().map(|item| item.name()).collect();
        let signatures = rhai_engine().gen_fn_signatures(false);
        let on_arrays: Vec<&String> = signatures.iter().filter(|s| s.contains("NDArray") || s.contains("NdArray")).collect();
        assert!(on_arrays.len() > 30, "{on_arrays:?}");
        for signature in on_arrays {
            let name = signature.split('(').next().unwrap_or_default().trim_start_matches("fn ").trim_start_matches("get$").trim();
            let named = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !["to_string", "to_debug"].contains(&name);
            assert!(!named || described.contains(&name), "`{name}` isn't in the reference: {signature}");
        }
    }

    #[tokio::test]
    async fn completes_in_a_module_file() {
        let functions = offered("lab.rhai", "import \"linear_algebra\" as la;\nfn f(m) { la::|", Some(":")).await;
        assert!(has(&functions, "matrix"), "{functions:?}");
        let own = offered("lab.rhai", "fn half(x) { x / 2 }\nha|", None).await;
        assert!(has(&own, "half"), "{own:?}");
    }

    #[tokio::test]
    async fn stays_quiet_in_prose_strings_and_numbers() {
        for (text, typed) in [("The end.|\n", "."), ("She said \"|\n", "\""), ("<Logic>\nprint(\"The end.|\")\n</Logic>\n", "."),
                              ("<Logic>\nlet a = 0.|\n</Logic>\n", "."), ("<Logic>\nnothing::|\n</Logic>\n", ":")]
        {
            let items = offered("a.cdrm", text, Some(typed)).await;
            assert!(items.is_empty(), "{text}: {items:?}");
        }
    }

    #[test]
    fn position_at_counts_lines_and_units() {
        let text = "a\né𝑥b";
        assert_eq!(position_at(text, 8, false), Position::new(1, 3));
        assert_eq!(position_at(text, 8, true), Position::new(1, 6));
        assert_eq!(position_at(text, 99, false), Position::new(1, 4));
    }

    #[test]
    fn byte_offsets_count_utf16_units() {
        let text = "a\né𝑥b";
        // `𝑥` is two UTF-16 units: character 3 is right before `b`.
        assert_eq!(byte_offsets(text, Position::new(1, 3), false), Some((2, 2 + 2 + 4)));
        assert_eq!(byte_offsets(text, Position::new(1, 6), true), Some((2, 2 + 2 + 4)));
    }
}
