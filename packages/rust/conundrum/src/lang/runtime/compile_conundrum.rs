use crate::lang::elements::parsed_elements::ParsedElement;
use crate::lang::runtime::state::conundrum_error_variant::ConundrumModalResult;
use crate::lang::runtime::state::parse_state::ConundrumCompileTarget;
use crate::lang::runtime::traits::conundrum_input::ArcState;
use crate::lang::runtime::traits::html_js_component_result::HtmlJsComponentResult;
use crate::lang::runtime::traits::markdown_component_result::MarkdownComponentResult;
use crate::lang::runtime::traits::mdx_component_result::MdxComponentResult;
use crate::lang::runtime::traits::plain_text_component_result::PlainTextComponentResult;
use crate::lang::runtime::traits::terminal_component_result::TerminalComponentResult;
use crate::output::latex::latex_target::compile_latex_element;
use crate::output::typst::typst_target::compile_typst_element;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use std::sync::Arc;

/// Compiles one element for the state's compile target.
pub fn compile_element(em: &ParsedElement, res: &ArcState) -> ConundrumModalResult<String> {
    // Read the target and release the lock before rendering, since rendering can write to the
    // state.
    let target = res.read_arc().compile_target.clone();
    match target {
        ConundrumCompileTarget::Html => em.to_html_js_component(Arc::clone(res)),
        ConundrumCompileTarget::PlainText => em.to_plain_text(Arc::clone(res)),
        ConundrumCompileTarget::Markdown => em.to_markdown(Arc::clone(res)),
        ConundrumCompileTarget::Terminal => em.to_terminal(Arc::clone(res)),
        ConundrumCompileTarget::Mdx | ConundrumCompileTarget::Jsx => em.to_mdx_component(Arc::clone(res)),
        ConundrumCompileTarget::Typst => Ok(compile_typst_element(em, res)),
        ConundrumCompileTarget::Latex => Ok(compile_latex_element(em, res)),
        // Math mode compiles a single expression elsewhere; for a document, use HTML.
        ConundrumCompileTarget::MathModeSvg => em.to_html_js_component(Arc::clone(res)),
    }
}

pub fn compile_elements(elements: &[ParsedElement], res: &ArcState) -> ConundrumModalResult<String> {
    let mut s = String::from("");
    for em in elements.iter() {
        s += compile_element(em, res)?.as_str();
    }
    Ok(s)
}

pub fn compile_elements_multi_threaded(elements: &[ParsedElement], res: &ArcState) -> ConundrumModalResult<String> {
    let r: String = elements.par_iter()
                            .filter_map(|em| compile_element(em, res).ok())
                            .collect::<Vec<String>>()
                            .join("");
    Ok(r)
}
