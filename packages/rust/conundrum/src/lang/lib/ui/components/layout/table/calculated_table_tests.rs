//! `<Table data={runs} sql={'…'} />` and tables shown by `Logic` blocks, through a whole compile.

use crate::{
    ecosystem::datasets::dataset_registry::{register_dataset_csv, remove_dataset},
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    },
    output::parsing_result::{asset_reference_result::AssetType, mdx_parsing_result::MdxParsingResult},
};

const BLOCK: &str = "<Logic>\nimport \"table\" as table;\nlet runs = table::read(\"NAME\");\nruns[\"double\"] = runs[\"v\"] * 2;\n</Logic>\n\n";

/// Compiles a note after [`BLOCK`], with a dataset of its own whose name replaces `NAME`.
fn compile(name: &str, note: &str, target: ConundrumCompileTarget) -> MdxParsingResult {
    let rows: String = (1..=30).map(|n| format!("{},{}\n", if n % 2 == 0 { "even" } else { "odd" }, n)).collect();
    register_dataset_csv(name.to_string(), format!("site,v\n{rows}")).unwrap();
    let result = run_conundrum(ParseConundrumOptions { content: format!("{BLOCK}{note}").replace("NAME", name),
                                                       target,
                                                       ..Default::default() });
    remove_dataset(name.to_string());
    result.unwrap()
}

fn markdown(name: &str, note: &str) -> String {
    compile(name, note, ConundrumCompileTarget::Markdown).content
}

fn html(name: &str, note: &str) -> String {
    compile(name, note, ConundrumCompileTarget::Html).content
}

#[test]
fn shows_a_table_from_a_block() {
    let shown = markdown("calc-a", "<Table data={runs} />");
    assert!(shown.contains("| site | v | double |") && shown.contains("| even | 20 | 40 |"), "{shown}");
    assert!(!shown.contains("| odd | 21 | 42 |"), "20 rows unless `rows` says otherwise: {shown}");
    let shown = markdown("calc-b", "<Table data={runs.filter(runs[\"v\"] > 28)} rows={1} columns={[\"double\"]} />");
    assert!(shown.contains("| double |") && shown.contains("| 58 |") && !shown.contains("| 60 |"), "{shown}");
    let page = html("calc-c", "<Table data={runs} hide={[\"double\"]} caption=\"All\" />");
    assert!(page.contains("cdrm-table") && page.contains("odd,19,38") && !page.contains("odd,21,42"), "{page}");
}

#[test]
fn shows_the_rows_a_query_gives() {
    let query = "SELECT site, SUM(v) AS total FROM self GROUP BY site ORDER BY total";
    for data in ["data=\"NAME\"", "data={runs}"] {
        let shown = markdown("calc-d", &format!("<Table {data} sql={{'{query}'}} />"));
        assert!(shown.contains("| odd | 225 |\n| even | 240 |"), "{data}: {shown}");
    }
    // Text values need backticks, and other datasets go by name.
    let shown = markdown("calc-e", "<Table data={runs} sql={`SELECT a.v FROM self a JOIN \"NAME\" b ON a.v = b.v WHERE a.site = 'odd' AND a.v > 28`} />");
    assert!(shown.contains("| 29 |"), "{shown}");
    let shown = markdown("calc-f", "<Table sql={'SELECT COUNT(*) AS n FROM \"NAME\"'} />");
    assert!(shown.contains("| 30 |"), "{shown}");
}

#[test]
fn says_what_is_wrong() {
    for (note, words) in [("<Table data={nothing} />", "nothing"),
                          ("<Table data={runs[\"v\"]} />", "should be a table"), ("<Table data={5} />", "not a number"), ("<Table data={runs} sql={5} />", "should be text"),
                          ("<Table data={runs} sql={'DROP TABLE self'} />", "only read"),
                          ("<Table data={runs} sql={`SELECT * FROM read_csv('/etc/hosts')`} />", "isn&#39;t allowed"),
                          ("<Table data={runs} sql={'SELECT * FROM \"no-such\"'} />", "no-such"),
                          ("<LinePlot x={runs} y={[1]} />", "is a table")]
    {
        let page = html("calc-g", note).replace("&#x27;", "&#39;");
        assert!(page.contains(words) || page.contains(&words.replace("&#39;", "'")), "{note}: {page}");
    }
}

#[test]
fn plots_take_columns() {
    let from_columns = html("calc-h", "<LinePlot x={runs[\"v\"]} y={runs[\"double\"]} />");
    let by_name = html("calc-h", "<LinePlot data=\"NAME\" x=\"v\" y=\"v\" />");
    assert!(from_columns.contains("cdrm-plot") && !from_columns.contains("is a table"), "{from_columns}");
    assert_eq!(from_columns.contains("cdrm-plot"), by_name.contains("cdrm-plot"));
}

#[test]
fn a_block_that_ends_in_a_table_shows_it() {
    let page = html("calc-i", "<Logic>\nruns\n</Logic>");
    assert!(page.contains("cdrm-logic-table") && page.contains("… 10 more rows"), "{page}");
    let short = html("calc-j", "<Logic>\nruns.head(2)\n</Logic>");
    assert!(short.contains("cdrm-logic-table") && !short.contains("more rows"), "{short}");
}

#[test]
fn a_note_lists_every_dataset_it_reads() {
    let result = compile("Calc-K", "<Table data={runs} sql={'SELECT * FROM self JOIN \"calc-other\" USING (v)'} />", ConundrumCompileTarget::Html);
    let names: Vec<&str> = result.assets.iter().filter(|a| a.asset_type == AssetType::Dataset).map(|a| a.id.as_str()).collect();
    assert_eq!(names, ["Calc-K", "calc-other"]);
}
