use conundrum_lang::{
    embedded::in_content_documentation_id::InContentDocumentationId,
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::{conundrum_error_variant::ConundrumErrorVariant, parse_state::ConundrumCompileTarget},
    },
    output::general::component_constants::{
        auto_inserted_component_name::AutoInsertedComponentName, component_names::EmbeddableComponentName,
    },
    testing::get_test_content::get_test_content,
};
use strum::IntoEnumIterator;
mod documentation;
mod modifier_tests;
mod parser_tests;
mod render_tests;

#[tokio::test]
async fn runs_conundrum() {
    let test_content = get_test_content("full_test.mdx");

    let opts = ParseConundrumOptions { note_id: None,
                                       content: test_content,
                                       modifiers: Vec::new(),
                                       hide_components: Vec::new(),
                                       ..Default::default() };

    let res = run_conundrum(opts).expect("Returns a valid result when vald input was provided.");

    print!("{}", res.content);
    assert!(!&res.content.is_empty(), "Conundrum response is not empty.");

    assert!(!res.dictionary_entries.is_empty(),
            "Finds a dictionary entry when one is present and appends it to the return data.");

    assert!(res.content.contains("cdrm-dict-entry"), "Conundrum parses DictionaryEntry components");
    assert!(res.content.contains("<cdrm-note-link>"), "Conundrum parses NoteLink components");
    assert!(res.content.contains("data-cdrm-cit-key=\"myCitation\""), "Conundrum parses FlusterCitation components");
    assert!(res.content.contains("data-cdrm-tag-body"), "Conundrum parses AutoInsertedTag components");

    assert!(res.content.contains("Can you help me summarize this note please?"), "Conundrum shows AI requests");

    assert!(res.outgoing_links.iter().any(|x| x.link_to_note_id == "testNoteId"), "Finds nested outgoing links.");

    // assert!(res.content.contains("<FlusterCitation"))

    // insta::assert_snapshot!(&res.content);
}

#[tokio::test]
async fn conundrum_parses_documentation_requests() {
    let names = EmbeddableComponentName::iter().map(|name| name.to_string())
                                               .chain(InContentDocumentationId::iter().map(|id| id.to_string()));
    let requests = std::sync::Mutex::new(names.flat_map(|name| [format!("{name}?"), format!("{name}??")]));
    let next = || requests.lock().unwrap().next();
    // Each compiles a page of help, about a second in a debug build, so they share the cores.
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            scope.spawn(|| {
                     while let Some(request) = next() {
                         let page = run_conundrum(ParseConundrumOptions { content: format!("# My markdown\n\n{request}"),
                                                                          ..Default::default() })
                                    .unwrap_or_else(|e| panic!("`{request}` compiles: {e:?}"))
                                    .content;
                         // The help is a whole page of its own inside this one. Without it there's one container.
                         assert_eq!(page.matches("cdrm-body-container").count(), 2, "`{request}` shows its help");
                     }
                 });
        }
    });
}

fn options(content: &str, target: ConundrumCompileTarget) -> ParseConundrumOptions {
    ParseConundrumOptions { content: content.to_string(),
                            trusted: true,
                            target,
                            ..Default::default() }
}

/// The app links a note to its sources by these.
#[test]
fn cited_sources_are_listed_once_in_order() {
    let note = "As shown [[cite:noether_1918]].\n\n- A list, [[cite:einstein_1905]]\n\n> And again [[cite:noether_1918]]\n";
    for target in [ConundrumCompileTarget::Html, ConundrumCompileTarget::Markdown] {
        let result = run_conundrum(options(note, target)).expect("Compiles");
        assert_eq!(result.ordered_citation_keys, ["noether_1918", "einstein_1905"]);
    }
}

#[test]
fn broken_front_matter_is_an_error() {
    let result = run_conundrum(options("---\ntitle: [unclosed\n---\n\n# Broken\n", ConundrumCompileTarget::Html));
    assert!(matches!(result, Err(ConundrumErrorVariant::FrontMatterError)), "{:?}", result.map(|r| r.content));
}

#[test]
fn code_keeps_its_blank_lines() {
    let note = "Text\n\n```python\nimport numpy\n\n\ndef g(x):\n    return x\n```\n\n\n\nMore\n";
    let content = run_conundrum(options(note, ConundrumCompileTarget::Markdown)).expect("Compiles").content;
    assert!(content.contains("import numpy\n\n\ndef g(x):"), "{content}");
    assert!(!content.contains("\n\n\nMore"), "{content}");
}
