//! `<Table>`: an interactive table from CSV, rendered in the browser by the `<cdrm-table>`
//! web component (`conundrum_ts/src/web_components/table`).
//!
//! ```tsx
//! <Table caption="Trials">
//! trial,speed (m/s)
//! 1,3.2
//! 2,4.1
//! </Table>
//! ```
//!
//! Or from a dataset registered with the note (the same ones `<Plot data="…">` uses):
//!
//! ```tsx
//! <Table data="experiment_1" />
//! ```
//!
//! Or a table a `<Logic>` block made, or the rows an SQL query gives (`self` is the table in
//! `data`):
//!
//! ```tsx
//! <Table data={runs} sql={'SELECT site, v FROM self WHERE v > 10'} />
//! ```
//!
//! Its children are taken as written, not parsed as Conundrum
//! ([`EmbeddableComponentId::takes_raw_children`]).

use askama::Template;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;
use winnow::error::ErrMode;

use crate::{
    lang::lib::ui::components::academic::plotting::plot_core::plot_data::get_number,
    ecosystem::datasets::dataset_registry::{dataset_for, missing_dataset_message},
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{
            component_trait::ConundrumComponent, layout::table::table_html_templ::TableHtmlTemplate,
        },
        runtime::{
            state::{
                conundrum_error::ConundrumError,
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
                parse_state::ConundrumCompileTarget,
            },
            traits::{
                conundrum_input::ArcState, fluster_component_result::ConundrumComponentResult,
                html_js_component_result::HtmlJsComponentResult,
                markdown_component_result::MarkdownComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    output::{
        general::component_constants::{any_component_id::AnyComponentName, component_names::EmbeddableComponentName},
        parsing_result::asset_reference_result::AssetType,
    },
    parsers::conundrum::logic::{lambda::LogicExpression, object::object::ConundrumObject, token::ConundrumLogicToken},
};

#[allow(unused_imports)]
use crate::output::general::component_constants::component_ids::EmbeddableComponentId;

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct TableComponent {
    /// The CSV text: the children as written, or the dataset's rows.
    pub csv: String,
    pub caption: Option<String>,
    /// A one-character delimiter. Detected by the web component when absent.
    pub delimiter: Option<String>,
    pub no_header: bool,
    pub no_filter: bool,
    /// Names of the only columns the table has, in the order they're shown. Every column when empty.
    /// Unlike `hide`, the reader can't show the others.
    pub columns: Vec<String>,
    /// Names of the columns hidden at first. The reader can show them from the Columns menu.
    pub hide: Vec<String>,
    /// The most rows to show. 20 for a dataset ([`DEFAULT_DATASET_TABLE_ROWS`]); every row for CSV
    /// written in the note unless set.
    pub rows: Option<u32>,
    /// The dataset's name, for `data="…"` tables.
    pub data: Option<String>,
    /// Where the browser loads the dataset from, when the host has an asset library: the table
    /// isn't embedded in the page, and `<cdrm-table>` reads only its first `rows` rows.
    pub src: Option<String>,
    /// A problem with the properties, shown instead of the table.
    pub prop_error: Option<String>,
}

/// Quotes a cell when it holds a comma, quote or line break (RFC 4180).
fn csv_cell(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// How many rows a `data="…"` table shows unless `rows` says otherwise.
pub const DEFAULT_DATASET_TABLE_ROWS: u32 = 20;

/// A dataset as CSV text, header row first, with at most `max_rows` rows.
fn dataset_csv(state: &ArcState, name: &str, max_rows: usize) -> Result<String, String> {
    let registered = dataset_for(state, name).ok_or_else(|| missing_dataset_message(state, name))?;
    let columns = &registered.dataset.columns;
    let rows = registered.dataset.row_count().min(max_rows);
    let mut lines = vec![
        columns
            .iter()
            .map(|c| csv_cell(&c.name))
            .collect::<Vec<_>>()
            .join(","),
    ];
    for row in 0..rows {
        lines.push(
            columns
                .iter()
                .map(|c| csv_cell(c.values.get(row).map(String::as_str).unwrap_or("")))
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    Ok(lines.join("\n"))
}

/// The expression in a property, `runs` in `data={runs}`, when it isn't plain text, or why a
/// property couldn't be read.
fn expression(props: &ConundrumObject, key: &str) -> Option<LogicExpression> {
    match props.data.get(key)?.value() {
        ParsedElement::Logic(ConundrumLogicToken::Expression(e)) => Some(e.clone()),
        _ => None,
    }
}

/// What `data` holds, when it can't be a table: `data={runs["v"]}` is a list.
fn not_a_table(value: &ParsedElement) -> Option<&'static str> {
    match value {
        ParsedElement::Logic(ConundrumLogicToken::Number(_)) => Some("a number"),
        ParsedElement::Logic(ConundrumLogicToken::Bool(_)) => Some("true or false"),
        ParsedElement::Logic(ConundrumLogicToken::Array(_)) => Some("a list"),
        ParsedElement::Logic(ConundrumLogicToken::NdArray(_)) => Some("an array"),
        ParsedElement::Logic(ConundrumLogicToken::Object(_)) => Some("a map"),
        ParsedElement::Logic(ConundrumLogicToken::Lambda(_)) => Some("a function"),
        _ => None,
    }
}

type Rows = Box<dyn FnOnce(usize) -> Result<String, String>>;

/// The table a `Logic` block made or a query gives, as CSV with at most the rows asked for. `None`
/// for a plain dataset or CSV.
fn calculated_table(props: &ConundrumObject, data: Option<&str>, state: &ArcState) -> Option<Rows> {
    let (table, query) = (expression(props, "data"), props.data.contains_key("sql"));
    if table.is_none() && !query {
        return None;
    }
    let result = calculate(props, table, data, state);
    Some(Box::new(move |rows| result.map(|to_csv| to_csv(rows))))
}

#[cfg(not(target_arch = "wasm32"))]
fn calculate(props: &ConundrumObject,
             table: Option<LogicExpression>,
             data: Option<&str>,
             state: &ArcState)
             -> Result<impl FnOnce(usize) -> String + use<>, String> {
    use crate::ecosystem::modules::builtin::table::Table;

    let runtime = state.read_arc().logic.clone();
    let table = match table {
        Some(expression) => {
            let value = runtime.eval_expression(&expression.source)?;
            let kind = value.type_name().to_string();
            Some(value.try_cast::<Table>().ok_or_else(|| {
                                              format!("`data={{{}}}` should be a table, like `table::read(\"id\")` gives, not {}.", expression.source, kind)
                                          })?)
        }
        None => None,
    };
    let result = match (props.data.contains_key("sql"), table) {
        (false, Some(table)) => table,
        (_, table) => {
            let query = match expression(props, "sql") {
                Some(LogicExpression { source, error }) => return Err(error.unwrap_or_else(|| format!("`sql` should be text, not `{}`.", source))),
                None => props.get_string("sql", None).map_err(|_| "`sql` should be text, like `sql={'SELECT * FROM self'}`.".to_string())?.0,
            };
            runtime.sql(&query, table.as_ref(), data)?
        }
    };
    let used = runtime.dataset_names();
    let mut state = state.write_arc();
    used.iter().for_each(|name| state.data.add_asset(AssetType::Dataset, name));
    Ok(move |rows| result.to_csv(rows))
}

/// Tables need Polars, which the browser build doesn't have.
#[cfg(target_arch = "wasm32")]
fn calculate(_: &ConundrumObject,
             _: Option<LogicExpression>,
             _: Option<&str>,
             _: &ArcState)
             -> Result<fn(usize) -> String, String> {
    Err("Tables from `Logic` blocks and `sql` aren't available in the browser.".to_string())
}

/// A property that lists columns by name: `hide={["id", "notes"]}`, or `hide="id, notes"`.
fn column_names(props: &ConundrumObject, key: &str) -> Result<Vec<String>, String> {
    if props.data.get(key).is_none() {
        return Ok(vec![]);
    }
    let names = match props.get_array(key) {
        Some(array) => array.as_strings(),
        None => props.get_string(key, None).ok().map(|s| s.0.split(',').map(str::to_string).collect()),
    };
    names.map(|names| names.iter().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect())
         .ok_or_else(|| format!("`{key}` should be a list of column names, like `{key}={{[\"id\", \"notes\"]}}`."))
}

/// Column names as a JSON list, which a name with a comma or quote in it can't break.
fn column_names_json(names: &[String]) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    serde_json::to_string(names).ok()
}

/// Removes the indentation every non-blank line shares, and blank lines at either end.
fn dedent(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|l| {
            if l.len() >= indent {
                &l[indent..]
            } else {
                l.trim_start()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim_matches('\n')
        .to_string()
}

impl TableComponent {
    /// The rows, split naively, for Markdown and plain text output.
    fn rows(&self) -> Vec<Vec<String>> {
        let delimiter = self
            .delimiter
            .as_deref()
            .and_then(|d| d.chars().next())
            .unwrap_or(',');
        self.csv
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                l.split(delimiter)
                    .map(|c| c.trim().trim_matches('"').to_string())
                    .collect()
            })
            .collect::<Vec<Vec<String>>>()
            .into_iter()
            .take(self.rows.map(|r| r as usize + usize::from(!self.no_header)).unwrap_or(usize::MAX))
            .collect()
    }
}

/// A table's column names and rows, for Markdown and plain text output.
struct TextTable {
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl TextTable {
    /// Only the columns named, in that order, ignoring case: what `pickColumns` does in the browser
    /// (`table_data.ts`).
    fn pick(self, names: &[String]) -> Self {
        let mut picked: Vec<usize> = vec![];
        for name in names {
            for (i, header) in self.headers.iter().enumerate() {
                if header.trim().to_lowercase() == name.to_lowercase() && !picked.contains(&i) {
                    picked.push(i);
                }
            }
        }
        let pick = |cells: &Vec<String>| picked.iter().map(|i| cells[*i].clone()).collect::<Vec<_>>();
        TextTable { headers: pick(&self.headers),
                    rows: self.rows.iter().map(pick).collect() }
    }
}

impl TableComponent {
    /// The table as text, every row padded to the same width. `None` when there's nothing to show.
    fn text_table(&self) -> Option<TextTable> {
        let mut rows = self.rows();
        let width = rows.iter().map(Vec::len).max()?;
        for row in &mut rows {
            row.resize(width, String::new());
        }
        let headers = if self.no_header {
            (1..=width).map(|i| format!("Column {}", i)).collect()
        } else {
            rows.remove(0)
        };
        let mut table = TextTable { headers, rows };
        if !self.columns.is_empty() {
            table = table.pick(&self.columns);
        }
        (!table.headers.is_empty()).then_some(table)
    }
}

impl TableComponent {
    /// The column names, unless the table has none, and the rows, as text for printing. `None` when
    /// there's nothing to show.
    pub(crate) fn printed_rows(&self) -> Option<(Option<Vec<String>>, Vec<Vec<String>>)> {
        self.text_table().map(|t| ((!self.no_header).then_some(t.headers), t.rows))
    }
}

impl HtmlJsComponentResult for TableComponent {
    fn to_html_js_component(&self, _res: ArcState) -> ConundrumModalResult<String> {
        let templ = TableHtmlTemplate {
            csv: self.csv.clone(),
            caption: self.caption.clone(),
            delimiter: self.delimiter.clone(),
            no_header: self.no_header,
            no_filter: self.no_filter,
            columns: column_names_json(&self.columns),
            hide: column_names_json(&self.hide),
            rows: self.rows.map(|r| r as usize),
            src: self.src.clone(),
            error: self.prop_error.clone(),
        };
        templ.render().map_err(|e| {
            eprintln!("Error: {:#?}", e);
            ErrMode::Cut(ConundrumErrorVariant::InternalParserError(
                ConundrumError::general_render_error(),
            ))
        })
    }
}

impl MarkdownComponentResult for TableComponent {
    fn to_markdown(&self, _res: ArcState) -> ConundrumModalResult<String> {
        let Some(TextTable { headers, rows }) = self.text_table() else {
            return Ok(String::new());
        };
        let line = |cells: &Vec<String>| format!("| {} |", cells.join(" | "));
        let mut out = vec![];
        if let Some(caption) = &self.caption {
            out.push(format!("**{}**\n", caption));
        }
        out.push(line(&headers));
        out.push(format!("|{}|", vec![" --- "; headers.len()].join("|")));
        out.extend(rows.iter().map(line));
        Ok(out.join("\n"))
    }
}

impl PlainTextComponentResult for TableComponent {
    fn to_plain_text(&self, _res: ArcState) -> ConundrumModalResult<String> {
        let Some(TextTable { headers, rows }) = self.text_table() else {
            return Ok(String::new());
        };
        // Generated names (`Column 1`) aren't the note's own text.
        let headers = (!self.no_header).then_some(headers);
        Ok(headers.into_iter().chain(rows).map(|cells| cells.join("\t")).collect::<Vec<_>>().join("\n"))
    }
}

impl ConundrumComponentResult for TableComponent {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let target = res.read_arc().compile_target.clone();
        match target {
            ConundrumCompileTarget::Markdown => self.to_markdown(res),
            ConundrumCompileTarget::PlainText => self.to_plain_text(res),
            _ => {
                let mut props = String::new();
                if let Some(c) = &self.caption {
                    props.push_str(&format!(" caption=\"{}\"", c));
                }
                if let Some(d) = &self.delimiter {
                    props.push_str(&format!(" delimiter=\"{}\"", d));
                }
                if self.no_header {
                    props.push_str(" noHeader");
                }
                if self.no_filter {
                    props.push_str(" noFilter");
                }
                if let Some(names) = column_names_json(&self.columns) {
                    props.push_str(&format!(" columns={{{}}}", names));
                }
                if let Some(names) = column_names_json(&self.hide) {
                    props.push_str(&format!(" hide={{{}}}", names));
                }
                if let Some(rows) = self.rows {
                    props.push_str(&format!(" rows={{{}}}", rows));
                }
                if let Some(data) = &self.data {
                    return Ok(format!("<{name} data=\"{data}\"{props} />", name = EmbeddableComponentName::Table));
                }
                Ok(format!(
                    "<{name}{props}>\n{}\n</{name}>",
                    self.csv,
                    name = EmbeddableComponentName::Table
                ))
            }
        }
    }
}

impl ConundrumComponent for TableComponent {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::Table)
    }

    fn from_props(
        props: ConundrumObject,
        children: Option<Vec<ParsedElement>>,
        _state: ArcState,
    ) -> ConundrumModalResult<Self>
    where
        Self: Sized,
    {
        let string = |key: &str| {
            props
                .get_string(key, None)
                .ok()
                .map(|s| s.0.trim().to_string())
        };
        let flag = |key: &str| props.get_boolean(key, None).map(|b| b.0).unwrap_or(false);
        let raw = match children.as_deref() {
            Some([ParsedElement::Text(t)]) => dedent(t),
            _ => String::new(),
        };
        let mut prop_error = None;
        let rows = get_number(&props, "rows").filter(|n| *n >= 1.0).map(|n| n as u32);
        let data = string("data").filter(|name| !name.is_empty());
        if let Some(kind) = props.data.get("data").and_then(|value| not_a_table(value.value())) {
            prop_error = Some(format!("`data` should be a table, like `table::read(\"id\")` gives, or a dataset's name, not {kind}."));
        }
        // `data={runs}`, or any `sql`: worked out here, so the page has only the rows it shows.
        let calculated = calculated_table(&props, data.as_deref(), &_state);
        let data = data.filter(|_| calculated.is_none());
        let (csv, rows, src) = match (&data, calculated) {
            (_, Some(result)) => {
                let rows = rows.unwrap_or(DEFAULT_DATASET_TABLE_ROWS);
                let csv = result(rows as usize).unwrap_or_else(|e| {
                                                   prop_error = Some(e);
                                                   String::new()
                                               });
                (csv, Some(rows), None)
            }
            (Some(name), None) => {
                _state.write_arc().data.add_asset(AssetType::Dataset, name);
                let rows = rows.unwrap_or(DEFAULT_DATASET_TABLE_ROWS);
                let (targets_text, url) = {
                    let state = _state.read_arc();
                    (matches!(state.compile_target, ConundrumCompileTarget::Markdown | ConundrumCompileTarget::PlainText),
                     state.ui_params.asset_url("dataset", name))
                };
                match url.filter(|_| !targets_text) {
                    Some(url) => (String::new(), Some(rows), Some(url)),
                    None => {
                        let csv = dataset_csv(&_state, name, rows as usize).unwrap_or_else(|e| {
                                                                      prop_error = Some(e);
                                                                      String::new()
                                                                  });
                        (csv, Some(rows), None)
                    }
                }
            }
            (None, None) => (raw, rows, None),
        };
        if prop_error.is_none() && src.is_none() && csv.trim().is_empty() {
            prop_error = Some("This `<Table>` has no rows. Put CSV between `<Table>` and `</Table>`, or name a dataset with `data=\"…\"`.".to_string());
        }
        let mut names = |key: &str| {
            column_names(&props, key).unwrap_or_else(|e| {
                                         prop_error.get_or_insert(e);
                                         vec![]
                                     })
        };
        let columns = names("columns");
        let hide = names("hide");
        Ok(TableComponent {
            csv,
            caption: string("caption").filter(|s| !s.is_empty()),
            delimiter: string("delimiter").filter(|s| s.chars().count() == 1),
            no_header: flag("noHeader"),
            no_filter: flag("noFilter"),
            columns,
            hide,
            rows,
            data,
            src,
            prop_error,
        })
    }
}
