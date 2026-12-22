use crate::lang::runtime::{
    state::conundrum_error_variant::ConundrumModalResult, traits::conundrum_input::ArcState,
};

pub trait TypstComponentResult {
    /// Output to typst when the new OutputTarget::Typst is selected.
    fn to_typst_component(&self, res: ArcState) -> ConundrumModalResult<String>;
}
