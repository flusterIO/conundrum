//! `<Table>` compiles to the `<cdrm-table>` web component.

use conundrum_lang::lang::runtime::{
    run_conundrum::{ParseConundrumOptions, run_conundrum},
    state::parse_state::ConundrumCompileTarget,
};

fn compile(content: &str, target: ConundrumCompileTarget) -> String {
    run_conundrum(ParseConundrumOptions { content: content.to_string(),
                                          target,
                                          trusted: true,
                                          ..Default::default() }).expect("Compiles")
                                                                 .content
}

const NOTE: &str = "# Results\n\n<Table caption=\"Trials\" noFilter>\ntrial,speed (m/s)\n1,3.2\n2,4.1\n</Table>\n\nAfter the table.\n";

#[test]
fn table_compiles_to_the_web_component() {
    let html = compile(NOTE, ConundrumCompileTarget::Html);
    println!("{}", html);
    assert!(html.contains("<cdrm-table"), "{}", html);
    assert!(html.contains("caption=\"Trials\""), "{}", html);
    assert!(html.contains(" no-filter"), "{}", html);
    assert!(html.contains("trial,speed (m/s)&#10;1,3.2") || html.contains("trial,speed (m/s)\n1,3.2"), "{}", html);
    assert!(html.contains("After the table."), "{}", html);
}

#[test]
fn table_falls_back_to_markdown() {
    let md = compile(NOTE, ConundrumCompileTarget::Markdown);
    assert!(md.contains("| trial | speed (m/s) |"), "{}", md);
    assert!(md.contains("| 2 | 4.1 |"), "{}", md);
}

#[test]
fn empty_table_says_why() {
    let html = compile("<Table>\n</Table>\n", ConundrumCompileTarget::Html);
    assert!(html.contains("has no rows"), "{}", html);
}

/// An attribute, read back the way a browser would.
fn attribute(html: &str, name: &str) -> String {
    let opening = format!(" {name}=\"");
    let start = html.find(&opening).unwrap_or_else(|| panic!("No {name}: {html}")) + opening.len();
    let end = start + html[start..].find('"').unwrap();
    html[start..end].replace("&#34;", "\"").replace("&quot;", "\"").replace("&#38;", "&").replace("&amp;", "&")
}

#[test]
fn hide_names_the_columns_hidden_at_first() {
    for prop in ["hide={[\"b\", \"c d\"]}", "hide=\"b, c d\""] {
        let html = compile(&format!("<Table {prop}>\na,b,c d\n1,2,3\n</Table>\n"), ConundrumCompileTarget::Html);
        assert_eq!(attribute(&html, "hide"), "[\"b\",\"c d\"]", "{}", html);
        // They can be shown again, so their cells are still in the page.
        assert!(html.contains("1,2,3"), "{}", html);
    }
    assert!(!compile(NOTE, ConundrumCompileTarget::Html).contains(" hide="));
}

#[test]
fn hide_says_when_it_is_not_a_list_of_names() {
    let html = compile("<Table hide={[1, 2]}>\na,b\n1,2\n</Table>\n", ConundrumCompileTarget::Html);
    assert!(html.contains("should be a list of column names"), "{}", html);
}

#[test]
fn columns_names_the_only_columns() {
    for prop in ["columns={[\"c d\", \"a\"]}", "columns=\"c d, a\""] {
        let note = format!("<Table {prop}>\na,b,c d\n1,2,3\n4,5\n</Table>\n");
        assert_eq!(attribute(&compile(&note, ConundrumCompileTarget::Html), "columns"), "[\"c d\",\"a\"]");
        let markdown = compile(&note, ConundrumCompileTarget::Markdown);
        assert!(markdown.contains("| c d | a |\n| --- | --- |\n| 3 | 1 |\n|  | 4 |"), "{}", markdown);
        let text = compile(&note, ConundrumCompileTarget::PlainText);
        assert!(text.contains("c d\ta\n3\t1"), "{}", text);
    }
    assert!(!compile(NOTE, ConundrumCompileTarget::Html).contains(" columns="));
}

#[test]
fn columns_without_a_header_row_are_numbered() {
    let markdown = compile("<Table noHeader columns=\"Column 2\">\n1,2\n3,4\n</Table>\n", ConundrumCompileTarget::Markdown);
    assert!(markdown.contains("| Column 2 |\n| --- |\n| 2 |\n| 4 |"), "{}", markdown);
}

#[test]
fn columns_says_when_it_is_not_a_list_of_names() {
    let html = compile("<Table columns={[1, 2]}>\na,b\n1,2\n</Table>\n", ConundrumCompileTarget::Html);
    assert!(html.contains("should be a list of column names"), "{}", html);
}

mod library_datasets {
    use std::sync::{Arc, Once};

    use conundrum_lang::{
        ecosystem::datasets::{
            dataset_provider::{DatasetProvider, DatasetProviderError, DatasetSource, set_dataset_provider},
            dataset_registry::register_dataset_csv,
        },
        lang::runtime::{
            run_conundrum::{ParseConundrumOptions, run_conundrum},
            state::parse_state::ConundrumCompileTarget,
        },
    };

    /// Serves `tbl-hundred`: 100 rows of `n,sq`.
    struct HundredRows;

    impl DatasetProvider for HundredRows {
        fn dataset(&self, url: String) -> Result<Option<DatasetSource>, DatasetProviderError> {
            if url != "fluster-asset://dataset/tbl-hundred" {
                return Ok(None);
            }
            Ok(Some(DatasetSource { bytes: hundred_rows().into_bytes(),
                                    delimiter: ",".to_string(),
                                    has_header: true,
                                    version: "1".to_string() }))
        }
    }

    fn hundred_rows() -> String {
        let mut csv = String::from("n,sq\n");
        for i in 0..100 {
            csv.push_str(&format!("{},{}\n", i, i * i));
        }
        csv
    }

    fn install() {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
                set_dataset_provider(Arc::new(HundredRows));
                register_dataset_csv("tbl-pinned".to_string(), hundred_rows()).unwrap();
            });
    }

    fn compile(content: &str, target: ConundrumCompileTarget, library: bool) -> String {
        install();
        let mut options = ParseConundrumOptions { content: content.to_string(),
                                                  target,
                                                  trusted: true,
                                                  ..Default::default() };
        if library {
            options.ui_params.asset_base_url = Some("fluster-asset://".to_string());
        }
        run_conundrum(options).expect("Compiles").content
    }

    #[test]
    fn library_table_loads_by_url() {
        let html = compile("<Table data=\"run-4\" />\n", ConundrumCompileTarget::Html, true);
        assert!(html.contains("src=\"fluster-asset://dataset/run-4\""), "{}", html);
        assert!(html.contains("rows=\"20\""), "{}", html);
        assert!(!html.contains("csv="), "{}", html);
    }

    #[test]
    fn rows_overrides_default() {
        let html = compile("<Table data=\"run-4\" rows={50} />\n", ConundrumCompileTarget::Html, true);
        assert!(html.contains("rows=\"50\""), "{}", html);
    }

    #[test]
    fn inline_table_keeps_every_row() {
        let html = compile("<Table>\na,b\n1,2\n</Table>\n", ConundrumCompileTarget::Html, true);
        assert!(!html.contains("rows="), "{}", html);
    }

    #[test]
    fn inline_table_can_limit_rows() {
        let html = compile("<Table rows={1}>\na,b\n1,2\n3,4\n</Table>\n", ConundrumCompileTarget::Html, false);
        assert!(html.contains("rows=\"1\""), "{}", html);
    }

    #[test]
    fn dataset_table_without_library_truncates() {
        let html = compile("<Table data=\"tbl-pinned\" />\n", ConundrumCompileTarget::Html, false);
        assert!(html.contains("csv=\"n,sq&#10;0,0") || html.contains("csv=\"n,sq\n0,0"), "{}", html);
        assert!(html.contains("19,361"), "{}", html);
        assert!(!html.contains("20,400"), "{}", html);
    }

    #[test]
    fn plain_text_table_reads_first_rows() {
        let text = compile("<Table data=\"tbl-hundred\" />\n", ConundrumCompileTarget::PlainText, true);
        assert!(text.contains("19\t361"), "{}", text);
        assert!(!text.contains("20\t400"), "{}", text);
    }
}
