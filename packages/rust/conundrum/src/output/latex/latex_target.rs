//! The LaTeX compile target: every element as the LaTeX someone would write for it.
//!
//! As in the Typst target, the matches have no catch-all on purpose, so a new component doesn't
//! compile until someone decides how it prints.

use std::sync::Arc;

use super::{
    escape::{argument, boxed, code, label, styled, text, url},
    marker, math,
    project::{ItemLabels, items, table},
};
use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::{
            components::{
                academic::plotting::plot_core::{
                    plot_common_props::PlotCommonProps,
                    plot_render::{plot_figure, plot_problem},
                    plotly_plot::PlotlyPlot,
                },
                computation::logic::logic_component::{LogicComponent, LogicRenderMode},
                layout::table::table_component::TableComponent,
                media::image::{image::Image, image_carousel::ImageCarousel},
            },
            ui_types::children::Children,
        },
        runtime::{
            compile_conundrum::compile_elements,
            state::{conundrum_error_variant::ConundrumModalResult, footnote_manager::FootnoteData},
            traits::{
                conundrum_input::ArcState, fluster_component_result::ConundrumComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    output::typst::{
        chart::chart,
        escape::string as typst_string,
        typst_target::{data_alignment, hex, markdown_alignment, paper_title, shows_nothing, warn},
    },
    parsers::{
        conundrum::logic::string::conundrum_string::ConundrumString,
        markdown::{
            code_block::{code_block_model::GeneralCodeBlock, parsed_codeblock::ParsedCodeBlockVariant},
            heading::heading_model::MarkdownHeadingResult,
            links::markdown_link_target::MarkdownLinkTarget,
            lists::task_list::task_list_item::task_list_completion_indicator::TaskListCompletionToken,
            markdown_extensions::emoji::emoji_model::EmojiResult,
            table::{markdown_table_model::MarkdownTable, table_cell_data::TableCellData},
        },
        react::conundrum_component::ConundrumComponentType,
    },
};

pub trait LatexComponentResult {
    fn to_latex_component(&self, res: ArcState) -> ConundrumModalResult<String>;
}

/// One element, for `compile_element`. One that can't be rendered says so where it was, and in a
/// warning.
pub fn compile_latex_element(element: &ParsedElement, res: &ArcState) -> String {
    match element.to_latex_component(Arc::clone(res)) {
        Ok(output) => element.separate_text_block(output),
        Err(error) => {
            warn(res, "Part of this note couldn't be exported", &format!("{:?}", error));
            String::from("\\textbf{{[}This part couldn't be exported{]}}")
        }
    }
}

/// The whole note, for `output::latex::export`: its title and footnotes, then the paper's body.
pub fn compile_latex_document(elements: &[ParsedElement], res: &ArcState) -> ConundrumModalResult<String> {
    let (title, front_matter_title) = paper_title(elements, res);
    let title_markup = match title {
        Some((_, heading)) => {
            let mut markup = argument(&compile_elements(&heading.children.0, res)?);
            if let Some(subtitle) = &heading.subtitle {
                markup += &format!("\\\\\n{{\\large {}}}", argument(&compile_elements(&subtitle.0, res)?));
            }
            Some(markup)
        }
        None => front_matter_title.map(|t| text(&t)),
    };
    let mut document = title_markup.map(|t| marker::write(marker::TITLE, &[&t])).unwrap_or_default();
    document += &footnotes(res)?;
    document += "\n\n";
    document += &compile_elements(&elements[title.map(|(i, _)| i + 1).unwrap_or(0)..], res)?;
    Ok(document)
}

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
    // The map has no order, and the same note should always give the same source.
    written.sort();
    Ok(written.iter().map(|(key, body)| marker::write(marker::NOTE_TEXT, &[key, &argument(body)])).collect())
}

/// Adds the text of the footnotes whose numbers are inside `markup`, where LaTeX would lose it.
fn with_notes(markup: String) -> String {
    if markup.contains("\\cdrmnotemark{") { format!("{markup}{}", marker::write(marker::NOTES, &[""])) } else { markup }
}

// MARK: Elements

impl LatexComponentResult for ParsedElement {
    fn to_latex_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(match self {
            ParsedElement::Text(s) | ParsedElement::EscapedStr(s) => text(s),
            ParsedElement::Heading(h) => heading(h, res)?,
            ParsedElement::MarkdownParagraph(p) => {
                let children = p.children.render(Arc::clone(&res))?;
                let terminator = compile_latex_element(&p.terminator, &res);
                format!("\n\n{}\n\n{}", children.trim_matches('\n'), terminator)
            }
            ParsedElement::BoldText(t) => styled("textbf", &t.children.render(res)?),
            ParsedElement::ItalicText(t) => styled("emph", &t.children.render(res)?),
            ParsedElement::StrikeThroughText(t) => styled("sout", &t.children.render(res)?),
            ParsedElement::BoldAndItalicText(t) => styled("textbf", &styled("emph", &t.children.render(res)?)),
            ParsedElement::InlineCode(c) => inline_code(&c.content),
            ParsedElement::InlineMath(m) => inline_math(&m.body.0, &res),
            ParsedElement::BlockMath(m) => block_math(&m.body.0, true, m.id.as_ref().map(|id| id.0.as_str()), &res),
            ParsedElement::BlockQuote(q) => quote(&q.children.render(res)?, None),
            ParsedElement::ParsedCodeBlock(c) => code_block(c, res)?,
            ParsedElement::MarkdownLink(l) => link(l, res)?,
            ParsedElement::ParsedCitation(c) => marker::write(marker::CITE, &[c.key.trim()]),
            // For finding notes, not for reading them.
            ParsedElement::Tag(_) | ParsedElement::Comment(_) => String::new(),
            ParsedElement::Hr(_) => rule(None),
            ParsedElement::HrWithChildren(h) => rule(Some(&h.children.render(res)?)),
            ParsedElement::UnorderedList(l) => {
                let written = l.items
                               .iter()
                               .map(|i| list_item(&i.heading, &i.body, &res))
                               .collect::<ConundrumModalResult<Vec<String>>>()?;
                items(ItemLabels::Bullets, &written)
            }
            ParsedElement::OrderedList(l) => {
                let written = l.items
                               .iter()
                               .map(|i| list_item(&i.heading, &i.body, &res))
                               .collect::<ConundrumModalResult<Vec<String>>>()?;
                let numbers = l.items.iter().enumerate().map(|(i, item)| item.n.unwrap_or(i as i32 + 1)).collect();
                items(ItemLabels::Numbers(numbers), &written)
            }
            ParsedElement::TaskList(l) => {
                let written = l.items
                               .iter()
                               .map(|i| list_item(&i.heading, &i.body, &res))
                               .collect::<ConundrumModalResult<Vec<String>>>()?;
                let boxes = l.items
                             .iter()
                             .map(|i| match i.status {
                                 TaskListCompletionToken::Complete => "$\\boxtimes$",
                                 TaskListCompletionToken::Incomplete => "$\\square$",
                                 TaskListCompletionToken::Pending => "--",
                                 TaskListCompletionToken::Important => "!",
                                 TaskListCompletionToken::Uncertain => "?",
                             })
                             .collect();
                items(ItemLabels::Own(boxes), &written)
            }
            ParsedElement::Table(t) => markdown_table(t, res)?,
            ParsedElement::FootnoteAnchor(a) => marker::write(marker::NOTE, &[&a.idx.to_string()]),
            // Written at the start of the document by `footnotes`.
            ParsedElement::FootnoteFooter(_) => String::new(),
            ParsedElement::Emoji(e) => emoji(e),
            ParsedElement::ReactComponentSelfClosing(c) => c.component.to_latex_component(res)?,
            ParsedElement::ReactComponentWithChildren(c) => c.component.to_latex_component(res)?,
            ParsedElement::Children(c) => c.render(res)?,
            // `Name??`, which opens the documentation in the app.
            ParsedElement::ParsedInspectionRequest(r) => text(&r.full_match),
            ParsedElement::Javascript(js) => text(&js.to_conundrum_component(res)?),
            ParsedElement::Logic(l) => text(&l.to_conundrum_component(res)?),
        })
    }
}

fn heading(heading: &MarkdownHeadingResult, res: ArcState) -> ConundrumModalResult<String> {
    const LEVELS: [&str; 5] = ["section", "subsection", "subsubsection", "paragraph", "subparagraph"];
    let top = res.read_arc().paper_top_heading.max(1);
    let level = LEVELS[usize::from(heading.depth.saturating_sub(top)).min(LEVELS.len() - 1)];
    let title = argument(&heading.children.render(Arc::clone(&res))?);
    // The contents would have the footnote's number too.
    let short = if title.contains("\\cdrmnotemark{") {
        format!("[{{{}}}]", marker::replace(&title, |name, arguments, out| {
                                if name != marker::NOTE_MARK {
                                    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
                                    out.push_str(&marker::write(name, &arguments));
                                }
                            }))
    } else {
        String::new()
    };
    let mut out = with_notes(format!("\\{level}{short}{{{title}}}\\label{{{}}}", label("sec", &heading.id.value())));
    if let Some(subtitle) = &heading.subtitle {
        out += &format!("\n\n{}", styled("emph", &subtitle.render(res)?));
    }
    Ok(out)
}

fn list_item(heading: &Children, body: &Option<Children>, res: &ArcState) -> ConundrumModalResult<String> {
    let mut markup = heading.render(Arc::clone(res))?.trim().to_string();
    if let Some(body) = body {
        markup += &format!("\n\n{}", body.render(Arc::clone(res))?.trim());
    }
    Ok(markup)
}

fn rule(label: Option<&str>) -> String {
    match label.map(argument).filter(|l| !l.is_empty()) {
        Some(label) => with_notes(format!("\\noindent\\hrulefill\\enspace {label}\\enspace\\hrulefill")),
        None => String::from("\\begin{center}\n  \\rule{0.5\\linewidth}{0.4pt}\n\\end{center}"),
    }
}

fn quote(content: &str, source: Option<&str>) -> String {
    let source = source.map(|s| format!("\n\n\\hfill --- {}", argument(s))).unwrap_or_default();
    format!("\\begin{{quote}}\n{}{source}\n\\end{{quote}}", content.trim())
}

/// A name in bold, then the text it belongs to.
fn callout(title: &str, subtitle: Option<&str>, content: &str) -> String {
    let title = argument(title);
    let subtitle = subtitle.map(argument).filter(|s| !s.is_empty()).map(|s| format!("\\emph{{{s}}}\\enspace ")).unwrap_or_default();
    // The environment ends it with a period.
    let title = title.strip_suffix('.').unwrap_or(&title);
    with_notes(format!("\\begin{{callout}}{{{title}}}\n{subtitle}{}\n\\end{{callout}}", content.trim()))
}

fn link(link: &MarkdownLinkTarget, res: ArcState) -> ConundrumModalResult<String> {
    let words = argument(&link.children().render(res)?);
    Ok(match link {
        MarkdownLinkTarget::Url(l) if !l.url.trim().is_empty() => {
            let address = url(&l.url);
            if words.is_empty() { format!("\\url{{{address}}}") } else { with_notes(format!("\\href{{{address}}}{{{words}}}")) }
        }
        MarkdownLinkTarget::DomId(l) => with_notes(jump(&l.dom_id.to_string(), &words)),
        MarkdownLinkTarget::CDRMXSlide(l) => with_notes(jump(&l.slide_id.to_string(), &words)),
        // Another note, or a moment in a recording: only the app can open those.
        MarkdownLinkTarget::Url(_)
        | MarkdownLinkTarget::NoteId(_)
        | MarkdownLinkTarget::AudioTimestamp(_)
        | MarkdownLinkTarget::VideoTimestamp(_) => with_notes(words),
    })
}

fn jump(id: &str, words: &str) -> String {
    format!("\\hyperref[{}]{{{words}}}", label("sec", id))
}

fn emoji(emoji: &EmojiResult) -> String {
    let name = format!(":{}:", emoji.name);
    // The app's own drawings, so an emoji looks the same everywhere.
    match emoji.get_svg() {
        Some(svg) => drawing(&svg_image(&svg), &name, marker::EMOJI),
        None => text(&name),
    }
}

// MARK: Math

fn inline_math(latex: &str, res: &ArcState) -> String {
    math::inline(latex).unwrap_or_else(|problem| {
                           warn_about_math(latex, &problem, res);
                           inline_code(latex.trim())
                       })
}

fn block_math(latex: &str, numbered: bool, id: Option<&str>, res: &ArcState) -> String {
    math::display(latex, numbered, id).unwrap_or_else(|problem| {
                                           warn_about_math(latex, &problem, res);
                                           math::as_written(latex, numbered, id)
                                       })
}

fn warn_about_math(latex: &str, problem: &str, res: &ArcState) {
    warn(res, "An equation is shown as it was written", &format!("LaTeX can't read `{}`: {problem}.", latex.trim()));
}

// MARK: Code and tables

fn inline_code(content: &str) -> String {
    format!("\\texttt{{{}}}", code(content))
}

fn code_listing(content: &str, language: &str, title: Option<&str>) -> String {
    marker::write(marker::CODE, &[content.trim_matches('\n'), &language.to_lowercase(), title.unwrap_or_default()])
}

fn general_code_block(block: &GeneralCodeBlock) -> String {
    code_listing(&block.content, &block.language.to_string(), block.get_title().as_deref())
}

fn code_block(block: &ParsedCodeBlockVariant, res: ArcState) -> ConundrumModalResult<String> {
    Ok(match block {
        ParsedCodeBlockVariant::General(c) | ParsedCodeBlockVariant::AI(c) => general_code_block(c),
        ParsedCodeBlockVariant::Mermaid(m) => figure(&picture("mermaid", &m.content, "Diagram", marker::FIGURE), None, None, None),
        ParsedCodeBlockVariant::Dictionary(d) => {
            callout(&d.title.render(Arc::clone(&res))?, None, &d.content.render(res)?)
        }
    })
}

fn markdown_table(t: &MarkdownTable, res: ArcState) -> ConundrumModalResult<String> {
    let cell = |data: &TableCellData| match data {
        TableCellData::Numeric(n) => Ok(text(&n.to_string())),
        TableCellData::Heading(c) | TableCellData::Conundrum(c) => c.render(Arc::clone(&res)).map(|c| argument(&c)),
    };
    let header = t.heading.cells().iter().map(|c| cell(&c.data)).collect::<ConundrumModalResult<Vec<_>>>()?;
    let rows = t.rows
                .iter()
                .map(|row| row.cells().iter().map(|c| cell(&c.data)).collect::<ConundrumModalResult<Vec<_>>>())
                .collect::<ConundrumModalResult<Vec<_>>>()?;
    Ok(with_notes(table(&markdown_alignment(t), &header, &rows, None)))
}

fn data_table(t: &TableComponent) -> String {
    let Some((header, rows)) = t.printed_rows() else { return String::new() };
    let escape = |row: &Vec<String>| row.iter().map(|c| text(c)).collect::<Vec<String>>();
    table(&data_alignment(header.as_ref(), &rows),
          &header.as_ref().map(escape).unwrap_or_default(),
          &rows.iter().map(escape).collect::<Vec<_>>(),
          t.caption.as_deref().map(text).as_deref())
}

// MARK: Components

impl LatexComponentResult for ConundrumComponentType {
    fn to_latex_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(match self {
            // Layout
            ConundrumComponentType::Toc(_) => String::from("\\tableofcontents"),
            ConundrumComponentType::Container(c) => c.children.render(res)?,
            ConundrumComponentType::Card(c) => {
                let subtitle = match &c.subtitle {
                    Some(s) => Some(s.render(Arc::clone(&res))?),
                    None => None,
                };
                callout(&c.title.render(Arc::clone(&res))?, subtitle.as_deref(), &c.children.render(res)?)
            }
            // Paper can't switch tabs, so every tab prints, one after the other.
            ConundrumComponentType::Tabs(t) => t.children.render(res)?,
            ConundrumComponentType::Tab(t) => callout(&text(&t.label.0), None, &t.children.render(res)?),
            ConundrumComponentType::Grid(g) => grid(&g.children, &res),
            ConundrumComponentType::Hr(h) => rule(Some(&h.children.render(res)?)),

            // Attention
            ConundrumComponentType::Admonition(a) => {
                callout(&a.title.render(Arc::clone(&res))?, None, &a.children.render(res)?)
            }
            ConundrumComponentType::Hint(h) => {
                callout(&h.get_label(Arc::clone(&res))?, None, &h.children.render(res)?)
            }
            ConundrumComponentType::Ul(u) => styled("uline", &u.children.render(res)?),
            ConundrumComponentType::Hl(h) => styled("highlight", &h.children.render(res)?),
            ConundrumComponentType::Emoji(e) => emoji(e),
            ConundrumComponentType::Quote(q) => {
                let source = match &q.source {
                    Some(s) => Some(s.render(Arc::clone(&res))?),
                    None => None,
                };
                quote(&q.content.render(res)?, source.as_deref())
            }

            // Academic. LaTeX numbers these itself; finding the number here reports an id that isn't
            // in the note.
            ConundrumComponentType::EqRef(r) => {
                let reference = format!("\\ref{{{}}}", label("eq", &r.id.to_string()));
                r.get_equation_index(res)?;
                reference
            }
            ConundrumComponentType::FigRef(r) => {
                r.get_figure_index(res)?;
                format!("\\ref{{{}}}", label("fig", &r.id.0))
            }

            // The app's own documentation: lists of every emoji and icon.
            ConundrumComponentType::EmojiDocsDemo(_) => placeholder("Emoji list"),
            ConundrumComponentType::IconDocsDemo(_) => placeholder("Icon list"),

            // Media
            ConundrumComponentType::Image(i) => {
                let name = i.alt.as_ref().map(|a| a.0.clone()).filter(|a| !a.trim().is_empty());
                image_figure(i, "image", &i.src.0, &name.unwrap_or_else(|| String::from("Image")), res)?
            }
            ConundrumComponentType::ImageCarousel(c) => carousel_figure(c, res)?,
            ConundrumComponentType::Paper(p) => image_figure(&p.image, "paper", &p.image.src.0, &p.label(), res)?,
            ConundrumComponentType::Pdf(p) => image_figure(&p.image, "pdf", &p.image.src.0, &p.label(), res)?,
            ConundrumComponentType::QrCode(q) => match q.to_svg() {
                Ok(svg) => drawing(&svg_image(&svg), &q.label(), marker::QR_CODE),
                Err(problem) => {
                    warn(&res, "QRCode", &problem);
                    placeholder("QR code")
                }
            },
            ConundrumComponentType::Color(c) => {
                let words = match c.title.as_ref().or(c.foreground_text.as_ref()) {
                    Some(l) => Some(l.render(Arc::clone(&res))?).filter(|l| !l.trim().is_empty()),
                    None => None,
                };
                let swatch = hex(&c.background_dark).map(|hex| {
                                                        let hex = hex.trim_start_matches('#').to_uppercase();
                                                        format!("{{\\color[HTML]{{{hex}}}\\rule{{0.8em}}{{0.8em}}}}\\enspace ")
                                                    });
                format!("{}{}", swatch.unwrap_or_default(), words.unwrap_or_else(|| text(&c.background_dark.describe())))
            }
            ConundrumComponentType::Youtube(y) => media("Video", "YouTube", Some(&y.watch_url())),
            ConundrumComponentType::LocalVideo(v) => media("Video", &v.label(), None),
            ConundrumComponentType::Audio(a) => media("Audio recording", &a.label(), None),
            ConundrumComponentType::Model(m) => {
                let name = format!("3D model: {}", m.label());
                let caption = m.title.as_ref().map(|t| text(&t.0));
                figure(&picture("model", &m.id.0, &name, marker::FIGURE), None, caption.as_deref(), None)
            }
            ConundrumComponentType::Network(n) => {
                let href = n.href.to_string();
                figure(&picture("network", &href, &n.to_plain_text(res)?, marker::FIGURE), None, None, None)
            }
            ConundrumComponentType::KanbanBoard(k) => kanban(&k.embed),
            ConundrumComponentType::KanbanList(k) => kanban(&k.embed),
            ConundrumComponentType::KanbanCard(k) => kanban(&k.embed),

            // Computation
            ConundrumComponentType::Logic(l) => logic(l, res)?,
            ConundrumComponentType::Template(t) => match t.report(&res) {
                Some(problem) => placeholder(&problem),
                None => t.children.render(res)?,
            },
            ConundrumComponentType::Table(t) => {
                if let Some(problem) = &t.prop_error {
                    warn(&res, "A table couldn't be shown", problem);
                    placeholder(&format!("Table: {problem}"))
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

fn placeholder(name: &str) -> String {
    format!("\\begin{{center}}\n  \\placeholder{{{}}}\n\\end{{center}}", text(name))
}

fn media(kind: &str, title: &str, address: Option<&str>) -> String {
    let title = text(title);
    let title = address.map(|a| format!("\\href{{{}}}{{{title}}}", url(a))).unwrap_or(title);
    format!("\\textbf{{{kind}.}}\\enspace {title}")
}

/// Each child in a column of its own, up to three, as in the Typst target.
fn grid(children: &Children, res: &ArcState) -> String {
    fn cells(children: &Children, res: &ArcState, out: &mut Vec<String>) {
        for child in &children.0 {
            match child {
                ParsedElement::MarkdownParagraph(p) if p.children.0.iter().any(ParsedElement::is_block_level) => {
                    cells(&p.children, res, out)
                }
                ParsedElement::Children(c) => cells(c, res, out),
                other if shows_nothing(other) => {}
                other => out.push(boxed(&compile_latex_element(other, res))),
            }
        }
    }
    let mut written = Vec::new();
    cells(children, res, &mut written);
    let columns = written.len().min(3);
    super::project::columns(&written, columns)
}

// MARK: Pictures

/// A picture the host provides: a file, or something drawn in its web view. Printed as `name` in a
/// box when it's missing.
fn picture(kind: &str, reference: &str, name: &str, placement: &str) -> String {
    marker::write(marker::PICTURE, &[kind, reference, name, placement])
}

/// A picture Typst draws, from its markup.
fn drawing(markup: &str, name: &str, placement: &str) -> String {
    picture(marker::DRAWING, markup, name, placement)
}

fn svg_image(svg: &str) -> String {
    format!("#image(bytes({}), format: \"svg\");", typst_string(svg))
}

/// LaTeX numbers a figure by its caption, so one with an id always gets one.
fn figure(pictures: &str, id: Option<&str>, caption: Option<&str>, title: Option<&str>) -> String {
    let caption = caption.map(argument).filter(|c| !c.is_empty());
    let title = title.map(argument).filter(|t| !t.is_empty()).map(|t| format!("  \\textbf{{{t}}}\\par\\medskip\n")).unwrap_or_default();
    let id = id.map(str::trim).filter(|id| !id.is_empty());
    with_notes(if id.is_none() && caption.is_none() {
                   format!("\\begin{{center}}\n{title}  {pictures}\n\\end{{center}}")
               } else {
                   let anchor = id.map(|id| format!("  \\label{{{}}}\n", label("fig", id))).unwrap_or_default();
                   format!("\\begin{{figure}}[htbp]\n\\centering\n{title}  {pictures}\n  \\caption{{{}}}\n{anchor}\\end{{figure}}",
                           caption.unwrap_or_default())
               })
}

fn image_figure(image: &Image, kind: &str, reference: &str, name: &str, res: ArcState) -> ConundrumModalResult<String> {
    let caption = match &image.caption {
        Some(c) => Some(c.render(res)?),
        None => None,
    };
    let inline = image.sizable.as_ref().is_some_and(|s| s.inline.is_some_and(|b| b.0));
    if inline && caption.is_none() && image.figure_index.is_none() {
        return Ok(picture(kind, reference, name, marker::INLINE));
    }
    Ok(figure(&picture(kind, reference, name, marker::FIGURE),
              image.figure_id.as_ref().map(|id| id.0.as_str()),
              caption.as_deref(),
              None))
}

/// Paper can't be swiped, so every picture is there, in order.
fn carousel_figure(carousel: &ImageCarousel, res: ArcState) -> ConundrumModalResult<String> {
    let (shared, own) = carousel.render_captions(&res)?;
    let pictures: Vec<String> =
        carousel.slides
                .iter()
                .zip(own)
                .map(|(slide, caption)| {
                    let name = slide.alt.as_ref().map(|a| a.0.as_str()).filter(|a| !a.trim().is_empty()).unwrap_or("Image");
                    let caption = caption.map(|c| format!("\\par\\smallskip\n{{\\small {}}}", argument(&c))).unwrap_or_default();
                    format!("\\centering\n{}{caption}", picture("image", &slide.src.0, name, marker::SMALL_FIGURE))
                })
                .collect();
    Ok(figure(&super::project::columns(&pictures, pictures.len().min(2)),
              carousel.figure_id.as_ref().map(|id| id.0.as_str()),
              shared.as_deref(),
              None))
}

fn kanban(embed: &crate::lang::lib::ui::components::academic::kanban::kanban_embed::KanbanEmbedProps) -> String {
    let href = embed.href.to_string();
    figure(&picture("kanban", &href, &embed.label(), marker::FIGURE), None, None, None)
}

fn plot<P: PlotlyPlot>(plot: &P, res: ArcState) -> ConundrumModalResult<String> {
    let common: &PlotCommonProps = plot.common();
    let render = |children: &Option<Children>| match children {
        Some(c) => c.render(Arc::clone(&res)).map(Some),
        None => Ok(None),
    };
    if let Some(problem) = plot_problem(plot) {
        warn(&res, plot.plot_name(), problem);
        return Ok(placeholder(&format!("{}: {problem}", plot.plot_name())));
    }
    let drawn = if plot.is_3d() {
        None
    } else {
        match plot_figure(plot, &res) {
            Ok(data) => chart(&data, common),
            // `plot_figure` has added it to the warnings.
            Err(problem) => return Ok(placeholder(&format!("{}: {problem}", plot.plot_name()))),
        }
    };
    let drawn = match drawn {
        Some(chart) => drawing(&format!("#{chart};"), &plot.describe(), marker::FIGURE),
        None => picture("plot", &common.dom_id, &plot.describe(), marker::FIGURE),
    };
    Ok(figure(&drawn, common.figure_id.as_deref(), render(&common.caption)?.as_deref(), render(&common.title)?.as_deref()))
}

fn logic(block: &LogicComponent, res: ArcState) -> ConundrumModalResult<String> {
    let problem = |message: &str| {
        let message = format!("Logic: {message}");
        if block.inline { format!("\\textbf{{{}}}", text(&message)) } else { placeholder(&message) }
    };
    if let Some(error) = &block.prop_error {
        warn(&res, "Logic block", error);
        return Ok(problem(error));
    }
    let mut parts: Vec<String> = Vec::new();
    if matches!(block.render, LogicRenderMode::Code | LogicRenderMode::Both) {
        parts.push(if block.inline { inline_code(&block.code) } else { code_listing(&block.code, "rust", None) });
    }
    if let Some(outcome) = block.outcome(&res) {
        if block.render == LogicRenderMode::All && !outcome.printed.is_empty() {
            parts.push(code_listing(&outcome.printed.join("\n"), "", None));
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
            parts.push(if block.inline { inline_math(latex, &res) } else { block_math(latex, false, None, &res) });
        } else if let Some(csv) = outcome.value_table.as_ref().filter(|_| !block.inline) {
            parts.push(data_table(&TableComponent { csv: csv.clone(),
                                                    ..Default::default() }));
        } else if let (Some(language), Some(value)) = (&outcome.value_code, &outcome.value) {
            parts.push(if block.inline { inline_code(value) } else { code_listing(value, language, None) });
        } else if let Some(value) = &outcome.value {
            parts.push(if value.contains('\n') { code_listing(value, "", None) } else { text(value) });
        }
    }
    Ok(parts.join(if block.inline { " " } else { "\n\n" }))
}
