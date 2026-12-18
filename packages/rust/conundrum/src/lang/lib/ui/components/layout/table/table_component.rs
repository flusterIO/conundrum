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
    parsers::conundrum::logic::object::object::ConundrumObject,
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

/// The `hide` property's column names: `hide={["id", "notes"]}`, or `hide="id, notes"`.
fn hidden_columns(props: &ConundrumObject) -> Result<Vec<String>, String> {
    if props.data.get("hide").is_none() {
        return Ok(vec![]);
    }
    let names = match props.get_array("hide") {
        Some(array) => array.as_strings(),
        None => props.get_string("hide", None).ok().map(|s| s.0.split(',').map(str::to_string).collect()),
    };
    names.map(|names| names.iter().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect())
         .ok_or_else(|| "`hide` should be a list of column names, like `hide={[\"id\", \"notes\"]}`.".to_string())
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

impl HtmlJsComponentResult for TableComponent {
    fn to_html_js_component(&self, _res: ArcState) -> ConundrumModalResult<String> {
        let templ = TableHtmlTemplate {
            csv: self.csv.clone(),
            caption: self.caption.clone(),
            delimiter: self.delimiter.clone(),
            no_header: self.no_header,
            no_filter: self.no_filter,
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
        let rows = self.rows();
        let Some(first) = rows.first() else {
            return Ok(String::new());
        };
        let width = rows.iter().map(Vec::len).max().unwrap_or(0);
        let line = |cells: &Vec<String>| {
            let mut padded = cells.clone();
            padded.resize(width, String::new());
            format!("| {} |", padded.join(" | "))
        };
        let (header, body) = if self.no_header {
            (
                (1..=width)
                    .map(|i| format!("Column {}", i))
                    .collect::<Vec<_>>(),
                &rows[..],
            )
        } else {
            (first.clone(), &rows[1..])
        };
        let mut out = vec![];
        if let Some(caption) = &self.caption {
            out.push(format!("**{}**\n", caption));
        }
        out.push(line(&header));
        out.push(format!("|{}|", vec![" --- "; width].join("|")));
        out.extend(body.iter().map(line));
        Ok(out.join("\n"))
    }
}

impl PlainTextComponentResult for TableComponent {
    fn to_plain_text(&self, _res: ArcState) -> ConundrumModalResult<String> {
        Ok(self
            .rows()
            .iter()
            .map(|r| r.join("\t"))
            .collect::<Vec<_>>()
            .join("\n"))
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

    /// ## Features
    /// - [?] From Fluster Dataset.
    /// - [ ] From Rhai block output in same note.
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
        let (csv, rows, src) = match &data {
            Some(name) => {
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
            None => (raw, rows, None),
        };
        if prop_error.is_none() && src.is_none() && csv.trim().is_empty() {
            prop_error = Some("This `<Table>` has no rows. Put CSV between `<Table>` and `</Table>`, or name a dataset with `data=\"…\"`.".to_string());
        }
        let hide = hidden_columns(&props).unwrap_or_else(|e| {
                                             prop_error.get_or_insert(e);
                                             vec![]
                                         });
        Ok(TableComponent {
            csv,
            caption: string("caption").filter(|s| !s.is_empty()),
            delimiter: string("delimiter").filter(|s| s.chars().count() == 1),
            no_header: flag("noHeader"),
            no_filter: flag("noFilter"),
            hide,
            rows,
            data,
            src,
            prop_error,
        })
    }
}
