//! `<KanbanBoard>`, `<KanbanList>` and `<KanbanCard>` compile to elements with a URL for the host
//! (`docs/provider_api.md`).

use conundrum_lang::{
    lang::runtime::run_conundrum::{ParseConundrumOptions, run_conundrum},
    output::{general::component_constants::component_names::EmbeddableComponentName,
             parsing_result::mdx_parsing_result::MdxParsingResult},
};

const KINDS: [(&str, &str); 3] = [("KanbanBoard", "board"), ("KanbanList", "list"), ("KanbanCard", "card")];

fn compile(content: &str, base: Option<&str>) -> MdxParsingResult {
    let mut options = ParseConundrumOptions { content: content.to_string(),
                                              trusted: true,
                                              ..Default::default() };
    options.ui_params.asset_base_url = base.map(str::to_string);
    run_conundrum(options).expect("Compiles")
}

#[test]
fn each_kind_asks_the_host_for_its_own_id() {
    for (tag, kind) in KINDS {
        let html = compile(&format!("<{tag} id=\"free body\" />\n"), Some("fluster-asset://")).content;
        assert!(html.contains(&format!("<cdrm-kanban-{kind} ")), "{html}");
        assert!(html.contains(&format!("href=\"fluster-asset://kanban/{kind}/free%20body\"")), "{html}");
        assert!(html.contains("reference=\"free body\""), "{html}");
        assert!(html.contains(&format!("Kanban {kind}: free body")), "{html}");
    }
}

#[test]
fn a_missing_id_says_what_to_write() {
    for (tag, _) in KINDS {
        for props in ["", " id=\"\"", " id=\"  \""] {
            let result = compile(&format!("<{tag}{props} />\n"), Some("fluster-asset://"));
            assert!(result.content.contains("cdrm-kanban-missing"), "{}", result.content);
            assert!(result.content.contains("href=\"\""), "{}", result.content);
            assert!(result.warnings.iter().any(|w| w.msg == tag), "{tag}{props}: {:?}", result.warnings);
        }
    }
}

#[test]
fn without_a_library_the_note_still_compiles() {
    let result = compile("Before\n\n<KanbanCard id=\"inertia\" />\n\nAfter\n", None);
    assert!(result.content.contains("Kanban card: inertia"), "{}", result.content);
    assert!(result.content.contains("After"), "{}", result.content);
    assert!(result.warnings.iter().any(|w| w.msg == "KanbanCard"), "{:?}", result.warnings);
}

#[test]
fn an_id_cant_break_out_of_its_attribute() {
    let html = compile("<KanbanCard id={\"a\\\"><script>x</script>\"} />\n", Some("fluster-asset://")).content;
    assert!(!html.contains("<script>x"), "{html}");
}

#[test]
fn takes_sizable_properties() {
    let plain = compile("<KanbanBoard id=\"a\" />\n", Some("fluster-asset://")).content;
    let sized = compile("<KanbanBoard id=\"a\" maxHeight=\"large\" />\n", Some("fluster-asset://")).content;
    assert_ne!(plain, sized);
}

#[test]
fn every_name_has_an_id() {
    for name in [EmbeddableComponentName::KanbanBoard, EmbeddableComponentName::KanbanList, EmbeddableComponentName::KanbanCard] {
        assert!(name.to_component_id().to_string().starts_with("kanban-"));
    }
}
