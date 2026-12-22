use std::sync::Arc;

use askama::Template;
use serde::{Deserialize, Serialize};
use typeshare::typeshare;
use winnow::error::ErrMode;

use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        lib::ui::{
            components::{
                academic::{
                    network::{network_html_templ::NetworkHtmlTemplate, network_strategy::NetworkStrategy},
                    plotting::{plot_core::plot_data::get_number, themeing::plot_theme_props::PlotThemeProps},
                },
                component_trait::ConundrumComponent,
            },
            shared_props::sizable::{SizablePropsGroup, SizablePropsOutputTarget},
            ui_traits::jsx_prop_representable::FromJsxPropsOptional,
        },
        runtime::{
            state::{
                conundrum_error::{ConundrumError, ConundrumErrorPurpose},
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
                parse_state::ParseState,
            },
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

/// ## Network
///
/// An interactive 3D graph of the notes related to one note, or of every note, drawn in the
/// browser by the `<cdrm-network>` web component (`conundrum_ts/src/web_components/network`).
///
/// The compiler never sees the notes. It writes the URL of the note's network, and the host
/// answers it with JSON (see "Network" in `docs/provider_api.md`).
///
/// ### Properties
///
/// - `origin` (optional): the front matter `id` of the note to start from. Defaults to the note
///   being compiled, except with `strategy="all"`, which only emphasizes a note named here.
/// - `strategy` (optional): a [`NetworkStrategy`] or an array of them. Defaults to `["link"]`.
///   `"all"`, every link in every note, can't be in an array.
/// - `zoom` (optional): how close the network starts. Defaults to 1, which fits all of it. Above
///   1 it starts closer, looking at the origin.
/// - The theme properties of the plots ([`PlotThemeProps`]) and every sizable property.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NetworkComponent {
    /// The network's URL, without its strategies. Empty when there's a `problem`.
    pub href: String,
    pub strategies: Vec<NetworkStrategy>,
    /// How close the network starts. 1 fits all of it, and 2 is twice as close.
    pub zoom: f64,
    pub theme: PlotThemeProps,
    pub sizable: SizablePropsGroup,
    /// Why the network can't be shown.
    pub problem: Option<String>,
}

impl NetworkComponent {
    const LABEL: &str = "Note network";

    /// The network's URL in the host's library, or why there isn't one. The network of all notes
    /// doesn't start from the current note, so its URL has no note unless `origin` names one.
    fn asset_url(state: &ArcState, origin: Option<String>, all: bool) -> Result<String, String> {
        let state = state.read_arc();
        let origin =
            origin.or_else(|| all.then(String::new))
                  .or_else(|| state.note_id.clone().filter(|id| !id.trim().is_empty()))
                  .or_else(|| state.data.front_matter.as_ref().and_then(|f| f.user_defined_id.clone()))
                  .ok_or("This note has no id, so its network can't be found. Add an `id` to its front matter, or name a note with `origin=\"…\"`.")?;
        state.ui_params
             .asset_url("network", origin.trim())
             .ok_or_else(|| "Network needs an app with a library of notes, like Fluster.".to_string())
    }

    /// `strategy={["link", "tag"]}` or `strategy="link"`, without repeats. `all` is only allowed
    /// as a string: it already has every note, so there's nothing to combine it with.
    fn strategies_from_props(props: &ConundrumObject) -> ConundrumModalResult<Vec<NetworkStrategy>> {
        let invalid = || {
            ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details(
                "Invalid network strategy",
                "`strategy` is a list of `link`, `topic`, `subject`, `bib-entry` and `tag`, like `strategy={[\"link\", \"tag\"]}`. To show every note, use `strategy=\"all\"` on its own, not in a list.",
            )))
        };
        if !props.data.contains_key("strategy") {
            return Ok(vec![NetworkStrategy::default()]);
        }
        let (names, is_array) = match props.get_array("strategy") {
            Some(array) => (array.as_strings().ok_or_else(invalid)?, true),
            None => (vec![props.get_string("strategy", None).map_err(|_| invalid())?.0], false),
        };
        let mut strategies = Vec::new();
        for name in names {
            let strategy = name.trim().parse::<NetworkStrategy>().map_err(|_| invalid())?;
            if is_array && strategy == NetworkStrategy::All {
                return Err(invalid());
            }
            if !strategies.contains(&strategy) {
                strategies.push(strategy);
            }
        }
        if strategies.is_empty() {
            strategies.push(NetworkStrategy::default());
        }
        Ok(strategies)
    }

    /// `zoom={2}`. 1 when it's left out.
    fn zoom_from_props(props: &ConundrumObject) -> ConundrumModalResult<f64> {
        if !props.data.contains_key("zoom") {
            return Ok(1.0);
        }
        get_number(props, "zoom").filter(|zoom| zoom.is_finite() && *zoom > 0.0).ok_or_else(|| {
            ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::from_msg_and_details(
                "Invalid network zoom",
                "`zoom` is a number above 0, like `zoom={2}` to start twice as close or `zoom={0.5}` to start farther away.",
            )))
        })
    }

    pub fn is_block_level(&self) -> bool {
        !self.sizable.inline.as_ref().is_some_and(|inline| inline.0)
    }
}

impl HtmlJsComponentResult for NetworkComponent {
    fn to_html_js_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        for problem in self.problem.iter().chain(self.theme.error.iter()) {
            let mut warning = ConundrumError::from_msg_and_details("Network", problem);
            warning.purpose = Some(ConundrumErrorPurpose::Warn);
            ParseState::report_warning(&res, warning);
        }
        if self.problem.is_some() {
            return Ok(format!(r#"<div class="cdrm-network-missing not-prose my-4 px-3 py-2 rounded-lg border text-sm text-fd-muted-foreground">{}</div>"#,
                              Self::LABEL));
        }
        // Both modes, like the plots, so the network can follow the app without compiling again.
        let theme = serde_json::json!({ "light": self.theme.light.colorway, "dark": self.theme.dark.colorway });
        NetworkHtmlTemplate { classes: format!("block my-6 {}",
                                               self.sizable.as_class(SizablePropsOutputTarget::General)),
                              href: self.href.clone(),
                              strategies: self.strategies
                                              .iter()
                                              .map(|s| s.to_string())
                                              .collect::<Vec<_>>()
                                              .join(" "),
                              zoom: self.zoom,
                              theme: theme.to_string() }
        .render()
        .map_err(|_| {
            ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
        })
    }
}

impl PlainTextComponentResult for NetworkComponent {
    fn to_plain_text(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(Self::LABEL.to_string())
    }
}

impl MarkdownComponentResult for NetworkComponent {
    fn to_markdown(&self, _: ArcState) -> ConundrumModalResult<String> {
        Ok(Self::LABEL.to_string())
    }
}

impl ConundrumComponent for NetworkComponent {
    fn get_component_id() -> AnyComponentName {
        AnyComponentName::UserEmbedded(EmbeddableComponentName::Network)
    }

    fn from_props(props: ConundrumObject, _: Option<Vec<ParsedElement>>, state: ArcState) -> ConundrumModalResult<Self>
        where Self: Sized {
        let origin =
            props.get_string("origin", None).ok().map(|s| s.0.trim().to_string()).filter(|s| !s.is_empty());
        let strategies = Self::strategies_from_props(&props)?;
        let all = strategies.contains(&NetworkStrategy::All);
        let (href, problem) = match Self::asset_url(&state, origin, all) {
            Ok(href) => (href, None),
            Err(problem) => (String::new(), Some(problem)),
        };
        Ok(NetworkComponent { href,
                              problem,
                              strategies,
                              zoom: Self::zoom_from_props(&props)?,
                              theme: PlotThemeProps::from_props(&props),
                              sizable: SizablePropsGroup::from_jsx_props(&props, "")? })
    }
}

impl ConundrumComponentResult for NetworkComponent {
    fn to_conundrum_component(&self, res: ArcState) -> ConundrumModalResult<String> {
        let html = res.read_arc().targets_html_js();
        if html { self.to_html_js_component(Arc::clone(&res)) } else { self.to_plain_text(res) }
    }
}
