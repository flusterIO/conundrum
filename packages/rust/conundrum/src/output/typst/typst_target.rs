//! The Typst compile target: how every element and component looks on paper.
//!
//! The matches here have no catch-all on purpose, so a new component doesn't compile until someone
//! decides how it prints. Inline calls end in `;`, so the text after one can't be read as its
//! arguments.

use std::sync::Arc;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::{
            components::{
                academic::plotting::plot_core::{plot_common_props::PlotCommonProps, plot_render::{plot_figure, plot_problem}, plotly_plot::PlotlyPlot},
                computation::logic::logic_component::{LogicComponent, LogicRenderMode},
                layout::table::table_component::TableComponent,
                media::image::{image::Image, image_carousel::ImageCarousel},
            },
            ui_types::children::Children,
        },
        runtime::{
            compile_conundrum::compile_elements,
            state::{
                conundrum_error::{ConundrumError, ConundrumErrorPurpose},
                conundrum_error_variant::ConundrumModalResult,
                footnote_manager::FootnoteData,
                parse_state::ParseState,
            },
            traits::{conundrum_input::ArcState, plain_text_component_result::PlainTextComponentResult},
        },
    },
    output::typst::{
        chart::chart,
        escape::{array, content, optional_content, optional_string, string, text},
    },
    parsers::{
        conundrum::{color::conundrum_color::ConundrumColor, logic::string::conundrum_string::ConundrumString},
        markdown::{
            code_block::{
                code_block_model::GeneralCodeBlock, parsed_codeblock::ParsedCodeBlockVariant,
            },
            heading::heading_model::MarkdownHeadingResult,
            links::markdown_link_target::MarkdownLinkTarget,
            lists::task_list::task_list_item::task_list_completion_indicator::TaskListCompletionToken,
            table::{
                markdown_table_alignment_cell::MarkdownTableAlignmentCell, markdown_table_model::MarkdownTable,
                table_cell_data::TableCellData,
            },
        },
        react::conundrum_component::ConundrumComponentType,
    },
    typst::typst_component_result::TypstComponentResult,
};

/// The file `conundrum.typ` is served as, and that a compiled note imports.
pub const TEMPLATE_PATH: &str = "/conundrum/conundrum.typ";

/// Adds a problem to the note's warnings, which the export lists.
pub(crate) fn warn(res: &ArcState, message: &str, details: &str) {
    let mut warning = ConundrumError::from_msg_and_details(message, details);
    warning.purpose = Some(ConundrumErrorPurpose::Warn);
    ParseState::report_warning(res, warning);
}

/// One element, for `compile_element`. An element that can't be rendered leaves a placeholder and
/// a warning: anything else would drop it, and whatever holds it, from the page without a word.
pub fn compile_typst_element(element: &ParsedElement, res: &ArcState) -> String {
    match element.to_typst_component(Arc::clone(res)) {
        Ok(output) => element.separate_text_block(output),
        Err(error) => {
            warn(res, "Part of this note couldn't be exported", &format!("{:?}", error));
            String::from("#strong[\\[This part couldn\\'t be exported\\]];")
        }
    }
}

/// The whole note as a Typst document.
///
/// A first-level heading at the very start is the paper's title, not a section. The remaining
/// headings move up so the highest is a section, whichever level the note starts at.
pub fn compile_typst_document(elements: &[ParsedElement], res: &ArcState) -> ConundrumModalResult<String> {
    let (title, front_matter_title) = paper_title(elements, res);
    let title_markup = match title {
        Some((_, heading)) => {
            let mut markup = compile_elements(&heading.children.0, res)?;
            if let Some(subtitle) = &heading.subtitle {
                markup += &format!(" #linebreak(); #text(size: 0.7em){};", content(&compile_elements(&subtitle.0, res)?));
            }
            Some(markup)
        }
        None => front_matter_title.map(|t| text(&t)),
    };
    let body = &elements[title.map(|(i, _)| i + 1).unwrap_or(0)..];
    Ok(format!("#import {}: *\n#show: cdrm-paper.with(title: {}, footnotes: {})\n\n{}",
               string(TEMPLATE_PATH),
               optional_content(title_markup.as_deref()),
               footnotes(res)?,
               compile_elements(body, res)?))
}

/// The heading that's the paper's title, with its place in the note, and the title in the front
/// matter for a note without one. Also finds which level of heading is a section.
pub(crate) fn paper_title<'a>(elements: &'a [ParsedElement],
                              res: &ArcState)
                              -> (Option<(usize, &'a MarkdownHeadingResult)>, Option<String>) {
    let first = elements.iter().position(|e| !shows_nothing(e));
    let title = first.and_then(|i| match &elements[i] {
                         ParsedElement::Heading(h) if h.depth == 1 => Some((i, h)),
                         _ => None,
                     });
    let mut state = res.write_arc();
    let mut depths: Vec<u16> = state.data.toc.iter().map(|h| h.depth).collect();
    if title.is_some() && !depths.is_empty() {
        depths.remove(0);
    }
    state.paper_top_heading = depths.into_iter().min().unwrap_or(1);
    (title, state.data.front_matter.as_ref().and_then(|f| f.title.clone()))
}

pub(crate) fn shows_nothing(element: &ParsedElement) -> bool {
    match element {
        ParsedElement::Text(s) | ParsedElement::EscapedStr(s) => s.trim().is_empty(),
        ParsedElement::Comment(_) | ParsedElement::Tag(_) | ParsedElement::FootnoteFooter(_) => true,
        ParsedElement::Children(c) => c.0.iter().all(shows_nothing),
        ParsedElement::MarkdownParagraph(p) => p.children.0.iter().all(shows_nothing) && shows_nothing(&p.terminator),
        _ => false,
    }
}

/// The text of every footnote by the number the author gave it, as a Typst dictionary.
fn footnotes(res: &ArcState) -> ConundrumModalResult<String> {
    let notes = res.read_arc().footnotes.clone();
    let mut written: Vec<(String, String)> = Vec::new();
    for (key, note) in notes.0.iter() {
        match note {
            FootnoteData::Completed(note) => written.push((key.to_string(), note.body.render(Arc::clone(res))?)),
            FootnoteData::Rendered(note) => written.push((key.to_string(), note.body.clone())),
            FootnoteData::Assigned(_) => warn(res,
                                              "A footnote has no text",
                                              &format!("Add `[^{key}]: …` to the note to say what footnote {key} is.")),
        }
    }
    if written.is_empty() {
        return Ok(String::from("(:)"));
    }
    // The map has no order, and the same note should always give the same source.
    written.sort();
    let entries: Vec<String> = written.iter().map(|(key, body)| format!("{}: {}", string(key), content(body))).collect();
    Ok(format!("({})", entries.join(", ")))
}

// MARK: Elements

impl TypstComponentResult for ParsedElement {
    fn to_typst_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(match self {
            ParsedElement::Text(s) | ParsedElement::EscapedStr(s) => text(s),
            ParsedElement::Heading(h) => heading(h, res)?,
            ParsedElement::MarkdownParagraph(p) => {
                let children = p.children.render(Arc::clone(&res))?;
                let terminator = compile_typst_element(&p.terminator, &res);
                format!("\n\n{}\n\n{}", children.trim_matches('\n'), terminator)
            }
            ParsedElement::BoldText(t) => format!("#strong{};", inline(&t.children, res)?),
            ParsedElement::ItalicText(t) => format!("#emph{};", inline(&t.children, res)?),
            ParsedElement::StrikeThroughText(t) => format!("#strike{};", inline(&t.children, res)?),
            ParsedElement::BoldAndItalicText(t) => format!("#strong[#emph{};];", inline(&t.children, res)?),
            ParsedElement::InlineCode(c) => format!("#raw({});", string(&c.content)),
            ParsedElement::InlineMath(m) => inline_math(&m.body.0),
            ParsedElement::BlockMath(m) => {
                let latex = m.body.0.trim();
                format!("#cdrm-math({}, block: true, number: {}, id: {});",
                        string(latex),
                        m.idx + 1,
                        optional_string(m.id.as_ref().map(|id| format!("eq-{id}")).as_deref()))
            }
            ParsedElement::BlockQuote(q) => format!("#cdrm-quote{};", inline(&q.children, res)?),
            ParsedElement::ParsedCodeBlock(c) => code_block(c, res)?,
            ParsedElement::MarkdownLink(l) => link(l, res)?,
            ParsedElement::ParsedCitation(c) => format!("#cdrm-cite({});", string(c.key.trim())),
            // For finding notes, not for reading them.
            ParsedElement::Tag(_) | ParsedElement::Comment(_) => String::new(),
            ParsedElement::Hr(_) => String::from("#cdrm-rule();"),
            ParsedElement::HrWithChildren(h) => rule_with(&h.children, res)?,
            ParsedElement::UnorderedList(l) => {
                let items = l.items
                             .iter()
                             .map(|i| list_item(&i.heading, &i.body, &res))
                             .collect::<ConundrumModalResult<Vec<String>>>()?;
                format!("#list({});", items.join(", "))
            }
            ParsedElement::OrderedList(l) => {
                let items = l.items
                             .iter()
                             .enumerate()
                             .map(|(i, item)| {
                                 let number = item.n.unwrap_or(i as i32 + 1);
                                 Ok(format!("enum.item({number}){}", list_item(&item.heading, &item.body, &res)?))
                             })
                             .collect::<ConundrumModalResult<Vec<String>>>()?;
                format!("#enum({});", items.join(", "))
            }
            ParsedElement::TaskList(l) => {
                let items = l.items
                             .iter()
                             .map(|i| {
                                 let status = match i.status {
                                     TaskListCompletionToken::Complete => "done",
                                     TaskListCompletionToken::Incomplete => "todo",
                                     TaskListCompletionToken::Pending => "–",
                                     TaskListCompletionToken::Important => "!",
                                     TaskListCompletionToken::Uncertain => "?",
                                 };
                                 Ok(format!("({}, {})", string(status), list_item(&i.heading, &i.body, &res)?))
                             })
                             .collect::<ConundrumModalResult<Vec<String>>>()?;
                format!("#cdrm-tasks({});", items.join(", "))
            }
            ParsedElement::Table(t) => markdown_table(t, res)?,
            ParsedElement::FootnoteAnchor(a) => format!("#cdrm-footnote({});", string(&a.idx.to_string())),
            // Written at the start of the document by `footnotes`.
            ParsedElement::FootnoteFooter(_) => String::new(),
            ParsedElement::Emoji(e) => emoji(e),
            ParsedElement::ReactComponentSelfClosing(c) => c.component.to_typst_component(res)?,
            ParsedElement::ReactComponentWithChildren(c) => c.component.to_typst_component(res)?,
            ParsedElement::Children(c) => c.render(res)?,
            // `Name??`, which opens the documentation in the app.
            ParsedElement::ParsedInspectionRequest(r) => text(&r.full_match),
            ParsedElement::Javascript(js) => {
                use crate::lang::runtime::traits::fluster_component_result::ConundrumComponentResult;
                text(&js.to_conundrum_component(res)?)
            }
            ParsedElement::Logic(l) => {
                use crate::lang::runtime::traits::fluster_component_result::ConundrumComponentResult;
                text(&l.to_conundrum_component(res)?)
            }
        })
    }
}

fn inline(children: &Children, res: ArcState) -> ConundrumModalResult<String> {
    children.render(res).map(|markup| content(&markup))
}

fn inline_math(latex: &str) -> String {
    let latex = latex.trim();
    if latex.is_empty() { String::new() } else { format!("#cdrm-math({});", string(latex)) }
}

fn heading(heading: &MarkdownHeadingResult, res: ArcState) -> ConundrumModalResult<String> {
    let top = res.read_arc().paper_top_heading.max(1);
    let level = heading.depth.saturating_sub(top) + 1;
    let subtitle = match &heading.subtitle {
        Some(s) => Some(s.render(Arc::clone(&res))?),
        None => None,
    };
    Ok(format!("#cdrm-heading({level}, {}, subtitle: {}){};",
               string(&heading.id.value()),
               optional_content(subtitle.as_deref()),
               inline(&heading.children, res)?))
}

fn list_item(heading: &Children, body: &Option<Children>, res: &ArcState) -> ConundrumModalResult<String> {
    let mut markup = heading.render(Arc::clone(res))?.trim().to_string();
    if let Some(body) = body {
        markup += &format!("\n\n{}", body.render(Arc::clone(res))?.trim());
    }
    Ok(content(&markup))
}

fn rule_with(children: &Children, res: ArcState) -> ConundrumModalResult<String> {
    let label = children.render(res)?;
    Ok(format!("#cdrm-rule(label: {});", optional_content(Some(&label))))
}

fn link(link: &MarkdownLinkTarget, res: ArcState) -> ConundrumModalResult<String> {
    let label = inline(link.children(), res)?;
    Ok(match link {
        MarkdownLinkTarget::Url(l) if !l.url.trim().is_empty() => format!("#link({}){};", string(l.url.trim()), label),
        MarkdownLinkTarget::DomId(l) => format!("#cdrm-jump({}){};", string(&l.dom_id.to_string()), label),
        MarkdownLinkTarget::CDRMXSlide(l) => format!("#cdrm-jump({}){};", string(&l.slide_id.to_string()), label),
        // Another note, or a moment in a recording: only the app can open those.
        MarkdownLinkTarget::Url(_)
        | MarkdownLinkTarget::NoteId(_)
        | MarkdownLinkTarget::AudioTimestamp(_)
        | MarkdownLinkTarget::VideoTimestamp(_) => format!("#{};", label),
    })
}

fn emoji(emoji: &crate::parsers::markdown::markdown_extensions::emoji::emoji_model::EmojiResult) -> String {
    // The app's own drawings, so an emoji looks the same everywhere and needs no emoji font.
    match emoji.get_svg() {
        Some(svg) => format!("#cdrm-emoji({}, {});", string(&svg), string(&emoji.name.0)),
        None => text(&format!(":{}:", emoji.name)),
    }
}

// MARK: Code and tables

fn code(code: &str, language: &str, title: Option<&str>) -> String {
    format!("#cdrm-code({}, lang: {}, title: {});",
            string(code.trim_matches('\n')),
            string(&language.to_lowercase()),
            optional_string(title))
}

fn general_code_block(block: &GeneralCodeBlock) -> String {
    code(&block.content, &block.language.to_string(), block.get_title().as_deref())
}

fn code_block(block: &ParsedCodeBlockVariant, res: ArcState) -> ConundrumModalResult<String> {
    Ok(match block {
        ParsedCodeBlockVariant::General(c) | ParsedCodeBlockVariant::AI(c) => general_code_block(c),
        ParsedCodeBlockVariant::Mermaid(m) => {
            format!("#cdrm-figure({});", picture("mermaid", &m.content, "Diagram"))
        }
        ParsedCodeBlockVariant::Dictionary(d) => {
            format!("#cdrm-run-in({}){};", inline(&d.title, Arc::clone(&res))?, inline(&d.content, res)?)
        }
    })
}

/// A picture the host provides: a file, or something drawn in its web view. Printed as `name` in a
/// box when it's missing.
fn picture(kind: &str, reference: &str, name: &str) -> String {
    format!("cdrm-image({}, {}, alt: {}, name: {})", string(kind), string(reference), string(name), string(name))
}

fn table(align: Vec<&str>, header: Vec<String>, rows: Vec<Vec<String>>, caption: Option<&str>) -> String {
    let cells = |row: Vec<String>| array(row.iter().map(|cell| content(cell)));
    let align = if align.is_empty() { String::from("auto") } else { array(align.into_iter().map(String::from)) };
    let header = if header.iter().all(|h| h.trim().is_empty()) { Vec::new() } else { header };
    format!("#cdrm-table(align: {}, header: {}, caption: {}, {});",
            align,
            cells(header),
            optional_content(caption),
            array(rows.into_iter().map(cells)))
}

fn markdown_table(t: &MarkdownTable, res: ArcState) -> ConundrumModalResult<String> {
    // Not `rendered_cells`, which makes text safe for Markdown.
    let cell = |data: &TableCellData| match data {
        TableCellData::Numeric(n) => Ok(text(&n.to_string())),
        TableCellData::Heading(c) | TableCellData::Conundrum(c) => c.render(Arc::clone(&res)),
    };
    let header = t.heading.cells().iter().map(|c| cell(&c.data)).collect::<ConundrumModalResult<Vec<_>>>()?;
    let rows = t.rows
                .iter()
                .map(|row| row.cells().iter().map(|c| cell(&c.data)).collect::<ConundrumModalResult<Vec<_>>>())
                .collect::<ConundrumModalResult<Vec<_>>>()?;
    Ok(table(markdown_alignment(t), header, rows, None))
}

/// How each column lines up: as the note says, or numbers to the right.
pub(crate) fn markdown_alignment(t: &MarkdownTable) -> Vec<&'static str> {
    t.alignment
     .cells()
     .iter()
     .enumerate()
     .map(|(i, a)| match a {
         MarkdownTableAlignmentCell::Left => "left",
         MarkdownTableAlignmentCell::Right => "right",
         MarkdownTableAlignmentCell::Center => "center",
         MarkdownTableAlignmentCell::Default => {
             let numeric = t.rows.iter().all(|r| {
                                            r.cells()
                                             .get(i)
                                             .is_some_and(|c| matches!(c.data, TableCellData::Numeric(_)))
                                        });
             if numeric && !t.rows.is_empty() { "right" } else { "left" }
         }
     })
     .collect()
}

pub(crate) fn data_alignment(header: Option<&Vec<String>>, rows: &[Vec<String>]) -> Vec<&'static str> {
    let columns = header.map(Vec::len).or_else(|| rows.first().map(Vec::len)).unwrap_or(0);
    (0..columns).map(|i| {
                    let numeric = !rows.is_empty()
                                  && rows.iter().all(|r| {
                                                    r.get(i).is_some_and(|c| {
                                                                c.is_empty() || c.parse::<f64>().is_ok()
                                                            })
                                                });
                    if numeric { "right" } else { "left" }
                })
                .collect()
}

fn data_table(t: &TableComponent) -> String {
    let Some((header, rows)) = t.printed_rows() else { return String::new() };
    let escape = |row: Vec<String>| row.iter().map(|c| text(c)).collect::<Vec<String>>();
    table(data_alignment(header.as_ref(), &rows),
          header.map(escape).unwrap_or_default(),
          rows.into_iter().map(escape).collect(),
          t.caption.as_deref().map(text).as_deref())
}

// MARK: Components

impl TypstComponentResult for ConundrumComponentType {
    fn to_typst_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(match self {
            // Layout
            ConundrumComponentType::Toc(_) => String::from("#cdrm-contents();"),
            ConundrumComponentType::Container(c) => c.children.render(res)?,
            ConundrumComponentType::Card(c) => {
                let subtitle = match &c.subtitle {
                    Some(s) => Some(s.render(Arc::clone(&res))?),
                    None => None,
                };
                format!("#cdrm-run-in({}, subtitle: {}){};",
                        inline(&c.title, Arc::clone(&res))?,
                        optional_content(subtitle.as_deref()),
                        inline(&c.children, res)?)
            }
            // Paper can't switch tabs, so every tab prints, one after the other.
            ConundrumComponentType::Tabs(t) => t.children.render(res)?,
            ConundrumComponentType::Tab(t) => {
                format!("#cdrm-run-in({}){};", content(&text(&t.label.0)), inline(&t.children, res)?)
            }
            ConundrumComponentType::Grid(g) => grid(&g.children, &res),
            ConundrumComponentType::Hr(h) => rule_with(&h.children, res)?,

            // Attention
            ConundrumComponentType::Admonition(a) => {
                format!("#cdrm-remark({}){};", inline(&a.title, Arc::clone(&res))?, inline(&a.children, res)?)
            }
            ConundrumComponentType::Hint(h) => {
                format!("#cdrm-remark({}){};", content(&h.get_label(Arc::clone(&res))?), inline(&h.children, res)?)
            }
            ConundrumComponentType::Ul(u) => format!("#underline{};", inline(&u.children, res)?),
            ConundrumComponentType::Hl(h) => format!("#cdrm-highlight{};", inline(&h.children, res)?),
            ConundrumComponentType::Emoji(e) => emoji(e),
            ConundrumComponentType::Quote(q) => {
                let source = match &q.source {
                    Some(s) => Some(s.render(Arc::clone(&res))?),
                    None => None,
                };
                format!("#cdrm-quote(source: {}){};", optional_content(source.as_deref()), inline(&q.content, res)?)
            }

            // Academic. Both print only the number, as they do in the app: the note says "Figure".
            ConundrumComponentType::EqRef(r) => {
                let number = r.get_equation_index(res)? + 1;
                format!("#cdrm-jump({})[{number}];", string(&format!("eq-{}", r.id)))
            }
            ConundrumComponentType::FigRef(r) => {
                let number = r.get_figure_index(res)? + 1;
                format!("#cdrm-jump({})[{number}];", string(&format!("fig-{}", r.id.0.trim())))
            }

            // The app's own documentation: lists of every emoji and icon.
            ConundrumComponentType::EmojiDocsDemo(_) => String::from("#cdrm-placeholder[Emoji list];"),
            ConundrumComponentType::IconDocsDemo(_) => String::from("#cdrm-placeholder[Icon list];"),

            // Media
            ConundrumComponentType::Image(i) => {
                let name = i.alt.as_ref().map(|a| a.0.clone()).filter(|a| !a.trim().is_empty());
                image_figure(i, "image", &i.src.0, &name.unwrap_or_else(|| String::from("Image")), res)?
            }
            ConundrumComponentType::ImageCarousel(c) => carousel_figure(c, res)?,
            ConundrumComponentType::Paper(p) => image_figure(&p.image, "paper", &p.image.src.0, &p.label(), res)?,
            ConundrumComponentType::Pdf(p) => image_figure(&p.image, "pdf", &p.image.src.0, &p.label(), res)?,
            ConundrumComponentType::QrCode(q) => match q.to_svg() {
                Ok(svg) => format!("#box(width: 3cm, image(bytes({}), format: \"svg\", alt: {}));", string(&svg), string(&q.label())),
                Err(problem) => {
                    warn(&res, "QRCode", &problem);
                    String::from("#cdrm-placeholder[QR code];")
                }
            },
            ConundrumComponentType::Color(c) => {
                let label = match c.title.as_ref().or(c.foreground_text.as_ref()) {
                    Some(l) => Some(l.render(Arc::clone(&res))?).filter(|l| !l.trim().is_empty()),
                    None => None,
                };
                format!("#cdrm-color({}){};",
                        optional_string(hex(&c.background_dark).as_deref()),
                        content(&label.unwrap_or_else(|| text(&c.background_dark.describe()))))
            }
            ConundrumComponentType::Youtube(y) => media("Video", "YouTube", Some(&y.watch_url())),
            ConundrumComponentType::LocalVideo(v) => media("Video", &v.label(), None),
            ConundrumComponentType::Audio(a) => media("Audio recording", &a.label(), None),
            ConundrumComponentType::Model(m) => {
                format!("#cdrm-figure({}, caption: {});",
                        picture("model", &m.id.0, &format!("3D model: {}", m.label())),
                        optional_content(m.title.as_ref().map(|t| text(&t.0)).as_deref()))
            }
            ConundrumComponentType::Network(n) => {
                format!("#cdrm-figure({});", picture("network", &n.href, &n.to_plain_text(res)?))
            }
            ConundrumComponentType::KanbanBoard(k) => kanban(&k.embed),
            ConundrumComponentType::KanbanList(k) => kanban(&k.embed),
            ConundrumComponentType::KanbanCard(k) => kanban(&k.embed),

            // Computation
            ConundrumComponentType::Logic(l) => logic(l, res)?,
            ConundrumComponentType::Template(t) => match t.report(&res) {
                Some(problem) => format!("#cdrm-placeholder{};", content(&text(&problem))),
                None => t.children.render(res)?,
            },
            ConundrumComponentType::Table(t) => {
                if let Some(problem) = &t.prop_error {
                    warn(&res, "A table couldn't be shown", problem);
                    format!("#cdrm-placeholder{};", content(&text(&format!("Table: {problem}"))))
                } else {
                    data_table(t)
                }
            }

            // Plotting
            ConundrumComponentType::LinePlot(p) => plot(p, res)?,
            ConundrumComponentType::ScatterPlot(p) => plot(p, res)?,
            ConundrumComponentType::BarChart(p) => plot(p, res)?,
            ConundrumComponentType::PieChart(p) => plot(p, res)?,
            ConundrumComponentType::LinePlot3d(p) => plot(p, res)?,
            ConundrumComponentType::ScatterPlot3d(p) => plot(p, res)?,
            ConundrumComponentType::SurfacePlot(p) => plot(p, res)?,
            ConundrumComponentType::VectorFieldPlot(p) => plot(p, res)?,
            ConundrumComponentType::QuiverPlot(p) => plot(p, res)?,
            ConundrumComponentType::VolumePlot(p) => plot(p, res)?,
            ConundrumComponentType::DistributionPlot(p) => plot(p, res)?,
            ConundrumComponentType::CarpetContourPlot(p) => plot(p, res)?,
            ConundrumComponentType::PolarPlot(p) => plot(p, res)?,

            // Presentations: the slides' content in order.
            ConundrumComponentType::CDRMXPresentation(p) => {
                let slides = p.slides
                              .iter()
                              .map(|s| s.children.render(Arc::clone(&res)))
                              .collect::<ConundrumModalResult<Vec<String>>>()?;
                slides.join("\n\n")
            }
            ConundrumComponentType::CDRMXSlide(s) => s.children.render(res)?,
        })
    }
}

/// Each child in a column of its own. How many columns there are depends on the screen's size in
/// the app, so on paper it's how many children there are, up to three.
fn grid(children: &Children, res: &ArcState) -> String {
    fn cells(children: &Children, res: &ArcState, out: &mut Vec<String>) {
        for child in &children.0 {
            match child {
                ParsedElement::MarkdownParagraph(p) if p.children.0.iter().any(ParsedElement::is_block_level) => {
                    cells(&p.children, res, out)
                }
                ParsedElement::Children(c) => cells(c, res, out),
                other if shows_nothing(other) => {}
                other => out.push(content(&compile_typst_element(other, res))),
            }
        }
    }
    let mut written = Vec::new();
    cells(children, res, &mut written);
    if written.is_empty() {
        return String::new();
    }
    format!("#cdrm-grid({}, {});", written.len().min(3), written.join(", "))
}

fn figure(picture: String,
          index: Option<u32>,
          id: Option<&str>,
          caption: Option<String>,
          title: Option<String>)
          -> String {
    format!("#cdrm-figure({}, number: {}, id: {}, caption: {}, title: {});",
            picture,
            index.map(|i| (i + 1).to_string()).unwrap_or_else(|| String::from("none")),
            optional_string(id.map(|id| format!("fig-{}", id.trim())).as_deref()),
            optional_content(caption.as_deref()),
            optional_content(title.as_deref()))
}

fn image_figure(image: &Image, kind: &str, reference: &str, name: &str, res: ArcState) -> ConundrumModalResult<String> {
    let caption = match &image.caption {
        Some(c) => Some(c.render(res)?),
        None => None,
    };
    let picture = picture(kind, reference, name);
    let inline = image.sizable.as_ref().is_some_and(|s| s.inline.is_some_and(|b| b.0));
    if inline && caption.is_none() && image.figure_index.is_none() {
        return Ok(format!("#box({picture});"));
    }
    Ok(figure(picture, image.figure_index, image.figure_id.as_ref().map(|id| id.0.as_str()), caption, None))
}

/// Paper can't be swiped, so every picture is there, in order.
fn carousel_figure(carousel: &ImageCarousel, res: ArcState) -> ConundrumModalResult<String> {
    let (shared, own) = carousel.render_captions(&res)?;
    let pictures = carousel.slides.iter().zip(own).map(|(slide, caption)| {
        let name = slide.alt.as_ref().map(|a| a.0.as_str()).filter(|a| !a.trim().is_empty()).unwrap_or("Image");
        format!("({}, {})", picture("image", &slide.src.0, name), optional_content(caption.as_deref()))
    });
    Ok(format!("#cdrm-pictures({}, number: {}, id: {}, caption: {});",
               array(pictures),
               carousel.figure_index.map(|i| (i + 1).to_string()).unwrap_or_else(|| String::from("none")),
               optional_string(carousel.figure_id.as_ref().map(|id| format!("fig-{}", id.0.trim())).as_deref()),
               optional_content(shared.as_deref())))
}

fn plot<P: PlotlyPlot>(plot: &P, res: ArcState) -> ConundrumModalResult<String> {
    let common: &PlotCommonProps = plot.common();
    let render = |children: &Option<Children>| match children {
        Some(c) => c.render(Arc::clone(&res)).map(Some),
        None => Ok(None),
    };
    if let Some(problem) = plot_problem(plot) {
        warn(&res, plot.plot_name(), problem);
        return Ok(format!("#cdrm-placeholder{};", content(&text(&format!("{}: {problem}", plot.plot_name())))));
    }
    let drawn = if plot.is_3d() {
        None
    } else {
        match plot_figure(plot, &res) {
            Ok(data) => chart(&data, common),
            // `plot_figure` has added it to the warnings.
            Err(problem) => {
                return Ok(format!("#cdrm-placeholder{};", content(&text(&format!("{}: {problem}", plot.plot_name())))));
            }
        }
    };
    Ok(figure(drawn.unwrap_or_else(|| picture("plot", &common.dom_id, &plot.describe())),
              common.figure_index,
              common.figure_id.as_deref(),
              render(&common.caption)?,
              render(&common.title)?))
}

fn media(kind: &str, title: &str, url: Option<&str>) -> String {
    format!("#cdrm-media({}, {}, url: {});", string(kind), content(&text(title)), optional_string(url))
}

fn kanban(embed: &crate::lang::lib::ui::components::academic::kanban::kanban_embed::KanbanEmbedProps) -> String {
    format!("#cdrm-figure({});", picture("kanban", &embed.href, &embed.label()))
}

/// The color as `#rrggbb`, when it doesn't depend on the app's theme.
pub(crate) fn hex(color: &ConundrumColor) -> Option<String> {
    let description = match color {
        ConundrumColor::Css(_) => color.describe(),
        ConundrumColor::Emphasis(_) | ConundrumColor::CSSVariable(_) => return None,
    };
    let c: css_color::Srgb = description.parse().ok()?;
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Some(format!("#{:02x}{:02x}{:02x}", byte(c.red), byte(c.green), byte(c.blue)))
}

fn logic(block: &LogicComponent, res: ArcState) -> ConundrumModalResult<String> {
    let problem = |message: &str| {
        let message = text(&format!("Logic: {message}"));
        if block.inline { format!("#strong{};", content(&message)) } else { format!("#cdrm-placeholder{};", content(&message)) }
    };
    if let Some(error) = &block.prop_error {
        warn(&res, "Logic block", error);
        return Ok(problem(error));
    }
    let mut parts: Vec<String> = Vec::new();
    if matches!(block.render, LogicRenderMode::Code | LogicRenderMode::Both) {
        parts.push(if block.inline { format!("#raw({});", string(&block.code)) } else { code(&block.code, "rust", None) });
    }
    if let Some(outcome) = block.outcome(&res) {
        if block.render == LogicRenderMode::All && !outcome.printed.is_empty() {
            parts.push(code(&outcome.printed.join("\n"), "", None));
        }
        if let Some(error) = &outcome.error {
            parts.push(problem(error));
        } else if let Some(source) = &outcome.value_conundrum {
            let source = source.trim();
            let children = if block.inline {
                Children::inline_from_with_state(source, Arc::clone(&res))?
            } else {
                ConundrumString(source.to_string()).to_children(Arc::clone(&res))?
            };
            parts.push(children.render(res)?);
        } else if let Some(latex) = &outcome.value_latex {
            parts.push(if block.inline {
                inline_math(latex)
            } else {
                format!("#cdrm-math({}, block: true);", string(latex.trim()))
            });
        } else if let Some(csv) = outcome.value_table.as_ref().filter(|_| !block.inline) {
            parts.push(data_table(&TableComponent { csv: csv.clone(), ..Default::default() }));
        } else if let (Some(language), Some(value)) = (&outcome.value_code, &outcome.value) {
            parts.push(if block.inline { format!("#raw({});", string(value)) } else { code(value, language, None) });
        } else if let Some(value) = &outcome.value {
            parts.push(if value.contains('\n') { code(value, "", None) } else { text(value) });
        }
    }
    Ok(parts.join(if block.inline { " " } else { "\n\n" }))
}
