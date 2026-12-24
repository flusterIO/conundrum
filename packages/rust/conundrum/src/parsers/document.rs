use crate::{
    lang::{
        elements::parsed_elements::ParsedElement,
        runtime::{
            parse_conundrum_string::parse_elements,
            queries::get_title::get_title_group,
            state::{
                conundrum_error::ConundrumError,
                conundrum_error_variant::{ConundrumErrorVariant, ConundrumModalResult},
                parse_state::{ConundrumCompileTarget, ConundrumModifier},
            },
            compile_conundrum::{compile_elements, compile_elements_multi_threaded},
            traits::conundrum_input::{ArcState, ConundrumInput},
        },
    },
    output::{latex::latex_target::compile_latex_document, text::markdown_format::tidy_document, typst::typst_target::compile_typst_document, html::{
        app_and_asset_embedded::app_and_asset_embedded_templ,
        glue::gather_glue_assets::{WebGlueAssetData, get_glue_asset_data},
        standalone::standalone_template::StandaloneTemplate,
    }},
    parsers::markdown::markdown_extensions::footnote::{
        footnote_footer_html_templ::FootnoteSectionTemplate, render_footnotes::render_footnotes,
    },
};
use crate::{
    cdrmx::presentation_source::{has_explicit_presentation, split_implicit_slides},
    lang::lib::ui::components::cdrmx::cdrmx_presentation_component::{CDRMXPresentationComponent, lift_from_paragraphs},
    parsers::react::{
        conundrum_component::ConundrumComponentType, react_component_with_children::ReactComponentWithChildrenResult,
    },
};
use askama::Template;
use std::sync::Arc;
use winnow::{Parser, error::ErrMode, stream::Stream};

#[derive(Debug)]
pub struct ConundrumDocument(Vec<ParsedElement>);

impl ConundrumDocument {
    pub fn parse_input(input: &mut ConundrumInput) -> ConundrumModalResult<Self> {
        let presentation_mode = input.state.read_arc().is_presentation_mode();
        if presentation_mode && !has_explicit_presentation(input.input) {
            return Self::parse_implicit_presentation(input);
        }
        let res = parse_elements.parse_next(input)?;
        // Before anything is dropped: slides can use variables from blocks outside them.
        Self::seal_logic(&input.state);
        // Only the page shows the presentation alone; text output (search, AI, Markdown) keeps the
        // whole note.
        if presentation_mode && input.state.read_arc().targets_html_js() {
            return Ok(Self(Self::presentation_only(res, &input.state)));
        }
        Ok(Self(res))
    }

    /// Fixes the order of the note's `Logic` blocks and runs them, before rendering starts on many
    /// threads at once.
    fn seal_logic(state: &ArcState) {
        // Clone the runtime, so the state isn't locked while the blocks run.
        let runtime = state.read_arc().logic.clone();
        runtime.seal();
        // What the note needs, for the app to load it and include it when the note is shared.
        let datasets = runtime.dataset_names();
        if !datasets.is_empty() {
            let mut state = state.write_arc();
            datasets.iter().for_each(|name| state.data.add_asset(crate::output::parsing_result::asset_reference_result::AssetType::Dataset, name));
        }
    }

    /// A presentation written without tags (a `.cdrmx` file, or a note with `presentationMode:
    /// true`): the whole note is one presentation, with a slide between each `---` line.
    fn parse_implicit_presentation(input: &mut ConundrumInput) -> ConundrumModalResult<Self> {
        let source: &str = input.input.finish();
        let state = Arc::clone(&input.state);
        let mut slides = Vec::new();
        for slide in split_implicit_slides(source) {
            let mut slide_input = ConundrumInput { input: slide.source,
                                                   state: Arc::clone(&state) };
            slides.push(parse_elements.parse_next(&mut slide_input)?);
        }
        Self::seal_logic(&state);
        let presentation = CDRMXPresentationComponent::implicit(slides, &state);
        Ok(Self(vec![ParsedElement::ReactComponentWithChildren(ReactComponentWithChildrenResult {
            full_text: source.to_string(),
            component: ConundrumComponentType::CDRMXPresentation(presentation),
        })]))
    }

    /// In presentation mode, a note shows its first `<CDRMXPresentation>` and nothing else: the
    /// rest of the note, if it shows anything, gets a warning, as do other presentations.
    fn presentation_only(elements: Vec<ParsedElement>, state: &ArcState) -> Vec<ParsedElement> {
        let is_presentation = |e: &ParsedElement| {
            matches!(e, ParsedElement::ReactComponentWithChildren(c)
                     if matches!(c.component, ConundrumComponentType::CDRMXPresentation(_)))
        };
        let shows_something = |e: &ParsedElement| match e {
            ParsedElement::Text(s) | ParsedElement::EscapedStr(s) => !s.trim().is_empty(),
            ParsedElement::Comment(_) => false,
            ParsedElement::MarkdownParagraph(p) => p.children.0.iter().any(|c| match c {
                ParsedElement::Text(s) | ParsedElement::EscapedStr(s) => !s.trim().is_empty(),
                _ => true,
            }),
            _ => true,
        };
        let elements = lift_from_paragraphs(elements, is_presentation);
        let presentations = elements.iter().filter(|e| is_presentation(e)).count();
        let outside = elements.iter().any(|e| !is_presentation(e) && shows_something(e));
        if presentations > 1 || outside {
            state.write_arc().push_warning(ConundrumError::from_msg_and_details(
                "Presentation mode shows one presentation",
                "In presentation mode only the note's first `<CDRMXPresentation>` is shown. Move the rest of the note into its slides, or turn off `presentationMode` to show the presentation inside the note.",
            ));
        }
        elements.into_iter().filter(is_presentation).take(1).collect()
    }

    pub fn elements(&self) -> Vec<ParsedElement> {
        // let y: Vec<ParsedElement> = self.0.iter().map(|n|
        // n.children.0.clone()).flatten().collect(); y
        self.0.clone()
    }

    /// Compiles every element for the state's target, in parallel.
    pub fn compile_multithreaded(&self, state: ArcState) -> ConundrumModalResult<String> {
        compile_elements_multi_threaded(&self.0, &state)
    }

    /// The document as text (Markdown, plain text, terminal...): the compiled elements with
    /// blank lines tidied, and no page template. Footnotes stay where they're written.
    pub fn render_text(&self, params: ArcState) -> ConundrumModalResult<String> {
        if params.read_arc().compile_target == ConundrumCompileTarget::Typst {
            return compile_typst_document(&self.0, &params).map(|document| tidy_document(&document));
        }
        if params.read_arc().compile_target == ConundrumCompileTarget::Latex {
            return compile_latex_document(&self.0, &params).map(|document| tidy_document(&document));
        }
        let compiled = self.compile_multithreaded(params)?;
        Ok(tidy_document(&compiled))
    }

    pub fn compile_sync(&self, state: ArcState) -> ConundrumModalResult<String> {
        compile_elements(&self.0, &state)
    }

    pub fn get_glue(&self, state: ArcState) -> WebGlueAssetData {
        get_glue_asset_data(state)
    }

    /// ### Requirements for a completely standalone html file
    /// - [x] Renders math straight to html and MML.
    /// - [x] Gathers katex css
    /// - [x] Embeds katex fonts
    /// - [x] Embeds nerd fonts
    /// - [ ] Embeds component javascript conditionally
    ///   - [ ] Was working, then I broke it, now I'm slowy rebuilding it as I
    ///     need it for
    ///   development mostly. There's so little javascript that this will be
    /// straight forward to   get in order
    /// - [x] Embeds component css conditionally
    ///
    /// ## Requirements for app-embedded functionality
    /// - [x] Generate a standalone javascript file (handled by the internal_cli
    ///   crate)
    /// - [x] Generate a standalone css file (handled by the internal_cli crate)
    /// - [ ] Embed component level javascript when the `EmbedJs`
    ///   ConundrumModifier is applied
    ///
    /// ### If I'm lucky...
    /// - [x] Multi-threaded compilation
    ///   - [ ] This can be improved, like in this very function. Currently the
    ///     main parser requests a new thread at each child, but there are
    ///     portions of the runtime that are still single threaded that don't
    ///     need to be, like this function.
    ///   - [ ] Mutli-threaded parsing. I'm not sure if this is even doable, but
    ///
    /// I'm going to give it a shot...
    pub fn render_standalone(&self, params: ArcState) -> ConundrumModalResult<String> {
        if params.read_arc().targets_text() {
            return self.render_text(params);
        }
        let footnotes = render_footnotes(Arc::clone(&params))?;
        let glue = self.get_glue(Arc::clone(&params));
        let compiled = self.compile_multithreaded(Arc::clone(&params))?;
        let state = params.read_arc();
        let templ = StandaloneTemplate::new(get_title_group(state.data.content.clone(),
                                                            state.modifiers.clone(),
                                                            ConundrumCompileTarget::PlainText).map(|n| n.title)
                                                                                              .ok(),
                                            compiled,
                                            FootnoteSectionTemplate { footnotes },
                                            glue.js,
                                            glue.css,
                                            state.ui_params.clone());
        let rendered_standalone = templ.render().map_err(|_| {
            ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
        })?;
        Ok(rendered_standalone)
    }

    pub fn render_app_embedded(&self, params: ArcState) -> ConundrumModalResult<String> {
        if params.read_arc().targets_text() {
            return self.render_text(params);
        }
        let footnotes = render_footnotes(Arc::clone(&params))?;
        // Read what's needed and release the lock before compiling. Components write to the state
        // as they render (a Logic block's or plot's error goes to `warnings`, for one), and a read
        // lock held here made those writes wait forever: the render hung, and each hung render kept
        // a rayon thread, until no note could render at all.
        let embed_javascript = params.read_arc().contains_modifier(&ConundrumModifier::EmbedJavascript);

        if embed_javascript {
            let glue = self.get_glue(Arc::clone(&params));
            let content = self.compile_multithreaded(Arc::clone(&params))?;

            let templ = app_and_asset_embedded_templ::AppAndAssetEmbedded { content,
                                                                            js: Some(glue.js),
                                                                            footnotes: FootnoteSectionTemplate { footnotes },
                                                                            css: Some(glue.css) };
            templ.render().map_err(|e| {
                        eprintln!("Error: {:#?}", e);
                        ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
                    })
        } else {
            let content = self.compile_multithreaded(Arc::clone(&params))?;

            let templ = app_and_asset_embedded_templ::AppAndAssetEmbedded { content,
                                                                            js: None,
                                                                            footnotes: FootnoteSectionTemplate { footnotes },
                                                                            css: None };
            templ.render().map_err(|e| {
                        eprintln!("Error: {:#?}", e);
                        ErrMode::Cut(ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error()))
                    })
        }
    }
}
