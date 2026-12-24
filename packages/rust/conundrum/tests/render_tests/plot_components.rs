//! The plots with their own data (fields, volumes, distributions, carpets and polar plots), through
//! the whole pipeline. Their HTML is tested beside each component.

use conundrum_lang::lang::runtime::{
    run_conundrum::{ParseConundrumOptions, run_conundrum},
    state::parse_state::{ConundrumCompileTarget, ConundrumModifier},
};

fn compile(content: &str, target: ConundrumCompileTarget, modifiers: Vec<ConundrumModifier>) -> String {
    run_conundrum(ParseConundrumOptions { content: content.to_string(),
                                          target,
                                          modifiers,
                                          trusted: true,
                                          ..Default::default() }).expect("Compiles")
                                                                 .content
}

const PLOTS: [(&str, &str, &str); 6] =
    [("VectorFieldPlot", "u={(x, y, z) => -y} v={(x, y, z) => x} w={1} normalize", "Vector field"),
     ("QuiverPlot", "u={(x, y) => -y} v={(x, y) => x}", "Quiver plot"),
     ("VolumePlot", "value={(x, y, z) => x * y * z} samples={3}", "Volume plot"),
     ("DistributionPlot", "x={[1, 2, 2, 3]}", "Distribution plot"),
     ("CarpetContourPlot", "y={(a, b) => a + b} z={(a, b) => a * b}", "Contours over a curved grid"),
     ("PolarPlot", "r={(theta) => 1 + cos(theta)}", "Polar plot")];

#[test]
fn text_describes_the_plot() {
    for (name, props, description) in PLOTS {
        let note = format!("<{name} {props} caption=\"What it *shows*.\" />\n");
        for target in [ConundrumCompileTarget::Markdown, ConundrumCompileTarget::PlainText] {
            let text = compile(&note, target, vec![]);
            assert!(text.contains(description) && text.contains("What it"), "{name}: {text}");
            assert!(!text.contains("error"), "{name}: {text}");
        }
    }
}

#[test]
fn ai_models_get_sample_values() {
    for (name, props, _) in PLOTS {
        let text = compile(&format!("<{name} {props} />\n"), ConundrumCompileTarget::Markdown, vec![ConundrumModifier::ForAIInput]);
        let arrows = name == "VectorFieldPlot" || name == "QuiverPlot";
        assert!(text.contains(if arrows { "magnitude: " } else { "| --- |" }), "{name}: {text}");
    }
}

#[test]
fn plots_are_numbered_and_titled_on_the_page() {
    for (name, props, _) in PLOTS {
        let html = compile(&format!("<{name} id=\"one\" caption=\"Shown.\" title=\"Named\" hideButtons {props} />\n"),
                           ConundrumCompileTarget::Html,
                           vec![]);
        assert!(html.contains("cdrm-plot-canvas") && html.contains("Figure 1") && html.contains("Named"), "{name}: {html}");
        assert!(html.contains("&quot;hideButtons&quot;:true"), "{name}: {html}");
    }
}
