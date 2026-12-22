use std::sync::Arc;

use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{
    ecosystem::kanban::kanban_events::KanbanItemKind,
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::components::{academic::kanban::kanban_embed::KanbanEmbedProps, component_trait::ConundrumComponent},
        runtime::{
            state::conundrum_error_variant::ConundrumModalResult,
            traits::{
                conundrum_input::ArcState, fluster_component_result::ConundrumComponentResult,
                html_js_component_result::HtmlJsComponentResult, markdown_component_result::MarkdownComponentResult,
                plain_text_component_result::PlainTextComponentResult,
            },
        },
    },
    output::general::component_constants::{
        any_component_id::AnyComponentName, component_names::EmbeddableComponentName,
    },
    parsers::conundrum::logic::object::object::ConundrumObject,
};

/// ## KanbanCard
///
/// Shows one card, from the host's library.
///
/// ### Properties
///
/// - `id`: the ID given to the card when it was made, or since.
/// - Every sizable property.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanCardComponent {
    pub embed: KanbanEmbedProps,
}

impl HtmlJsComponentResult for KanbanCardComponent {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        self.embed.to_html(&res)
    }
}

impl PlainTextComponentResult for KanbanCardComponent {
    fn to_plain_text(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(self.embed.label())
    }
}

impl MarkdownComponentResult for KanbanCardComponent {
    fn to_markdown(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(self.embed.label())
    }
}

impl ConundrumComponent for KanbanCardComponent {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::KanbanCard)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        Ok(KanbanCardComponent { embed: KanbanEmbedProps::from_props(KanbanItemKind::Card, &props, &state)? })
    }
}

impl ConundrumComponentResult for KanbanCardComponent {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let html = res.read_arc().targets_html_js();
        if html { self.to_html_js_component(Arc::clone(&res)) } else { self.to_plain_text(res) }
    }
}
