//! # Component documentation
//!
//! Writes every embeddable component's documentation to
//! `packages/rust/conundrum/src/embedded/component_pages/` (embedded by conundrum_lang),
//! from the Rust component configs
//! (`conundrum_lang::ecosystem::docgen::component_configs`): one file per
//! `InContentDocumentationFormat`, named by
//! `EmbeddableComponentId::to_embedded_file_name` (`admonition-full.mdx`,
//! `admonition-short.mdx`, …).
//!
//! The docs content comes from `packages/rust/conundrum/src/embedded/component_docs`,
//! written beforehand by `docgen:gatherComponentDocs` with Fluster's
//! `markdownContentToDocumentationPair`: the short format has the `long-docs`
//! blocks removed, the full format has them unwrapped.
//!
//! Every page renders `templates/components/_layout.md`. Each component also has
//! its own template, `templates/components/<slug>.md`, which extends the layout
//! and can override any of its blocks (`docs`, `reference`, `snippets`, `extra`)
//! to template out that component's documentation. Adding a component means
//! adding its config, its template and a line to `component_pages!` below.

use askama::Template;
// Iterates the formats, and lets component templates iterate enums, e.g. `Emphasis::iter()`.
use strum::IntoEnumIterator;
use conundrum_lang::{
    ecosystem::docgen::component_configs::embeddable_component_config::{
        EmbeddableComponentConfig, embeddable_component_configs,
    },
    embedded::in_content_documentation_id::InContentDocumentationFormat,
    output::general::component_constants::component_ids::EmbeddableComponentId,
};

use crate::{
    errors::{DocGenError, DocGenResult},
    workspace_utils::get_workspace_root_duplicate::get_workspace_root,
};

/// Where the pages are written, relative to the Conundrum repository root.
pub const COMPONENT_DOCS_DIR: &str = "packages/rust/conundrum/src/embedded/component_pages";
/// The in-content component docs (`<id>-full.mdx`), relative to the repository root.
const EMBEDDED_COMPONENT_DOCS_DIR: &str = "packages/rust/conundrum/src/embedded/component_docs";

/// A snippet, ready for a template.
#[derive(Debug, Clone)]
pub struct SnippetDocContext {
    pub label: String,
    /// Empty when the snippet has no detail.
    pub detail: String,
    /// The snippet as it reads once inserted, placeholders filled in.
    pub preview: String,
}

/// Everything a component template can use, as `c`.
#[derive(Debug, Clone)]
pub struct ComponentDocContext {
    /// The primary name in kebab case, e.g. `eq-ref`. Also the template's file name.
    pub slug: String,
    /// `full` or `short`: the format being rendered.
    pub format: String,
    /// True when rendering the full format. Put anything meant for `??` only behind it.
    pub is_full: bool,
    /// The docs for the format being rendered: `docs_full` or `docs_short`.
    pub docs: String,
    pub primary_name: String,
    /// e.g. `` `Hl`, `Highlight` ``.
    pub names_display: String,
    /// e.g. `Layout, Attention`.
    pub categories_display: String,
    pub description: String,
    /// `Inline` or `Block`.
    pub placement: String,
    /// The component's full in-content documentation. Empty if there is none.
    pub docs_full: String,
    /// The component's short in-content documentation. Empty if there is none.
    pub docs_short: String,
    /// Snippets, without the per-emphasis variants.
    pub snippets: Vec<SnippetDocContext>,
    /// The per-emphasis snippet labels, e.g. `` `hint-info`, `hint-error` ``. Empty if none.
    pub emphasis_variant_labels: String,
    /// The full config, for anything not covered above.
    pub config: EmbeddableComponentConfig,
}

impl ComponentDocContext {
    pub fn new(config: EmbeddableComponentConfig) -> Self {
        let primary_name = config.primary_name().to_string();
        let (variants, snippets): (Vec<_>, Vec<_>) = config.snippets.iter().partition(|s| s.emphasis.is_some());
        Self { slug: to_kebab_case(&primary_name),
               format: String::new(),
               is_full: false,
               docs: String::new(),
               names_display: config.names.iter().map(|n| format!("`{}`", n)).collect::<Vec<_>>().join(", "),
               categories_display: config.categories.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", "),
               description: config.description.clone(),
               placement: if config.is_inline { "Inline" } else { "Block" }.to_string(),
               docs_full: read_embedded_docs(config.id, "full"),
               docs_short: read_embedded_docs(config.id, "short"),
               snippets: snippets.into_iter()
                                 .map(|s| SnippetDocContext { label: s.label.clone(),
                                                              detail: s.detail.clone().unwrap_or_default(),
                                                              preview: s.body_preview() })
                                 .collect(),
               emphasis_variant_labels: variants.iter()
                                                .map(|s| format!("`{}`", s.label))
                                                .collect::<Vec<_>>()
                                                .join(", "),
               primary_name,
               config }
    }
}

impl ComponentDocContext {
    /// This context, set up to render `format`.
    pub fn for_format(&self, format: &InContentDocumentationFormat) -> Self {
        let is_full = matches!(format, InContentDocumentationFormat::Full);
        Self { format: format.to_string(),
               is_full,
               docs: if is_full { self.docs_full.clone() } else { self.docs_short.clone() },
               ..self.clone() }
    }
}

/// `EqRef` → `eq-ref`.
fn to_kebab_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (i, ch) in name.chars().enumerate() {
        if ch.is_uppercase() {
            if i > 0 {
                out.push('-');
            }
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

fn read_embedded_docs(id: EmbeddableComponentId, format: &str) -> String {
    let path = std::path::Path::new(&get_workspace_root()).join(EMBEDDED_COMPONENT_DOCS_DIR)
                                                          .join(format!("{}-{}.mdx", id, format));
    std::fs::read_to_string(&path).unwrap_or_else(|_| {
                                      log::warn!("No {} documentation for the {} component at {:?}", format, id, path);
                                      String::new()
                                  })
}

/// Declares each component's template and maps its id to it.
macro_rules! component_pages {
    ($($id:ident => $page:ident, $path:tt;)*) => {
        $(
            #[derive(Template)]
            #[template(path = $path, ext = "md", escape = "none")]
            struct $page {
                c: ComponentDocContext,
            }
        )*

        /// Renders a component's page. `None` for a component without a template.
        fn render_component_page(c: ComponentDocContext) -> DocGenResult<Option<String>> {
            let id = c.config.id;
            let label = format!("{} component docs", id);
            let rendered = match id {
                $(EmbeddableComponentId::$id => $page { c }.render(),)*
                #[allow(unreachable_patterns)]
                _ => return Ok(None),
            };
            rendered.map(Some).map_err(|e| {
                log::error!("Error rendering the {}: {:#?}", label, e);
                DocGenError::TemplateRenderError(label)
            })
        }
    };
}

component_pages! {
    Admonition => AdmonitionPage, "components/admonition.md";
    Hl => HlPage, "components/hl.md";
    Ul => UlPage, "components/ul.md";
    Card => CardPage, "components/card.md";
    UtlityContainer => ContainerPage, "components/container.md";
    Grid => GridPage, "components/grid.md";
    HrWithChildren => HrPage, "components/hr.md";
    Hint => HintPage, "components/hint.md";
    Tab => TabPage, "components/tab.md";
    Tabs => TabsPage, "components/tabs.md";
    EqRef => EqRefPage, "components/eq-ref.md";
    Emoji => EmojiPage, "components/emoji.md";
    Toc => TocPage, "components/toc.md";
    Quote => QuotePage, "components/quote.md";
    Image => ImagePage, "components/image.md";
    Color => ColorPage, "components/color.md";
    Youtube => YoutubePage, "components/youtube.md";
    LocalVideo => VideoPage, "components/video.md";
    Audio => AudioPage, "components/audio.md";
    Model => ModelPage, "components/model.md";
    Paper => PaperPage, "components/paper.md";
    Pdf => PdfPage, "components/pdf.md";
    QrCode => QrCodePage, "components/qr-code.md";
    Network => NetworkPage, "components/network.md";
    KanbanBoard => KanbanBoardPage, "components/kanban-board.md";
    KanbanList => KanbanListPage, "components/kanban-list.md";
    KanbanCard => KanbanCardPage, "components/kanban-card.md";
    Table => TablePage, "components/table.md";
    Template => TemplatePage, "components/template.md";
    Logic => LogicPage, "components/logic.md";
    FigRef => FigRefPage, "components/fig-ref.md";
    LinePlot => LinePlotPage, "components/line-plot.md";
    ScatterPlot => ScatterPlotPage, "components/scatter-plot.md";
    BarChart => BarChartPage, "components/bar-chart.md";
    PieChart => PieChartPage, "components/pie-chart.md";
    LinePlot3D => LinePlot3dPage, "components/line-plot-3d.md";
    ScatterPlot3D => ScatterPlot3dPage, "components/scatter-plot-3d.md";
    SurfacePlot => SurfacePlotPage, "components/surface-plot.md";
    VectorFieldPlot => VectorFieldPlotPage, "components/vector-field-plot.md";
    QuiverPlot => QuiverPlotPage, "components/quiver-plot.md";
    VolumePlot => VolumePlotPage, "components/volume-plot.md";
    DistributionPlot => DistributionPlotPage, "components/distribution-plot.md";
    CarpetContourPlot => CarpetContourPlotPage, "components/carpet-contour-plot.md";
    PolarPlot => PolarPlotPage, "components/polar-plot.md";
    CDRMXPresentation => CDRMXPresentationPage, "components/cdrmx-presentation.md";
    CDRMXSlide => CDRMXSlidePage, "components/cdrmx-slide.md";
}

fn write_page(dir: &std::path::Path, file_name: &str, content: &str) -> DocGenResult<()> {
    let path = dir.join(file_name);
    std::fs::write(&path, content).map_err(|e| {
                                      log::error!("Error writing {:?}: {:#?}", path, e);
                                      DocGenError::WriteError(path.to_string_lossy().to_string())
                                  })
}

/// Writes every component's docs, in every format, to [`COMPONENT_DOCS_DIR`].
pub fn write_component_docs() -> DocGenResult<()> {
    let dir = std::path::Path::new(&get_workspace_root()).join(COMPONENT_DOCS_DIR);
    std::fs::create_dir_all(&dir).map_err(|e| {
                                     log::error!("Error creating {:?}: {:#?}", dir, e);
                                     DocGenError::WriteError(dir.to_string_lossy().to_string())
                                 })?;

    for config in embeddable_component_configs() {
        let id = config.id;
        let c = ComponentDocContext::new(config);
        for format in InContentDocumentationFormat::iter() {
            let file_name = id.to_embedded_file_name(&format);
            match render_component_page(c.for_format(&format))? {
                Some(page) => write_page(&dir, &file_name, &page)?,
                None => log::warn!("The {} component has no template in templates/components/.", c.slug),
            }
        }
    }
    log::info!("Wrote component documentation to {:?}", dir);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kebab_case_splits_on_capitals() {
        assert_eq!(to_kebab_case("EqRef"), "eq-ref");
        assert_eq!(to_kebab_case("Admonition"), "admonition");
        assert_eq!(to_kebab_case("Hl"), "hl");
    }

    #[test]
    fn every_component_has_a_page() {
        for config in embeddable_component_configs() {
            let id = config.id;
            let page = render_component_page(ComponentDocContext::new(config).for_format(&InContentDocumentationFormat::Full))
                .expect("Renders without an error.");
            assert!(page.is_some(), "{} has no template in component_pages!", id);
        }
    }
}
