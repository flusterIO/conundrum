//! `<Template>` asks the host for a template, filled in, and reads it where it is.

use std::sync::{Arc, Once};

use conundrum_lang::{
    ecosystem::templates::template_provider::{
        FilledTemplate, TemplateProvider, TemplateProviderError, set_template_provider,
    },
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    },
    output::parsing_result::mdx_parsing_result::MdxParsingResult,
};

/// Stands in for the app. `DATA` in a template is the JSON it was given.
struct Host;

impl TemplateProvider for Host {
    fn fill(&self, id: String, data: String) -> Result<Option<FilledTemplate>, TemplateProviderError> {
        let text = match id.as_str() {
            "words" => "signed by *Ana*\n",
            "blocks" => "## Method\n\nDrop it.\n\n- one\n- two\n",
            "data" => "`DATA`",
            "logic" => "<Logic>\nlet inside = base + 1;\ninside * 10\n</Logic>\n",
            "equation" => "$$ {#inner}\nx = 1\n$$\n",
            "itself" => "before\n\n<Template id=\"itself\" />\n",
            "circle" => "<Template id=\"back\" />",
            "back" => "<Template id=\"circle\" />",
            "outer" => "Outer, <Template id=\"words\" />.",
            "unused" => {
                return Ok(Some(FilledTemplate { text: "plain".to_string(),
                                                warning: Some("The data isn't used.".to_string()) }));
            }
            "broken" => {
                return Err(TemplateProviderError::Failed { message: "The template uses <speed> on line 2.".to_string() });
            }
            _ => return Ok(None),
        };
        Ok(Some(FilledTemplate { text: text.replace("DATA", &data),
                                 warning: None }))
    }
}

fn compile_as(target: ConundrumCompileTarget, content: &str) -> MdxParsingResult {
    static HOST: Once = Once::new();
    HOST.call_once(|| set_template_provider(Arc::new(Host)));
    run_conundrum(ParseConundrumOptions { content: content.to_string(),
                                          trusted: true,
                                          target,
                                          ..Default::default() }).expect("Compiles")
}

fn html(content: &str) -> MdxParsingResult {
    compile_as(ConundrumCompileTarget::Html, content)
}

/// What the reader sees: the page without its tags, which split highlighted code into pieces.
fn shown_text(result: &MdxParsingResult) -> String {
    let mut in_tag = false;
    let text: String = result.content
                             .chars()
                             .filter(|c| {
                                 let shown = !in_tag && *c != '<';
                                 in_tag = if in_tag { *c != '>' } else { *c == '<' };
                                 shown
                             })
                             .collect();
    text.replace("&quot;", "\"").replace("&#34;", "\"")
}

fn details(result: &MdxParsingResult) -> String {
    result.warnings.iter().filter_map(|w| w.details.clone()).collect::<Vec<_>>().join("\n")
}

#[test]
fn shows_a_template_as_part_of_the_note() {
    let result = html("# Drag\n\n<Template id=\"blocks\" />\n\nAfter.\n");
    assert!(result.content.contains("Method") && result.content.contains("<li"), "{}", result.content);
    assert!(result.content.contains("After."), "{}", result.content);
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
}

#[test]
fn a_few_words_stay_in_their_line() {
    let result = html("The report, <Template id=\"words\" />, is done.\n");
    let paragraph = result.content.split("The report").nth(1).and_then(|rest| rest.split("</p>").next()).unwrap_or_default();
    assert!(paragraph.contains("Ana") && paragraph.contains("is done."), "{}", result.content);
}

#[test]
fn every_text_target_has_the_content() {
    for target in [ConundrumCompileTarget::Markdown,
                   ConundrumCompileTarget::PlainText,
                   ConundrumCompileTarget::Terminal,
                   ConundrumCompileTarget::Typst,
                   ConundrumCompileTarget::Latex]
    {
        let result = compile_as(target.clone(), "<Template id=\"blocks\" />\n\n<Template id=\"gone\" />\n");
        assert!(result.content.contains("Method") && result.content.contains("two"), "{target}: {}", result.content);
        assert!(result.content.contains("gone"), "{target}: {}", result.content);
    }
}

#[test]
fn data_is_json_with_the_notes_variables() {
    let result = html("<Logic>\nlet speeds = [1, 2.5];\n</Logic>\n\n<Template id=\"data\" data={#{ runs: speeds, name: \"cork\" }} />\n");
    let content = shown_text(&result);
    assert!(content.contains(r#"{"name":"cork","runs":[1,2.5]}"#), "{}", content);
    let without = shown_text(&html("<Template id=\"data\" />\n"));
    assert!(without.contains("{}"), "{}", without);
}

#[test]
fn a_table_is_a_list_of_its_rows() {
    let result = html("<Logic>\nimport \"table\" as table;\nlet t = table::from_csv(\"name,speed\\nsteel,9.8\\ncork,\");\n</Logic>\n\n<Template id=\"data\" data={#{ rows: t }} />\n");
    let content = shown_text(&result);
    assert!(content.contains(r#"{"rows":[{"name":"steel","speed":9.8},{"name":"cork","speed":null}]}"#),
            "{}\n{:?}",
            content,
            result.warnings);
}

#[test]
fn logic_is_shared_both_ways() {
    let result = html("<Logic>\nlet base = 4;\n</Logic>\n\n<Template id=\"logic\" />\n\n<Logic>\ninside + 100\n</Logic>\n");
    assert!(result.content.contains("50") && result.content.contains("105"), "{}", result.content);
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
}

#[test]
fn equations_are_numbered_with_the_notes() {
    let result = html("$$ {#first}\na\n$$\n\n<Template id=\"equation\" />\n\n$$ {#last}\nb\n$$\n");
    let number = |id: &str| result.eq_ref_map.get(id).map(|n| *n);
    assert_eq!((number("first"), number("inner"), number("last")), (Some(0), Some(1), Some(2)));
}

#[test]
fn templates_can_hold_templates_but_not_themselves() {
    let outer = html("<Template id=\"outer\" />\n");
    assert!(outer.content.contains("Outer") && outer.content.contains("Ana"), "{}", outer.content);
    for id in ["itself", "circle"] {
        let result = html(&format!("<Template id=\"{id}\" />\n\nAfter.\n"));
        assert!(details(&result).contains("would never end"), "{id}: {:?}", result.warnings);
        assert!(result.content.contains("After."), "{id}: {}", result.content);
    }
    // Twice in a row isn't a circle.
    assert!(html("<Template id=\"words\" /> and <Template id=\"words\" />\n").warnings.is_empty());
}

#[test]
fn problems_are_shown_where_the_template_would_be() {
    for (tag, expected) in [("<Template />", "Say which template"),
                            ("<Template id=\"gone\" />", "no template with the id `gone`"),
                            ("<Template id=\"broken\" />", "&lt;speed&gt; on line 2"),
                            ("<Template id=\"data\" data={[1, 2]} />", "`data` is a map"),
                            ("<Template id=\"data\" data=\"text\" />", "`data` is a map"),
                            ("<Template id=\"data\" data={nowhere} />", "nowhere")]
    {
        let result = html(&format!("{tag}\n\nAfter.\n"));
        assert!(result.content.contains(expected), "{tag}: {}", result.content);
        assert!(result.content.contains("After."), "{tag}: {}", result.content);
        assert_eq!(result.warnings.len(), 1, "{tag}: {:?}", result.warnings);
    }
}

#[test]
fn a_warning_doesnt_hide_the_template() {
    let result = html("<Template id=\"unused\" />\n");
    assert!(result.content.contains("plain"), "{}", result.content);
    assert!(details(&result).contains("isn't used"), "{:?}", result.warnings);
}
