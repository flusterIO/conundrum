use askama::Template;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;
use winnow::error::ErrMode;

use crate::{
    ecosystem::kanban::kanban_events::KanbanItemKind,
    lang::{
        lib::ui::{
            components::academic::kanban::kanban_html_templ::KanbanHtmlTemplate,
            shared_props::sizable::{SizablePropsGroup, SizablePropsOutputTarget},
            ui_traits::jsx_prop_representable::FromJsxPropsOptional,
        },
        runtime::{
            state::{
                conundrum_error::{ConundrumError, ConundrumErrorPurpose},
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
                parse_state::ParseState,
            },
            traits::conundrum_input::ArcState,
        },
    },
    parsers::conundrum::logic::object::object::ConundrumObject,
};

/// What `KanbanBoard`, `KanbanList` and `KanbanCard` share: a reference to something in the host's
/// library.
///
/// The compiler never sees the board. It writes the item's URL, the host answers it with JSON (see
/// "Kanban" in `docs/provider_api.md`), and the host's own web component draws it.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanEmbedProps {
    pub kind: KanbanItemKind,
    /// The `user_defined_id` of the board, list or card.
    pub user_defined_id: String,
    /// Empty when there's a `problem`.
    pub href: String,
    pub sizable: SizablePropsGroup,
    /// Why it can't be shown.
    pub problem: Option<String>,
}

impl KanbanEmbedProps {
    pub fn from_props(kind: KanbanItemKind, props: &ConundrumObject, state: &ArcState) -> ConundrumModalResult<Self> {
        let user_defined_id =
            props.get_string("id", None).ok().map(|s| s.0.trim().to_string()).unwrap_or_default();
        let href = if user_defined_id.is_empty() {
            Err(format!("Say which {kind} to show with its ID, like `<{} id=\"thesis\" />`.", Self::tag(&kind)))
        } else {
            state.read_arc()
                 .ui_params
                 .asset_url("kanban", &format!("{kind}/{user_defined_id}"))
                 .ok_or_else(|| format!("{} needs an app with Kanban boards, like Fluster.", Self::tag(&kind)))
        };
        let (href, problem) = match href {
            Ok(href) => (href, None),
            Err(problem) => (String::new(), Some(problem)),
        };
        Ok(KanbanEmbedProps { kind,
                              user_defined_id,
                              href,
                              problem,
                              sizable: SizablePropsGroup::from_jsx_props(props, "")? })
    }

    fn tag(kind: &KanbanItemKind) -> &'static str {
        match kind {
            KanbanItemKind::Board => "KanbanBoard",
            KanbanItemKind::List => "KanbanList",
            KanbanItemKind::Card => "KanbanCard",
        }
    }

    /// "Kanban card: inertia"
    pub fn label(&self) -> String {
        if self.user_defined_id.is_empty() {
            format!("Kanban {}", self.kind)
        } else {
            format!("Kanban {}: {}", self.kind, self.user_defined_id)
        }
    }

    pub fn is_block_level(&self) -> bool {
        !self.sizable.inline.as_ref().is_some_and(|inline| inline.0)
    }

    pub fn to_html(&self, res: &ArcState) -> ConundrumModalResult<String> {
        if let Some(problem) = &self.problem {
            let mut warning = ConundrumError::from_msg_and_details(Self::tag(&self.kind), problem);
            warning.purpose = Some(ConundrumErrorPurpose::Warn);
            ParseState::report_warning(res, warning);
        }
        let classes = if self.problem.is_some() {
            "cdrm-kanban-missing block not-prose my-4 px-3 py-2 rounded-lg border text-sm text-fd-muted-foreground".to_string()
        } else {
            format!("block not-prose my-6 {}", self.sizable.as_class(SizablePropsOutputTarget::General))
        };
        KanbanHtmlTemplate { kind: self.kind.to_string(),
                             classes,
                             href: self.href.clone(),
                             reference: self.user_defined_id.clone(),
                             label: self.label() }
        .render()
        .map_err(|_| {
            ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
        })
    }
}
