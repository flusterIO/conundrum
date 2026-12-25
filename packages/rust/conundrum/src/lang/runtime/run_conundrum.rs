use fake::Dummy;
use parking_lot::RwLock;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use typeshare::typeshare;

#[cfg(feature = "db")]
use crate::lifted_models::primitives::db_id::DatabaseId;
use crate::{
    cdrmx::{presentation_result::CDRMXPresentationResult, presentation_source::slide_start_lines},
    lang::constants::file_types::ParsableFileType,
    lang::runtime::apply_parsed_conundrum_result::apply_parsed_conundrum_input_state,
    lang::runtime::state::{
        citation_list::CitationList,
        conundrum_error_variant::{ConundrumErrorVariant, ConundrumResult},
        dom_data::DomData,
        parse_state::{ConundrumCompileTarget, ConundrumModifier, ParseState},
        ui_params::UIParams,
    },
    output::{
        general::component_constants::component_names::EmbeddableComponentName,
        parsing_result::{dictionary_result::DictionaryEntryResult, mdx_parsing_result::MdxParsingResult},
    },
    parsers::{document::ConundrumDocument, markdown::heading_sluggger::Slugger},
};
use winnow::Stateful;

/// This is the core 'input' for Conundrum.
#[typeshare]
#[derive(Serialize, Deserialize, Debug, Clone, JsonSchema, specta::Type, Dummy)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct ParseConundrumOptions {
    /// The id of your note. This can be generic, unique to each application,
    /// but so-long as the note has the **concept** of an id the id can be
    /// inserted into certain components to make it easier for the front-end
    /// to collect data without the need for complicated outside state.
    pub note_id: Option<String>,
    /// Your conundrum content, obviously.
    pub content: String,
    /// Kind of the core piece of Conundrum, the ability to write in a superset
    /// of Markdown and to compile to a variety of targets, including just
    /// regular, traditional markdown (the goal is to comply with the Commonmark
    /// spec eventually, we're still missing some things that are being cleaned
    /// up by the runtime environment).
    pub modifiers: Vec<ConundrumModifier>,
    /// Hide specific components that are incompatable with the target output
    /// environment. This is done automatically with the `.ForAiInput` flag
    /// for all AI input components so not to confuse the AI, but there
    /// maybe other use cases as well. Any component added here will render
    /// _nothing_, but it's state will still be applied to the result.
    pub hide_components: Vec<EmbeddableComponentName>,
    pub ui_params: UIParams,
    pub target: ConundrumCompileTarget,
    pub trusted: bool,
}

#[allow(clippy::derivable_impls)]
impl Default for ParseConundrumOptions {
    fn default() -> Self {
        Self { note_id: None,
               content: String::from(""),
               modifiers: vec![],
               hide_components: vec![],
               ui_params: UIParams::default(),
               target: ConundrumCompileTarget::Html,
               trusted: false }
    }
}

impl ParseConundrumOptions {
    pub fn new(note_id: Option<String>,
               content: String,
               modifiers: Vec<ConundrumModifier>,
               hide_components: Vec<EmbeddableComponentName>,
               ui_params: UIParams,
               target: ConundrumCompileTarget,
               trusted: bool)
               -> Self {
        ParseConundrumOptions { note_id,
                                content,
                                modifiers,
                                hide_components,
                                ui_params,
                                target,
                                trusted }
    }

    pub fn for_chunking() -> Self {
        ParseConundrumOptions::default()
    }

    #[cfg(feature = "db")]
    pub fn for_syncing_ecosystem_database(content: &str, note_id: Option<DatabaseId>) -> Self {
        ParseConundrumOptions { note_id: note_id.map(|x| x.to_string()),
                                content: content.to_string(),
                                modifiers: vec![],
                                trusted: true,
                                hide_components: vec![],
                                ui_params: UIParams::default(),
                                target: ConundrumCompileTarget::Html }
    }

    /// These options for the file at `path`: a `.cdrmx` file is compiled as a presentation
    /// ([`ConundrumModifier::PresentationMode`]).
    pub fn for_path(mut self, path: &std::path::Path) -> Self {
        if ParsableFileType::is_presentation_path(path) && !self.modifiers.contains(&ConundrumModifier::PresentationMode) {
            self.modifiers.push(ConundrumModifier::PresentationMode);
        }
        self
    }

    pub fn duplicate_with_new_content(&self, content: String) -> ParseConundrumOptions {
        ParseConundrumOptions { note_id: self.note_id.clone(),
                                content,
                                modifiers: self.modifiers.clone(),
                                hide_components: self.hide_components.clone(),
                                ui_params: self.ui_params.clone(),
                                target: self.target.clone(),
                                trusted: self.trusted }
    }
}

pub fn run_conundrum(opts: ParseConundrumOptions) -> ConundrumResult<MdxParsingResult> {
    run_conundrum_with(opts, |_| {})
}

/// [`run_conundrum`], with a chance to adjust the parse state first, for settings that aren't
/// part of [`ParseConundrumOptions`] (e.g. terminal graphics).
pub fn run_conundrum_with(opts: ParseConundrumOptions,
                          configure: impl FnOnce(&mut ParseState))
                          -> ConundrumResult<MdxParsingResult> {
    let response_data = MdxParsingResult::from_note(&opts.content)?;
    let state = Arc::new(RwLock::new(ParseState { note_id: opts.note_id.clone(),
                                                  data: response_data.clone(),
                                                  bib: CitationList::default(),
                                                  modifiers: opts.modifiers.clone(),
                                                  eq_count: 0,
                                                  last_heading_depth: 0,
                                                  last_heading_tab_depth: 0,
                                                  valid_footnote_indices: Vec::new(),
                                                  ui_params: opts.ui_params.clone(),
                                                  dom: DomData { id_count: 0 },
                                                  compile_target: opts.target.clone(),
                                                  slugger: Slugger::default(),
                                                  trusted: opts.trusted,
                                                  ..Default::default() }));
    configure(&mut *state.write());
    {
        let state = state.read();
        state.logic.use_library(&state.ui_params);
    }
    let content = &response_data.content.clone();
    let b = content.as_str();

    let mut stateful_input = Stateful { input: b,
                                        state };

    let is_standalone = opts.modifiers.contains(&ConundrumModifier::Standalone);
    let doc = ConundrumDocument::parse_input(&mut stateful_input).map_err(ConundrumErrorVariant::from)?;

    let rendered_string = match is_standalone {
        true => doc.render_standalone(Arc::clone(&stateful_input.state))?,
        false => doc.render_app_embedded(Arc::clone(&stateful_input.state))?,
    };

    {
        let mut compiled_entries: Vec<DictionaryEntryResult> = Vec::new();

        let read_state = stateful_input.state.read_arc();
        for entry in &read_state.uncompiled_dictionary_entries {
            if let Ok(label_res) = entry.label.render(Arc::clone(&stateful_input.state)) {
                if let Ok(body_res) = entry.body.render(Arc::clone(&stateful_input.state)) {
                    compiled_entries.push(DictionaryEntryResult { label: label_res,
                                                                  body: body_res });
                }
            }
        }
        drop(read_state);
        let mut state = stateful_input.state.write_arc();
        state.data.dictionary_entries = compiled_entries;

        state.data.content = rendered_string;

        let presentation_mode = state.is_presentation_mode();
        let slide_lines = slide_start_lines(&opts.content, presentation_mode);
        state.data.presentation =
            (presentation_mode || !slide_lines.is_empty()).then_some(CDRMXPresentationResult { presentation_mode,
                                                                                               slide_lines });
    }
    // After rendering: templates are only read then, and can cite sources too.
    apply_parsed_conundrum_input_state(&mut stateful_input);

    let x = stateful_input.state.read_arc();
    Ok(x.data.clone())
}

/// Rendering through the whole pipeline (the component tests call components directly, which
/// skipped `ConundrumDocument::render_app_embedded`, where the hang was). Each render runs on its
/// own thread with a time limit, so a hang fails the test instead of freezing it.
#[cfg(test)]
mod pipeline_warning_tests {
    use std::{sync::mpsc, thread, time::Duration};

    use super::*;

    fn render_with(content: &str, modifiers: Vec<ConundrumModifier>) -> MdxParsingResult {
        let content = content.to_string();
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let options = ParseConundrumOptions { content,
                                                  modifiers,
                                                  trusted: true,
                                                  ..Default::default() };
            let _ = sender.send(run_conundrum(options));
        });
        receiver.recv_timeout(Duration::from_secs(20))
                .expect("The render hung: something wrote to the parse state while it was locked")
                .expect("Renders")
    }

    fn render(content: &str) -> MdxParsingResult {
        render_with(content, vec![])
    }

    fn warning_messages(result: &MdxParsingResult) -> Vec<String> {
        result.warnings.iter().map(|w| w.msg.clone()).collect()
    }

    const GOOD: &str = "<Logic>\nfn sq(x) { x * x }\nsq(3)\n</Logic>\n\n<LinePlot y={(x) => sq(x)} />\n";

    #[test]
    fn logic_syntax_errors_are_warnings() {
        let result = render("<Logic>\nfn sq(x) { x * x \nsq(3)\n</Logic>\n");
        assert!(warning_messages(&result).iter().any(|m| m.starts_with("Logic block")), "{:?}", result.warnings);
    }

    #[test]
    fn logic_runtime_errors_are_warnings() {
        let result = render("<Logic>\nundefined_fn(3)\n</Logic>\n");
        assert!(warning_messages(&result).iter().any(|m| m.starts_with("Logic block")), "{:?}", result.warnings);
    }

    #[test]
    fn plot_errors_are_warnings() {
        let result = render("<LinePlot y={(x) => nope(x)} />\n");
        assert!(warning_messages(&result).contains(&"LinePlot".to_string()), "{:?}", result.warnings);
    }

    #[test]
    fn rhai_syntax_errors_in_plot_functions_are_warnings() {
        let result = render("<LinePlot y={(x) => x +* 2} />\n");
        assert!(warning_messages(&result).contains(&"LinePlot".to_string()), "{:?}", result.warnings);
    }

    #[test]
    fn unreadable_component_properties_are_warnings() {
        for note in ["<LinePlot y={(x) => sq(x} />\n", "<LinePlot y={[1, 2, 3} />\n"] {
            let result = render(note);
            assert!(warning_messages(&result).contains(&"LinePlot".to_string()), "{note}: {:?}", result.warnings);
        }
    }

    #[test]
    fn embedded_javascript_rendering_reports_too() {
        let result = render_with("<Logic>\nundefined_fn(3)\n</Logic>\n", vec![ConundrumModifier::EmbedJavascript]);
        assert!(!result.warnings.is_empty());
    }

    #[test]
    fn a_fixed_note_renders_after_many_broken_ones() {
        // Each hung render used to keep a rayon thread for good; a few seconds of typing used them
        // all up, and then nothing rendered, not even the fixed note.
        for _ in 0..30 {
            render("<Logic>\nfn sq(x) { x * x \n</Logic>\n\n<LinePlot y={(x) => nope(x)} />\n");
        }
        let result = render(GOOD);
        assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    }
}

/// The assets a note uses, recorded while it's parsed, so a host can find (and later bundle) them.
#[cfg(test)]
mod asset_reference_tests {
    use super::*;
    use crate::output::parsing_result::asset_reference_result::{AssetReferenceResult, AssetType};

    fn assets(content: &str) -> Vec<AssetReferenceResult> {
        let options = ParseConundrumOptions { content: content.to_string(),
                                              trusted: true,
                                              ..Default::default() };
        run_conundrum(options).expect("Renders").assets
    }

    fn asset(asset_type: AssetType, id: &str) -> AssetReferenceResult {
        AssetReferenceResult { asset_type, id: id.to_string() }
    }

    #[test]
    fn records_the_assets_a_note_uses() {
        let found = assets(r#"<Audio id="lecture-4" />

See [the proof](audio:lecture-4@12:30).

<Video id="titration" />

- Watch [the clip](video:intro@1:05).

<Model id="lander" />

<Image src="free-body" />

<Image src="https://example.com/a.png" />

> <Audio id="inner" />
"#);
        assert_eq!(found,
                   vec![asset(AssetType::Audio, "lecture-4"),
                        asset(AssetType::Video, "titration"),
                        asset(AssetType::Video, "intro"),
                        asset(AssetType::Model, "lander"),
                        asset(AssetType::Image, "free-body"),
                        asset(AssetType::Audio, "inner"),]);
    }

    #[test]
    fn a_video_by_url_is_not_a_library_asset() {
        assert!(assets(r#"<Video src="https://example.com/a.mp4" />"#).is_empty());
    }
    #[test]
    fn records_datasets_tables_and_plots_use() {
        let found = assets("<Table data=\"run-4\" />\n\n<LinePlot data=\"trials\" x=\"t\" y=\"v\" />\n");
        assert!(found.contains(&asset(AssetType::Dataset, "run-4")), "{:?}", found);
        assert!(found.contains(&asset(AssetType::Dataset, "trials")), "{:?}", found);
    }
}

/// Notes that read the host's datasets through its provider, while compiling in parallel.
#[cfg(test)]
mod dataset_render_tests {
    use std::{
        sync::mpsc,
        thread,
        time::{Duration, Instant},
    };

    use super::*;
    use crate::ecosystem::datasets::dataset_registry::test_support::{FakeProvider, url, with_provider};

    fn library_options(content: &str) -> ParseConundrumOptions {
        let mut options = ParseConundrumOptions { content: content.to_string(),
                                                  trusted: true,
                                                  ..Default::default() };
        options.ui_params.asset_base_url = Some("fluster-asset://".to_string());
        options
    }

    fn render(content: &str) -> MdxParsingResult {
        let options = library_options(content);
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let _ = sender.send(run_conundrum(options));
        });
        receiver.recv_timeout(Duration::from_secs(20)).expect("The render hung").expect("Renders")
    }

    fn warnings(result: &MdxParsingResult) -> Vec<String> {
        result.warnings.iter().map(|w| format!("{} {}", w.msg, w.details.clone().unwrap_or_default())).collect()
    }

    #[test]
    fn plot_reads_dataset_from_provider() {
        let provider = FakeProvider::new(Duration::ZERO);
        provider.put("drt_run", "t,v\n0,1\n1,4\n2,9\n", "1");
        with_provider(provider.clone(), || {
            let result = render("<LinePlot data=\"drt_run\" x=\"t\" y=\"v\" />\n");
            assert!(result.warnings.is_empty(), "{:?}", warnings(&result));
            assert!(provider.calls() >= 1);
            assert!(provider.sources.lock().contains_key(&url("drt_run")));
        });
    }

    #[test]
    fn missing_library_dataset_warns() {
        let provider = FakeProvider::new(Duration::ZERO);
        with_provider(provider, || {
            let result = render("<LinePlot data=\"drt_missing\" x=\"t\" y=\"v\" />\n");
            assert!(warnings(&result).iter().any(|w| w.contains("Assets → Data")), "{:?}", warnings(&result));
        });
    }

    #[test]
    fn concurrent_note_renders_finish() {
        let provider = FakeProvider::new(Duration::from_millis(20));
        provider.put("drt_many", "t,v\n0,1\n1,2\n", "1");
        let note: String = (0..5).map(|i| format!("<LinePlot data=\"drt_many\" x=\"t\" y=\"v\" caption=\"{}\" />\n\n", i))
                                 .collect();
        with_provider(provider, || {
            let start = Instant::now();
            let (sender, receiver) = mpsc::channel();
            for _ in 0..32 {
                let sender = sender.clone();
                let options = library_options(&note);
                thread::spawn(move || {
                    let _ = sender.send(run_conundrum(options).map(|r| r.warnings.len()));
                });
            }
            for _ in 0..32 {
                let warnings = receiver.recv_timeout(Duration::from_secs(15))
                                       .expect("A render hung")
                                       .expect("Renders");
                assert_eq!(warnings, 0);
            }
            assert!(start.elapsed() < Duration::from_secs(15));
        });
    }
}
