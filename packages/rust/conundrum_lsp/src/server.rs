//! The Conundrum language server: snippet completions (see [`crate::snippets`]) and Rhai errors in
//! `<Logic>` blocks and arrow-function properties (see [`crate::rhai_diagnostics`]).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::RwLock;
use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer, LspService, Server};

use conundrum_lang::parsers::conundrum::rhai::physical_constants;

use crate::rhai_completion::{self, RhaiFunction};
use crate::rhai_diagnostics::{rhai_engine, rhai_errors};
use crate::snippets::{Snippet, enclosing_node_kinds, load_snippets, matching_snippets, parse};

pub struct Backend {
    client: Client,
    documents: RwLock<HashMap<Url, String>>,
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
    async fn publish_diagnostics(&self, uri: Url, text: &str, version: Option<i32>) {
        let utf8 = *self.utf8_positions.read().await;
        let diagnostics = parse(text).map(|tree| rhai_errors(&self.engine, text, &tree))
                                     .unwrap_or_default()
                                     .into_iter()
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
                                      trigger_characters: Some(["<", "\\", "@", ":", "$", "*", "_", "=", ">"].iter()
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
        self.publish_diagnostics(document.uri.clone(), &document.text, Some(document.version)).await;
        self.documents.write().await.insert(document.uri, document.text);
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        // Full sync: the last change is the whole document.
        if let Some(change) = params.content_changes.into_iter().last() {
            let uri = params.text_document.uri;
            self.publish_diagnostics(uri.clone(), &change.text, Some(params.text_document.version)).await;
            self.documents.write().await.insert(uri, change.text);
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        self.documents.write().await.remove(&params.text_document.uri);
    }

    async fn completion(&self, params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let position = params.text_document_position.position;
        let documents = self.documents.read().await;
        let Some(text) = documents.get(&params.text_document_position.text_document.uri) else {
            return Ok(None);
        };
        let utf8 = *self.utf8_positions.read().await;
        let Some((line_start, cursor)) = byte_offsets(text, position, utf8) else {
            return Ok(None);
        };
        let before_cursor = &text[line_start..cursor];
        let tree = parse(text);

        if let Some(tree) = tree.as_ref().filter(|tree| rhai_completion::in_rhai_region(tree, cursor)) {
            let prefix = rhai_completion::identifier_prefix(before_cursor);
            let start = Position { line: position.line,
                                   character: position.character.saturating_sub(position_units(prefix, utf8)) };
            let range = Range::new(start, position);

            // `Const::` lists the physical constants and the module's functions.
            if rhai_completion::module_before(before_cursor, prefix) == Some(physical_constants::MODULE_NAME) {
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
                return Ok(Some(CompletionResponse::List(CompletionList { is_incomplete: false, items })));
            }

            let note_functions = rhai_completion::note_functions(text, tree);
            let functions = note_functions.iter().chain(self.engine_functions.iter().filter(|f| {
                                                                   !note_functions.iter().any(|n| n.name == f.name)
                                                               }));
            let mut items: Vec<CompletionItem> =
                functions.map(|function| CompletionItem { label: function.name.clone(),
                                                          kind: Some(CompletionItemKind::FUNCTION),
                                                          detail: Some(if function.from_note {
                                                                           format!("{} (this note)", function.signatures[0])
                                                                       } else {
                                                                           function.signatures[0].clone()
                                                                       }),
                                                          documentation: Some(Documentation::MarkupContent(MarkupContent {
                                                              kind: MarkupKind::Markdown,
                                                              value: format!("```rhai\n{}\n```", function.signatures.join("\n")),
                                                          })),
                                                          insert_text_format: Some(InsertTextFormat::SNIPPET),
                                                          text_edit: Some(CompletionTextEdit::Edit(TextEdit::new(range,
                                                                                                                 format!("{}($0)", function.name)))),
                                                          ..Default::default() })
                         .collect();
            items.extend(rhai_completion::keywords().iter().map(|keyword| CompletionItem {
                label: keyword.to_string(),
                kind: Some(CompletionItemKind::KEYWORD),
                text_edit: Some(CompletionTextEdit::Edit(TextEdit::new(range, keyword.to_string()))),
                ..Default::default()
            }));
            return Ok(Some(CompletionResponse::List(CompletionList { is_incomplete: false, items })));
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
