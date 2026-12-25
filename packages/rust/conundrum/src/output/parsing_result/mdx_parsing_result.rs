use gray_matter::{Matter, engine::YAML};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use typeshare::typeshare;

use crate::{
    cdrmx::presentation_result::CDRMXPresentationResult,
    lang::runtime::state::{
        conundrum_error::ConundrumError,
        conundrum_error_variant::{ConundrumErrorVariant, ConundrumResult},
    },
    output::{
        html::glue::component_glue_manager::AnyComponentKey,
        parsing_result::{
            ai_serialization_request::AiSerializationRequestPhase1,
            asset_reference_result::{AssetReferenceResult, AssetType},
            dictionary_result::DictionaryEntryResult,
            front_matter::{FrontMatterParser, FrontMatterResult},
            note_outgoing_link_result::NoteOutgoingLinkResult,
            tag_result::TagResult,
        },
    },
    parsers::markdown::{
        heading::heading_model::MarkdownHeadingStringifiedResult,
        markdown_extensions::footnote::footnote_result::RenderedFootnoteResult,
    },
};

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, specta::Type)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct MdxParsingResult {
    pub note_id: Option<String>,
    pub content: String,
    pub tags: Vec<TagResult>,
    pub front_matter: Option<FrontMatterResult>,
    pub ordered_citation_keys: Vec<String>,
    pub dictionary_entries: Vec<DictionaryEntryResult>,
    pub outgoing_links: Vec<NoteOutgoingLinkResult>,
    /// The library assets the note uses (recordings, images, videos, 3D models), each once, in
    /// the order they first appear. Appended as each component and link is parsed.
    pub assets: Vec<AssetReferenceResult>,
    pub toc: Vec<MarkdownHeadingStringifiedResult>,
    /// Always set to false initially, but can be set to true by certain parsers
    /// to avoid further parsing.
    pub ignore_all_parsers: bool,
    pub ai_secondary_parse_requests: Vec<AiSerializationRequestPhase1>,
    /// The map of the user provided equation id (to the `EqRef` component) and
    /// the index that the equation appears.
    pub eq_ref_map: HashMap<String, u32>,
    /// The map of the user provided figure id (images and plots, referenced by the `FigRef`
    /// component) and the zero based index of that figure. Only figures with an id are numbered.
    pub fig_ref_map: HashMap<String, u32>,
    pub warnings: Vec<ConundrumError>,
    /// A map of type `Map<The anchor index of the footnote, FootnoteResult>`.
    /// This field isn't populated until the footnotes are rendered at the end,
    /// so don't rely on this data during parsing *or* compilation. Use the
    /// field on `ParseState` instead.
    pub footnotes: HashMap<i32, RenderedFootnoteResult>,
    /// Set when the note is a presentation or contains one: whether to show it in the
    /// presentation view, and the line each slide starts at.
    pub presentation: Option<CDRMXPresentationResult>,
    included_components: Vec<AnyComponentKey>,
}

impl Default for MdxParsingResult {
    fn default() -> Self {
        Self {
            note_id: None,
            content: "".to_string(),
            tags: Vec::new(),
            front_matter: Default::default(),
            ordered_citation_keys: Vec::new(),
            dictionary_entries: Vec::new(),
            toc: Vec::new(),
            footnotes: HashMap::new(),
            presentation: None,
            outgoing_links: Vec::new(),
            assets: Vec::new(),
            ignore_all_parsers: false,
            eq_ref_map: HashMap::new(),
            fig_ref_map: HashMap::new(),
            warnings: Vec::new(),
            included_components: Vec::new(),
            ai_secondary_parse_requests: Vec::new(),
        }
    }
}

impl MdxParsingResult {
    /// Numbers a figure with a user provided id, returning its zero based index. Registering the
    /// same id again returns the index it already has, so figures keep their numbers when a
    /// component is parsed more than once.
    pub fn register_figure(&mut self, id: &str) -> u32 {
        let next = self.fig_ref_map.len() as u32;
        *self.fig_ref_map.entry(id.to_string()).or_insert(next)
    }

    pub fn contains_tag(&self, tag_body: &str) -> bool {
        self.tags.iter().any(|x| x.body == tag_body)
    }

    pub fn contains_outgoing_link(&self, link_note_id: &str) -> bool {
        self.outgoing_links
            .iter()
            .any(|x| x.link_to_note_id == link_note_id)
    }

    /// Records an asset the note uses. Recording the same one again does nothing, so a component
    /// parsed more than once is listed once.
    pub fn add_asset(&mut self, asset_type: AssetType, id: &str) {
        let id = id.trim();
        if id.is_empty() || self.assets.iter().any(|a| a.asset_type == asset_type && a.id == id) {
            return;
        }
        self.assets.push(AssetReferenceResult { asset_type, id: id.to_string() });
    }

    pub fn get_included_components(&self) -> Vec<AnyComponentKey> {
        self.included_components.clone()
    }

    pub fn append_embeddable_component(&mut self, name: &AnyComponentKey) {
        if !self.included_components.iter().any(|x| x == name) {
            self.included_components.push(name.clone());
        }
    }
}

impl MdxParsingResult {
    /// This will not return a parsed item, but rather an empty template that
    /// can be passed to a series of MdxParsers to apply the necessary
    /// properties and changes.
    ///
    /// Front matter that can't be read is ignored. [`Self::from_note`] says so instead.
    pub fn from_initial_mdx_content(content: &str) -> MdxParsingResult {
        Self::from_note(content).unwrap_or_else(|_| Self::new(content.to_string(), None))
    }

    /// The note's text without its front matter, and what the front matter says.
    pub fn from_note(content: &str) -> ConundrumResult<MdxParsingResult> {
        let note = Matter::<YAML>::new().parse(content).map_err(|_| ConundrumErrorVariant::FrontMatterError)?;
        let front_matter = note.data.map(|data| FrontMatterResult::from_gray_matter(data, &note.matter));
        Ok(Self::new(note.content, front_matter))
    }

    fn new(content: String, front_matter: Option<FrontMatterResult>) -> MdxParsingResult {
        MdxParsingResult {
            note_id: None,
            content,
            tags: Vec::new(),
            outgoing_links: Vec::new(),
            assets: Vec::new(),
            toc: Vec::new(),
            ordered_citation_keys: Vec::new(),
            dictionary_entries: Vec::new(),
            footnotes: HashMap::new(),
            presentation: None,
            front_matter,
            ignore_all_parsers: false,
            eq_ref_map: HashMap::new(),
            fig_ref_map: HashMap::new(),
            warnings: Vec::new(),
            included_components: Vec::new(),
            ai_secondary_parse_requests: Vec::new(),
        }
    }
}
