use fake::Dummy;
use parking_lot::Mutex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};
use syntect_assets::assets::HighlightingAssets;
use typeshare::typeshare;

use crate::{
    lang::runtime::{
        state::{
            citation_list::CitationList, conundrum_error_variant::ConundrumModalResult,
            dom_data::DomData, footnote_manager::FootnoteManager, ui_params::UIParams,
        },
        traits::conundrum_input::ConundrumInput,
    },
    output::{
        general::component_constants::parser_ids::ParserId,
        html::dom::dom_id::DOMId,
        parsing_result::{
            cdrmx_parse_state::CDRMXParseState,
            dictionary_result::{DictionaryEntryResult, DictionaryEntryResultUnCompiled},
            mdx_parsing_result::MdxParsingResult,
        },
    },
    parsers::{conundrum::rhai::logic_runtime::LogicRuntime, markdown::heading_sluggger::Slugger},
};

/// The goal with these modifiers is to have a few different compile targets
/// (markdown, mdx, jsx, eventually straight to html/js, and then to an AST that
/// can be handled by other UI ecosystems), and these modifiers is how we can
/// achieve that.
///
/// All modifiers that start with `TargetXYZ` are applied as sort of a
/// collection of other modifiers, or at least that's how they're intended to
/// work.
#[typeshare::typeshare]
#[derive(
    Debug, PartialEq, Eq, Serialize, Deserialize, Clone, Copy, JsonSchema, specta::Type, Dummy,
)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum ConundrumModifier {
    HideEmojis,
    /// The goal with this flag is to make **some** components collapsable to be
    /// inline, even when they traditionally are not. This will likely be
    /// buggy, producing some good output in some cases but some
    /// questionable output in others.
    ///
    /// As the list of component properties grows, this output will become
    /// customizable directly in your note.
    PreferInlineMarkdownSyntax,
    /// Use this alongside a math-mode target to output math in an inline style.
    MathModeInline,
    /// This is really only useful for when your environment can't support any
    /// other output format.
    DecoratedPlainText,
    /// Set this flag when the output is intended to be consumed by AI, probably
    /// with the `.PreferMarkdownSyntax` flag.
    ForAIInput,
    /// When this component is to be used for search text input, all of the
    /// component jsx and mdx syntax will be removed, leaving only
    /// searchable text.
    ForSearchInput,
    /// Don't touch the code blocks, just return them exactly as is.
    CodeBlocksAsIs,
    /// Output a standalone application capable of being viewed completely
    /// offline, with all fonts, javascript and rendered math embedded directly
    /// into a single html file.
    Standalone,
    /// This is currently required in React environments to work around the
    /// React render cycle. Since almost everything is wrapepd in a series
    /// of iiife's, kind of working like React's useEffect hook, embedding
    /// the javascript as a script tag will ensure that the components
    /// all have the proper listeners applied. So far it comes out to only about
    /// 200 lines of javascript.
    EmbedJavascript,
    /// Render `Model` components with Apple's HTML `<model>` element, which shows the model in 3D
    /// in the page. Set it only where the page will be shown by a browser that supports it:
    /// Safari 27 (WebKit on iOS, iPadOS and macOS 27) and Safari on visionOS. Without it, a model
    /// is shown as its picture (the host's thumbnail), which opens the host's 3D viewer.
    UseAppleModelElement,
    /// Compile the note as a presentation, as if its front matter set `presentationMode: true`.
    /// Set it for `.cdrmx` files, which are always presentations. A note without a
    /// `<CDRMXPresentation>` becomes one, split into slides at lines that are exactly `---`.
    PresentationMode,
}

#[typeshare]
#[derive(
    Serialize,
    Deserialize,
    Debug,
    Default,
    Clone,
    Eq,
    PartialEq,
    strum_macros::Display,
    specta::Type,
    Dummy,
    JsonSchema,
)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum ConundrumCompileTarget {
    #[serde(rename = "jsx")]
    #[strum(to_string = "jsx", serialize = "react", serialize = "Jsx")]
    Jsx,
    #[default]
    #[serde(rename = "html")]
    #[strum(to_string = "html", serialize = "Html", serialize = "HTML")]
    Html,
    #[strum(to_string = "markdown", serialize = "md", serialize = "Markdown")]
    #[serde(rename = "markdown")]
    Markdown,
    #[strum(
        to_string = "text",
        serialize = "plaintext",
        serialize = "txt",
        serialize = "plain",
        serialize = "text"
    )]
    #[serde(rename = "text")]
    PlainText,
    #[strum(to_string = "mdx", serialize = "mdx", serialize = "Mdx")]
    #[serde(rename = "mdx")]
    Mdx,
    #[strum(to_string = "math_svg", serialize = "math-svg", serialize = "math")]
    #[serde(rename = "math_svg")]
    MathModeSvg,
    /// Text styled with ANSI escape codes, for printing in a terminal. Math stays as LaTeX, and
    /// plots and diagrams are drawn with text.
    #[strum(
        to_string = "terminal",
        serialize = "term",
        serialize = "ansi",
        serialize = "cli"
    )]
    #[serde(rename = "terminal")]
    Terminal,
    /// [Typst](https://typst.app) source, for making a PDF (`output::typst`).
    #[strum(to_string = "typst", serialize = "typ", serialize = "pdf")]
    #[serde(rename = "typst")]
    Typst,
    /// LaTeX with a few parts left for `output::latex::export` to fill in, such as its pictures.
    #[strum(to_string = "latex", serialize = "tex")]
    #[serde(rename = "latex")]
    Latex,
}

impl ConundrumCompileTarget {
    /// Returns the part _after_ the period, not including the period.
    pub fn to_file_ext(&self) -> String {
        match self {
            Self::Jsx => "jsx".to_string(),
            Self::Html => "html".to_string(),
            Self::Markdown => "md".to_string(),
            Self::PlainText => "txt".to_string(),
            Self::Mdx => "mdx".to_string(),
            Self::MathModeSvg => "svg".to_string(),
            Self::Terminal => "txt".to_string(),
            Self::Typst => "typ".to_string(),
            Self::Latex => "tex".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ParseState {
    /// The host's own id for the note being compiled (`ParseConundrumOptions::note_id`).
    pub note_id: Option<String>,
    pub data: MdxParsingResult,
    pub bib: CitationList,
    // TODO: Convert this to a map. Allow users to pass things in as a list of enums, but it
    // should be converted to a map in the `run_conundrum` function before everything else
    // executes for quick lookup, since there is a **lot** of lookup in this list.
    pub modifiers: Vec<ConundrumModifier>,
    /// The equation count, for those sweet numbered equations..
    pub eq_count: u32,
    #[serde(skip)]
    pub slugger: Slugger,
    pub last_heading_depth: u16,
    pub last_heading_tab_depth: u16,
    /// A list of footnote indices that is appended to during parsing, and then
    /// validated against during compilation.
    pub valid_footnote_indices: Vec<u32>,
    pub ui_params: UIParams,
    pub dom: DomData,
    pub compile_target: ConundrumCompileTarget,
    pub trusted: bool,
    /// A map of type `Map<The anchor index of the footnote, FootnoteResult>`.
    pub footnotes: FootnoteManager,
    #[serde(skip)]
    pub highlight_assets: Arc<Mutex<HighlightingAssets>>,
    pub uncompiled_dictionary_entries: Vec<DictionaryEntryResultUnCompiled>,
    /// The Rhai runtime shared by the document's `<Logic>` blocks and plots.
    #[serde(skip)]
    pub logic: LogicRuntime,
    /// Set for the terminal target when the terminal can show images: math is drawn as images.
    #[serde(skip)]
    pub terminal_graphics: Option<crate::output::text::terminal_graphics::TerminalGraphics>,
    /// The terminal's width in columns, for the terminal target. Tables wrap their cells to fit;
    /// without it they're as wide as their content.
    #[serde(skip)]
    pub terminal_width: Option<usize>,
    /// How many levels deep the terminal target is reading Markdown output again as Conundrum
    /// (`output::text::terminal::markdown_for_terminal`), so Markdown that contains the component
    /// that wrote it can't recurse forever.
    #[serde(skip)]
    pub terminal_markdown_depth: u8,
    /// The highest heading level among the note's sections, for the Typst and LaTeX targets, which
    /// print it as the first level.
    #[serde(skip)]
    pub paper_top_heading: u16,
    pub cdrmx: Option<CDRMXParseState>,
    /// The templates being read, outermost first, so one that shows itself doesn't go on forever.
    #[serde(skip)]
    pub template_stack: Vec<String>,
}

impl Default for ParseState {
    fn default() -> Self {
        Self {
            note_id: None,
            data: Default::default(),
            bib: Default::default(),
            modifiers: Default::default(),
            eq_count: Default::default(),
            slugger: Default::default(),
            last_heading_depth: Default::default(),
            last_heading_tab_depth: Default::default(),
            valid_footnote_indices: Default::default(),
            ui_params: Default::default(),
            dom: Default::default(),
            footnotes: FootnoteManager::new(HashMap::new()),
            uncompiled_dictionary_entries: Vec::new(),
            compile_target: Default::default(),
            trusted: Default::default(),
            logic: LogicRuntime::default(),
            terminal_graphics: None,
            terminal_width: None,
            terminal_markdown_depth: 0,
            paper_top_heading: 1,
            highlight_assets: Arc::new(Mutex::new(HighlightingAssets::from_binary())),
            cdrmx: None,
            template_stack: Vec::new(),
        }
    }
}

impl ParseState {
    /// Records a problem that didn't stop the note from rendering, for the app's error list
    /// (`MdxParsingResult::warnings`). A problem reported again (a block rendered for more than
    /// one output) is kept once.
    pub fn push_warning(
        &mut self,
        warning: crate::lang::runtime::state::conundrum_error::ConundrumError,
    ) {
        let seen = self
            .data
            .warnings
            .iter()
            .any(|w| w.msg == warning.msg && w.details == warning.details);
        if !seen {
            self.data.warnings.push(warning);
        }
    }

    /// [`ParseState::push_warning`] from code that only has the shared state, without ever waiting
    /// forever: if the state stays locked (something up the call stack holding it while this
    /// renders), the warning is logged and dropped instead of hanging the render.
    pub fn report_warning(
        res: &crate::lang::runtime::traits::conundrum_input::ArcState,
        warning: crate::lang::runtime::state::conundrum_error::ConundrumError,
    ) {
        match res.try_write_arc_for(std::time::Duration::from_millis(500)) {
            Some(mut state) => state.push_warning(warning),
            None => eprintln!(
                "Conundrum: couldn't record a warning, the parse state stayed locked: {}",
                warning.msg
            ),
        }
    }

    /// Applies the nested state found within a child element to the parent
    /// state.
    pub fn apply_nested_state(&mut self, s: Self) {
        s.data
            .tags
            .iter()
            .for_each(|tag| self.data.tags.push(tag.clone()));

        s.data
            .outgoing_links
            .iter()
            .for_each(|ol| self.data.outgoing_links.push(ol.clone()));

        s.data
            .assets
            .iter()
            .for_each(|a| self.data.add_asset(a.asset_type, &a.id));

        if s.data.ignore_all_parsers {
            self.data.ignore_all_parsers = true;
        }

        s.data.ai_secondary_parse_requests.iter().for_each(|pr| {
            self.data.ai_secondary_parse_requests.push(pr.clone());
        });

        s.data.dictionary_entries.iter().for_each(|dict| {
            self.data.dictionary_entries.push(dict.clone());
        });

        self.logic.absorb(&s.logic);
    }

    pub fn contains_one_of_modifiers(&self, modifiers: Vec<ConundrumModifier>) -> bool {
        for modifier in modifiers {
            if self.contains_modifier(&modifier) {
                return true;
            }
        }
        false
    }

    pub fn targets_one_of(&self, targets: Vec<ConundrumCompileTarget>) -> bool {
        for t in targets {
            if self.compile_target == t {
                return true;
            }
        }
        false
    }

    /// A simple utility wrapper around the `TargetXYZ` flags.
    pub fn targets_jsx(&self) -> bool {
        self.compile_target == ConundrumCompileTarget::Jsx
    }

    /// A simple utility wrapper around the `TargetXYZ` flags.
    /// True for the targets that produce text rather than a page: Markdown, plain text, the
    /// terminal, and MDX/JSX. These skip the HTML document template.
    pub fn targets_text(&self) -> bool {
        matches!(
            self.compile_target,
            ConundrumCompileTarget::Markdown
                | ConundrumCompileTarget::PlainText
                | ConundrumCompileTarget::Terminal
                | ConundrumCompileTarget::Typst
                | ConundrumCompileTarget::Latex
                | ConundrumCompileTarget::Mdx
                | ConundrumCompileTarget::Jsx
        )
    }

    pub fn targets_html_js(&self) -> bool {
        self.compile_target == ConundrumCompileTarget::Html
    }

    /// A simple utility wrapper around the `TargetXYZ` flags.
    pub fn targets_mdx(&self) -> bool {
        self.compile_target == ConundrumCompileTarget::Mdx
    }

    /// Will be `true` for either inline or normal markdown.
    pub fn targets_markdown(&self) -> bool {
        self.compile_target == ConundrumCompileTarget::Markdown
    }

    /// Will be `true` when the flags indicate that the output is either for
    /// markdown, for search input, or to be consumed by AI.
    pub fn is_markdown_or_search_or_ai(&self) -> bool {
        if self.targets_markdown() {
            true
        } else {
            self.contains_one_of_modifiers(vec![
                ConundrumModifier::PreferInlineMarkdownSyntax,
                ConundrumModifier::ForAIInput,
                ConundrumModifier::ForSearchInput,
            ])
        }
    }

    /// Will be `true` when the flags indicate that the output is either for
    /// markdown or for plain text.
    pub fn is_markdown_or_plain_text(&self) -> bool {
        if self.targets_markdown() {
            true
        } else {
            self.targets_one_of(vec![
                ConundrumCompileTarget::Markdown,
                ConundrumCompileTarget::PlainText,
            ])
        }
    }

    /// A lazy utility to check if the modifiers list indicates that the output
    /// is targeting a plain text environment.
    pub fn is_plain_text(&self) -> bool {
        self.compile_target == ConundrumCompileTarget::PlainText
    }

    pub fn is_standalone(&self) -> bool {
        self.contains_modifier(&ConundrumModifier::Standalone)
    }

    pub fn contains_modifier(&self, modifier: &ConundrumModifier) -> bool {
        self.modifiers.iter().any(|x| x == modifier)
    }

    pub fn contains_modifier_or_matches_target(
        &self,
        modifiers: Vec<ConundrumModifier>,
        targets: Vec<ConundrumCompileTarget>,
    ) -> bool {
        if self.contains_one_of_modifiers(modifiers) {
            return true;
        } else {
            for t in targets {
                if t == self.compile_target {
                    return true;
                }
            }
        }
        false
    }

    pub fn append_uncompiled_dictionary_entry(&mut self, entry: DictionaryEntryResultUnCompiled) {
        let can_append = !self
            .uncompiled_dictionary_entries
            .iter()
            .any(|x| x.label_string == entry.label_string);
        if can_append {
            self.uncompiled_dictionary_entries.push(entry);
        }
    }

    pub fn should_ignore_parser(&self, id: &ParserId) -> bool {
        self.data
            .front_matter
            .as_ref()
            .is_some_and(|fm| fm.ignored_parsers.iter().any(|x| x == &id.to_string()))
    }

    pub fn log_state(&self) {
        let json_state = serde_json::to_string_pretty(&self);
        println!(
            "State: {}",
            json_state.expect("Compiles to json successfully.")
        );
    }

    /// True when the note is a presentation: a `.cdrmx` file (`ConundrumModifier::PresentationMode`)
    /// or a note whose front matter sets `presentationMode: true`.
    pub fn is_presentation_mode(&self) -> bool {
        self.contains_modifier(&ConundrumModifier::PresentationMode)
        || self.data.front_matter.as_ref().is_some_and(|f| f.presentation_mode == Some(true))
    }

    pub fn cdrmx_get_state(&self) -> CDRMXParseState {
        if let Some(cdrmx) = &self.cdrmx {
            cdrmx.clone()
        } else {
            CDRMXParseState {
                presentation_id: self.dom.clone().new_id(),
                presentation_mode: self.is_presentation_mode(),
                ordered_slide_ids: Vec::new(),
            }
        }
    }

    pub fn cdrmx_append_slide_id(&mut self, id: DOMId) {
        let mut cdrmx = self.cdrmx_get_state();
        cdrmx.ordered_slide_ids.push(id);
        self.cdrmx = Some(cdrmx);
    }

    pub fn cdrmx_set_container_id(&mut self, id: DOMId) {
        let mut cdrmx = self.cdrmx_get_state();
        cdrmx.presentation_id = id;
        self.cdrmx = Some(cdrmx);
    }
}
