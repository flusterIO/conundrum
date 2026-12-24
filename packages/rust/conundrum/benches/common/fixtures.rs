//! The notes the benchmarks compile.
//!
//! **These files must never change.** The saved results in `benchmark_data.csv` are only comparable
//! over time because every run compiled exactly the same text. To benchmark a new feature, add a new
//! file to `benches/fixtures` and to [`FIXTURES`]; leave the others alone. Each file's hash is
//! checked before a run, so an accidental edit stops the benchmark instead of skewing the data.

use conundrum_lang::{
    lang::{
        lib::ui::components::academic::plotting::plot_core::plot_cache::clear_plot_cache,
        runtime::{
            queries::get_title::{TitleGroup, get_title_group},
            run_conundrum::{ParseConundrumOptions, run_conundrum},
            state::parse_state::{ConundrumCompileTarget, ConundrumModifier},
        },
    },
    output::parsing_result::mdx_parsing_result::MdxParsingResult,
    parsers::conundrum::rhai::logic_state::clear_logic_cache,
};

pub struct Fixture {
    /// The name Criterion uses, on the command line and for its folder.
    pub id: &'static str,
    /// The `input_desc` column. Plots group by it, so don't rename it.
    pub label: &'static str,
    pub content: &'static str,
    /// FNV-1a of `content`.
    hash: u64,
}

/// From simplest to most complex.
pub const FIXTURES: [Fixture; 6] =
    [Fixture { id: "plain_prose",
               label: "Plain prose",
               content: include_str!("../fixtures/plain_prose.cdrm"),
               hash: 0xd45447baf84a4815 },
     Fixture { id: "rich_markdown",
               label: "Rich markdown",
               content: include_str!("../fixtures/rich_markdown.cdrm"),
               hash: 0x74afbcc328d9d58c },
     Fixture { id: "components",
               label: "Components",
               content: include_str!("../fixtures/components.cdrm"),
               hash: 0x54dc86cbd339c5e6 },
     Fixture { id: "logic_and_symbolic_math",
               label: "Logic and symbolic math",
               content: include_str!("../fixtures/logic_and_symbolic_math.cdrm"),
               hash: 0xd6d64cdc98ed1acb },
     Fixture { id: "plots",
               label: "Plots",
               content: include_str!("../fixtures/plots.cdrm"),
               hash: 0x030e4f8587b5800e },
     Fixture { id: "everything",
               label: "Everything (large note)",
               content: include_str!("../fixtures/everything.cdrm"),
               hash: 0xcb11fd812a3b792b }];

impl Fixture {
    /// Panics if the file was edited.
    pub fn assert_unchanged(&self) {
        let actual = fnv1a(self.content.as_bytes());
        assert!(actual == self.hash,
                "benches/fixtures/{}.cdrm has changed (its hash is now {actual:#x}). Saved results are only comparable \
                 while it stays the same: restore it with git, and add a new fixture instead.",
                self.id);
    }

    pub fn options(&self) -> ParseConundrumOptions {
        ParseConundrumOptions { content: self.content.to_string(),
                                trusted: true,
                                ..Default::default() }
    }

    /// Panics if the note doesn't compile, since the time to fail isn't worth recording.
    pub fn compile(&self) -> MdxParsingResult {
        run_conundrum(self.options()).unwrap_or_else(|e| panic!("{} doesn't compile: {e:?}", self.id))
    }

    /// Panics if the note's title isn't found.
    pub fn title(&self) -> TitleGroup {
        let (content, modifiers, target) = self.title_input();
        get_title_group(content, modifiers, target).unwrap_or_else(|e| panic!("{} has no title: {e:?}", self.id))
    }

    pub fn title_input(&self) -> (String, Vec<ConundrumModifier>, ConundrumCompileTarget) {
        (self.content.to_string(), vec![ConundrumModifier::PreferInlineMarkdownSyntax], ConundrumCompileTarget::Html)
    }
}

/// `Logic` results and plot data are kept for the life of the process. Without this, every
/// iteration after the first would only measure looking them up.
pub fn clear_caches() {
    clear_logic_cache();
    clear_plot_cache();
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3))
}
