//! The terminal compile target: ANSI-styled text. Elements without a terminal-specific look
//! use their Markdown, which reads well as is; nested content still renders for the terminal,
//! since `Children::render` follows the compile target.

use std::sync::Arc;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::{
            components::{
                attention::{admonition::admonition::Admonition, hint::hint::Hint, hl::hl::Highlight,
                            quote::quote_model::Quote, ul::ul::Underline},
                layout::card::card::Card,
            },
            ui_types::{children::Children, emphasis::emphasis_model::Emphasis},
        },
        runtime::{
            parse_conundrum_string::parse_elements,
            state::conundrum_error_variant::ConundrumModalResult,
            traits::{
                conundrum_input::{ArcState, ConundrumInput},
                markdown_component_result::MarkdownComponentResult,
                plain_text_component_result::PlainTextComponentResult,
                terminal_component_result::TerminalComponentResult,
            },
        },
    },
    output::text::{
        ansi::{self, AnsiColor},
        markdown_format as md, terminal_graphics,
        terminal_table::{Align, render_table},
    },
    parsers::{
        conundrum::{
            hr_with_children::hr_with_children_model::HrWithChildrenResult,
        },
        markdown::{
            code_block::{code_block_model::GeneralCodeBlock, parsed_codeblock::ParsedCodeBlockVariant},
            heading::heading_model::MarkdownHeadingResult,
            links::{markdown_link_target::MarkdownLinkTarget},
            lists::{
                ordered::ordered_list_model::OrderedListModel,
                task_list::{
                    task_list_item::task_list_completion_indicator::TaskListCompletionToken,
                    task_list_model::UnorderedTaskListModel,
                },
                unordered::unordered_list_model::UnorderedListModel,
            },
            paragraph::paragraph_model::MarkdownParagraphResult,
            table::{markdown_table_alignment_cell::MarkdownTableAlignmentCell, markdown_table_model::MarkdownTable},
        },
        react::conundrum_component::ConundrumComponentType,
    },
};

/// How many levels of Markdown output are read again; deeper (Markdown containing the component
/// that wrote it) is printed as is.
const MAX_MARKDOWN_DEPTH: u8 = 3;

/// Markdown written for something without a terminal look, read as Conundrum again and rendered
/// for the terminal: its math, emphasis, lists and code render instead of printing as syntax. If
/// it doesn't read as Conundrum (or the state stays locked), it's printed as it was.
///
/// Text that already holds an escape sequence was already rendered for the terminal (an image's
/// caption with inline math as a kitty image, or styled text) and is printed as it is: reading it
/// again would treat the escapes as Markdown (`ESC _G…` as italics) and print them as text.
pub fn markdown_for_terminal(markdown: String, res: ArcState) -> ConundrumModalResult<String> {
    if markdown.contains('\x1b') {
        return Ok(markdown);
    }
    // Never wait forever on the state: a held lock up the call stack would hang the render.
    let lock_wait = std::time::Duration::from_millis(500);
    match res.try_write_arc_for(lock_wait) {
        Some(mut state) if state.terminal_markdown_depth < MAX_MARKDOWN_DEPTH => state.terminal_markdown_depth += 1,
        _ => return Ok(markdown),
    }
    let rendered = {
        let mut input = ConundrumInput { input: markdown.as_str(),
                                         state: Arc::clone(&res) };
        parse_elements(&mut input).and_then(|elements| Children(elements).render(Arc::clone(&res)))
    };
    if let Some(mut state) = res.try_write_arc_for(lock_wait) {
        state.terminal_markdown_depth = state.terminal_markdown_depth.saturating_sub(1);
    }
    Ok(rendered.unwrap_or(markdown))
}

/// Width used for rules.
const RULE_WIDTH: usize = 64;

/// Columns a table leaves free at the right of the terminal.
const TABLE_MARGIN: usize = 4;

fn emphasis_color(emphasis: &Emphasis) -> AnsiColor {
    match emphasis {
        Emphasis::Info => AnsiColor::Blue,
        Emphasis::Error => AnsiColor::Red,
        Emphasis::Warn => AnsiColor::Yellow,
        Emphasis::Success => AnsiColor::Green,
        Emphasis::Primary => AnsiColor::Cyan,
        Emphasis::Important | Emphasis::Research => AnsiColor::Magenta,
        Emphasis::Highlight => AnsiColor::Yellow,
        Emphasis::Card => AnsiColor::Gray,
    }
}

impl TerminalComponentResult for ParsedElement {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        let output = match self {
            ParsedElement::Heading(h) => h.to_terminal(res),
            ParsedElement::MarkdownParagraph(p) => p.to_terminal(res),
            ParsedElement::BoldText(t) => Ok(ansi::bold(&t.children.render(res)?)),
            ParsedElement::ItalicText(t) => Ok(ansi::italic(&t.children.render(res)?)),
            ParsedElement::StrikeThroughText(t) => Ok(ansi::strike(&t.children.render(res)?)),
            ParsedElement::BoldAndItalicText(t) => Ok(ansi::bold(&ansi::italic(&t.children.render(res)?))),
            ParsedElement::InlineCode(c) => Ok(ansi::fg(AnsiColor::Cyan, &c.content)),
            ParsedElement::InlineMath(m) => Ok(terminal_graphics::inline_math(&res, m.body.0.trim())
                                                    .unwrap_or_else(|| ansi::fg(AnsiColor::Yellow, &m.body.0))),
            ParsedElement::BlockMath(m) => Ok(terminal_graphics::block_math(&res, m.body.0.trim()).unwrap_or_else(|| {
                                                  ansi::left_bar(&ansi::fg(AnsiColor::Yellow, m.body.0.trim()),
                                                                 AnsiColor::Yellow)
                                              })),
            ParsedElement::BlockQuote(q) => Ok(ansi::left_bar(&q.children.render(res)?, AnsiColor::Gray)),
            ParsedElement::ParsedCodeBlock(c) => c.to_terminal(res),
            ParsedElement::MarkdownLink(l) => l.to_terminal(res),
            ParsedElement::ParsedCitation(c) => Ok(ansi::dim(&format!("[@{}]", c.key))),
            ParsedElement::Tag(t) => Ok(ansi::fg(AnsiColor::Magenta, &format!("#{}", t.body.trim_start_matches('#')))),
            ParsedElement::Hr(_) => Ok(ansi::rule(RULE_WIDTH)),
            ParsedElement::HrWithChildren(h) => h.to_terminal(res),
            ParsedElement::UnorderedList(l) => l.to_terminal(res),
            ParsedElement::OrderedList(l) => l.to_terminal(res),
            ParsedElement::TaskList(l) => l.to_terminal(res),
            ParsedElement::Table(t) => t.to_terminal(res),
            ParsedElement::FootnoteAnchor(a) => Ok(ansi::dim(&format!("[{}]", a.idx))),
            ParsedElement::FootnoteFooter(f) => Ok(ansi::dim(&format!("[{}] {}", f.idx, f.content.render(res)?.trim()))),
            ParsedElement::ReactComponentSelfClosing(c) => c.component.to_terminal(res),
            ParsedElement::ReactComponentWithChildren(c) => c.component.to_terminal(res),
            ParsedElement::Children(c) => c.render(res),
            other => other.to_markdown(res),
        }?;
        Ok(self.separate_text_block(output))
    }
}

impl TerminalComponentResult for MarkdownHeadingResult {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        let text = self.children.render(Arc::clone(&res))?.trim().to_string();
        let mut s = match self.depth {
            1 => ansi::bold(&ansi::underline(&ansi::fg(AnsiColor::Magenta, &text))),
            2 => ansi::bold(&ansi::fg(AnsiColor::Blue, &text)),
            3 => ansi::bold(&ansi::fg(AnsiColor::Cyan, &text)),
            _ => ansi::bold(&text),
        };
        if let Some(subtitle) = &self.subtitle {
            let subtitle = subtitle.render(res)?;
            if !subtitle.trim().is_empty() {
                s += &format!("\n{}", ansi::dim(&ansi::italic(subtitle.trim())));
            }
        }
        Ok(s)
    }
}

impl TerminalComponentResult for MarkdownParagraphResult {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        let children = self.children.render(Arc::clone(&res))?;
        let terminator = self.terminator.to_terminal(Arc::clone(&res))?;
        if children.trim().is_empty() {
            Ok(terminator)
        } else {
            Ok(format!("{}{}", md::block(&children), terminator))
        }
    }
}

impl TerminalComponentResult for MarkdownLinkTarget {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        let text = ansi::underline(&ansi::fg(AnsiColor::Blue, &self.children().render(Arc::clone(&res))?));
        match self {
            MarkdownLinkTarget::Url(l) => Ok(ansi::hyperlink(&l.url, &text)),
            _ => Ok(text),
        }
    }
}

impl TerminalComponentResult for HrWithChildrenResult {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        let label = self.children.render(res)?;
        let label = label.trim();
        if label.is_empty() {
            return Ok(ansi::rule(RULE_WIDTH));
        }
        let side = RULE_WIDTH.saturating_sub(ansi::visible_width(label) + 2) / 2;
        Ok(format!("{} {} {}", ansi::rule(side), ansi::bold(label), ansi::rule(side)))
    }
}

// MARK: Code

impl TerminalComponentResult for ParsedCodeBlockVariant {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self {
            ParsedCodeBlockVariant::General(c) | ParsedCodeBlockVariant::AI(c) => c.to_terminal(res),
            // The diagram drawn with text.
            ParsedCodeBlockVariant::Mermaid(m) => m.to_plain_text(res),
            ParsedCodeBlockVariant::Dictionary(d) => d.to_markdown(res),
        }
    }
}

impl TerminalComponentResult for GeneralCodeBlock {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        let state = res.read_arc();
        let theme = state.ui_params.syntax_theme.clone().unwrap_or_default().to_string();
        let assets = Arc::clone(&state.highlight_assets);
        drop(state);
        let language = self.language.to_string();
        let code = self.content.trim_matches('\n');
        let lines = highlight_for_terminal(code, &language, &theme, &assets).unwrap_or_else(|| {
                                                                              code.lines().map(String::from).collect()
                                                                          });
        let bar = ansi::dim("│");
        let mut out = ansi::dim(&format!("╭─ {}", self.get_title().unwrap_or_else(|| self.language.markdown_representation())));
        for line in lines {
            out += &format!("\n{} {}", bar, line);
        }
        out += &format!("\n{}", ansi::dim("╰─"));
        Ok(out)
    }
}

use crate::parsers::markdown::code_block::general::highlight_lines::highlight_lines;

/// Highlights `code` with syntect in 24-bit color, one string per line, each ending with a reset.
fn highlight_for_terminal(code: &str,
                          language: &str,
                          theme: &str,
                          assets: &Arc<parking_lot::Mutex<syntect_assets::assets::HighlightingAssets>>)
                          -> Option<Vec<String>> {
    let data = assets.lock();
    let syntax_set = data.get_syntax_set().ok()?;
    let syntax = syntax_set.find_syntax_by_name(language)?;
    let mut lines = Vec::new();
    for ranges in highlight_lines(code, syntax_set, syntax, data.get_theme(theme)).ok()? {
        let escaped = syntect::util::as_24_bit_terminal_escaped(&ranges, false);
        lines.push(format!("{}\x1b[0m", escaped.trim_end_matches('\n')));
    }
    Some(lines)
}

// MARK: Lists and tables

fn render_list_items<'a>(res: &ArcState,
                         items: impl Iterator<Item = (String,
                                                      &'a crate::lang::lib::ui::ui_types::children::Children,
                                                      &'a Option<crate::lang::lib::ui::ui_types::children::Children>)>)
                         -> ConundrumModalResult<String> {
    let mut lines = Vec::new();
    for (marker, heading, body) in items {
        let heading = heading.render(Arc::clone(res))?;
        let body = match body {
            Some(b) => Some(b.render(Arc::clone(res))?),
            None => None,
        };
        lines.push(md::list_item(&marker, &heading, body.as_deref()));
    }
    Ok(lines.join("\n"))
}

impl TerminalComponentResult for UnorderedListModel {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_list_items(&res, self.items.iter().map(|i| (ansi::dim("•"), &i.heading, &i.body)))
    }
}

impl TerminalComponentResult for OrderedListModel {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_list_items(&res,
                          self.items.iter().enumerate().map(|(idx, i)| {
                                                           (ansi::dim(&format!("{}.", i.n.unwrap_or(idx as i32 + 1))),
                                                            &i.heading,
                                                            &i.body)
                                                       }))
    }
}

impl TerminalComponentResult for UnorderedTaskListModel {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        render_list_items(&res,
                          self.items.iter().map(|i| {
                                               let marker = match i.status {
                                                   TaskListCompletionToken::Complete => ansi::fg(AnsiColor::Green, "✔"),
                                                   TaskListCompletionToken::Incomplete => String::from("☐"),
                                                   TaskListCompletionToken::Pending => ansi::fg(AnsiColor::Yellow, "◐"),
                                                   TaskListCompletionToken::Important => ansi::fg(AnsiColor::Red, "!"),
                                                   TaskListCompletionToken::Uncertain => ansi::fg(AnsiColor::Magenta, "?"),
                                               };
                                               (marker, &i.heading, &i.body)
                                           }))
    }
}

impl TerminalComponentResult for MarkdownTable {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        let (heading, rows) = self.rendered_cells(res.clone())?;
        let unescape = |cells: Vec<String>| cells.into_iter().map(|c| c.replace("\\|", "|")).collect::<Vec<String>>();
        let heading = unescape(heading);
        let rows: Vec<Vec<String>> = rows.into_iter().map(unescape).collect();
        let alignments: Vec<Align> = self.alignment
                                         .cells()
                                         .iter()
                                         .map(|a| match a {
                                             MarkdownTableAlignmentCell::Right => Align::Right,
                                             MarkdownTableAlignmentCell::Center => Align::Center,
                                             _ => Align::Left,
                                         })
                                         .collect();
        // A little narrower than the terminal, for tables indented inside admonitions and lists.
        let max_width = res.read_arc().terminal_width.map(|w| w.saturating_sub(TABLE_MARGIN));
        Ok(render_table(&heading, &rows, &alignments, max_width))
    }
}

// MARK: Components

impl TerminalComponentResult for ConundrumComponentType {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        match self {
            ConundrumComponentType::Admonition(a) => a.to_terminal(res),
            ConundrumComponentType::Hint(h) => h.to_terminal(res),
            ConundrumComponentType::Card(c) => c.to_terminal(res),
            ConundrumComponentType::Quote(q) => q.to_terminal(res),
            ConundrumComponentType::Hr(h) => h.to_terminal(res),
            ConundrumComponentType::Hl(h) => h.to_terminal(res),
            ConundrumComponentType::Ul(u) => u.to_terminal(res),
            ConundrumComponentType::LinePlot(p) => p.to_terminal(res),
            ConundrumComponentType::ScatterPlot(p) => p.to_terminal(res),
            ConundrumComponentType::BarChart(p) => p.to_terminal(res),
            ConundrumComponentType::PieChart(p) => p.to_terminal(res),
            ConundrumComponentType::LinePlot3d(p) => p.to_terminal(res),
            ConundrumComponentType::ScatterPlot3d(p) => p.to_terminal(res),
            ConundrumComponentType::SurfacePlot(p) => p.to_terminal(res),
            ConundrumComponentType::VectorFieldPlot(p) => p.to_terminal(res),
            ConundrumComponentType::QuiverPlot(p) => p.to_terminal(res),
            ConundrumComponentType::VolumePlot(p) => p.to_terminal(res),
            ConundrumComponentType::DistributionPlot(p) => p.to_terminal(res),
            ConundrumComponentType::CarpetContourPlot(p) => p.to_terminal(res),
            ConundrumComponentType::PolarPlot(p) => p.to_terminal(res),
            ConundrumComponentType::CDRMXPresentation(p) => p.to_terminal(res),
            ConundrumComponentType::CDRMXSlide(s) => s.to_terminal(res),
            // No terminal look of its own: its Markdown (a template, a Logic block's output with
            // symbolic math as `$$…$$`) is read again as Conundrum, so it renders for the terminal
            // instead of printing as syntax.
            other => markdown_for_terminal(other.to_markdown(Arc::clone(&res))?, res),
        }
    }
}

impl TerminalComponentResult for Admonition {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        let color = emphasis_color(&self.emphasis.clone().unwrap_or_default());
        let title = self.title.render(Arc::clone(&res))?;
        let body = self.children.render(res)?;
        Ok(ansi::left_bar(&format!("{}\n{}", ansi::bold(&ansi::fg(color, title.trim())), body.trim_matches('\n')), color))
    }
}

impl TerminalComponentResult for Hint {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        let color = emphasis_color(&self.emphasis);
        let label = self.get_label(Arc::clone(&res))?;
        Ok(format!("{} {}", ansi::bold(&ansi::fg(color, &format!("{}:", label.trim()))), self.children.render(res)?.trim()))
    }
}

impl TerminalComponentResult for Card {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        let mut s = ansi::bold(self.title.render(Arc::clone(&res))?.trim());
        if let Some(subtitle) = self.subtitle_string(Arc::clone(&res)).filter(|s| !s.trim().is_empty()) {
            s += &format!("\n{}", ansi::dim(subtitle.trim()));
        }
        s += &format!("\n\n{}", self.children.render(res)?.trim_matches('\n'));
        Ok(ansi::left_bar(&s, AnsiColor::Gray))
    }
}

impl TerminalComponentResult for Quote {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        let mut s = ansi::italic(self.content.render(Arc::clone(&res))?.trim());
        if let Some(source) = &self.source {
            s += &format!("\n{}", ansi::dim(&format!("— {}", source.render(res)?.trim())));
        }
        Ok(ansi::left_bar(&s, AnsiColor::Gray))
    }
}

impl TerminalComponentResult for Highlight {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(ansi::bold(&ansi::fg(emphasis_color(&self.emphasis), &self.children.render(res)?)))
    }
}

impl TerminalComponentResult for Underline {
    fn to_terminal(&self, res: ArcState) -> ConundrumModalResult<String> {
        Ok(ansi::underline(&self.children.render(res)?))
    }
}

#[cfg(test)]
mod markdown_for_terminal_tests {
    use crate::lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    };

    fn terminal(content: &str) -> String {
        run_conundrum(ParseConundrumOptions { content: content.to_string(),
                                              target: ConundrumCompileTarget::Terminal,
                                              trusted: true,
                                              ..Default::default() }).expect("Renders")
                                                                     .content
    }

    #[test]
    fn terminal_output_is_not_read_again() {
        use std::sync::Arc;

        use parking_lot::RwLock;

        use crate::{
            lang::runtime::state::parse_state::ParseState,
            output::text::{terminal::markdown_for_terminal, terminal_graphics::kitty_escape},
        };

        // An image caption whose inline math is already a kitty image.
        let markdown = format!("![plot](plot.png)\n\n_the unfitted {}   value._", kitty_escape(&[1, 2, 3], Some(1), Some(3)));
        let state = Arc::new(RwLock::new(ParseState::default()));
        assert_eq!(markdown_for_terminal(markdown.clone(), state).expect("Renders"), markdown);
    }

    #[test]
    fn symbolic_logic_output_renders_as_math() {
        let output = terminal("<Logic>\nexpr(\"x^2 + 1\")\n</Logic>\n");
        assert!(!output.contains("$$"), "Math printed as syntax: {output:?}");
        assert!(output.contains("x^"), "The LaTeX is missing: {output:?}");
    }
}
