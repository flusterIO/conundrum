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
    output::{text::markdown_format::tidy_document, html::{
        app_and_asset_embedded::app_and_asset_embedded_templ,
        glue::gather_glue_assets::{WebGlueAssetData, get_glue_asset_data},
        standalone::standalone_template::StandaloneTemplate,
    }},
    parsers::markdown::markdown_extensions::footnote::{
        footnote_footer_html_templ::FootnoteSectionTemplate, render_footnotes::render_footnotes,
    },
};
use askama::Template;
use std::sync::Arc;
use winnow::{Parser, error::ErrMode};

#[derive(Debug)]
pub struct ConundrumDocument(Vec<ParsedElement>);

impl ConundrumDocument {
    pub fn parse_input(input: &mut ConundrumInput) -> ConundrumModalResult<Self> {
        let res = parse_elements.parse_next(input)?;
        Ok(Self(res))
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
