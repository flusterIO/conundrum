//! `<Logic>` blocks as the cells of a notebook, through the whole pipeline: whole notes in, HTML or
//! text out. The runtime's own rules are tested in `logic_runtime.rs`.

use std::{sync::mpsc, thread, time::Duration};

use conundrum_lang::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::{ConundrumCompileTarget, ConundrumModifier},
    },
    output::parsing_result::mdx_parsing_result::MdxParsingResult,
    parsers::conundrum::rhai::logic_state::clear_logic_cache,
};

/// Compiles on another thread, failing instead of hanging when the compile deadlocks.
fn compile(content: &str, target: ConundrumCompileTarget, modifiers: Vec<ConundrumModifier>) -> MdxParsingResult {
    let content = content.to_string();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let result = run_conundrum(ParseConundrumOptions { content,
                                                           target,
                                                           modifiers,
                                                           trusted: true,
                                                           ..Default::default() });
        let _ = sender.send(result.map_err(|e| format!("{:?}", e)));
    });
    receiver.recv_timeout(Duration::from_secs(20))
            .expect("The compile finished instead of deadlocking.")
            .expect("Compiles")
}

fn html(content: &str) -> String {
    compile(content, ConundrumCompileTarget::Html, vec![]).content
}

/// What each `<Logic>` block in the HTML shows, in order.
fn values(html: &str) -> Vec<String> {
    html.split("cdrm-logic-output-line\">")
        .flat_map(|part| part.split("cdrm-logic-inline font-mono\">"))
        .skip(1)
        .map(|part| part.split('<').next().unwrap_or("").to_string())
        .collect()
}

fn values_in(note: &str) -> Vec<String> {
    let html = html(note);
    values(&html)
}

#[test]
fn blocks_share_variables() {
    let note = "<Logic>\nlet a = 2;\n</Logic>\n\n<Logic>\na += 1;\na\n</Logic>\n\nInline: <Logic inline>a * 10</Logic>.\n\n<Logic>\na\n</Logic>\n";
    assert_eq!(values_in(note), ["3", "30", "3"]);
}

/// The parser tries some elements and gives up on them, parsing their content twice.
#[test]
fn a_block_inside_another_element_runs_once_and_in_order() {
    let block = "<Logic>\nx += 1;\nx\n</Logic>";
    let inline = "<Logic inline>x += 1; x</Logic>";
    let containers = [("card", format!("<Card title=\"T\">\n\n{block}\n\n</Card>")),
                      ("nested cards", format!("<Card title=\"T\">\n\n<Card title=\"U\">\n\n{block}\n\n</Card>\n\n</Card>")),
                      ("list", format!("- one {inline}\n- two")),
                      ("nested list", format!("- one\n    - two {inline}")),
                      ("numbered list", format!("1. one {inline}\n2. two")),
                      ("task list", format!("- [ ] one {inline}\n- [x] two")),
                      ("quote", format!("> quoted {inline}")),
                      ("table", format!("| a | b |\n| --- | --- |\n| 1 | {inline} |")),
                      ("bold", format!("Some **bold {inline}** text")),
                      ("italic", format!("Some *italic {inline}* text")),
                      ("bold and italic", format!("Some ***both {inline}*** text")),
                      ("struck", format!("Some ~~struck {inline}~~ text")),
                      ("unclosed bold", format!("Some **unclosed {inline} text")),
                      ("unclosed italic", format!("Some *unclosed {inline} text")),
                      ("dash that is no list", format!("-not a list {inline}")),
                      ("heading", format!("## Heading {inline}"))];
    let mut problems = Vec::new();
    for (name, container) in &containers {
        let note = format!("<Logic>\nlet x = 0;\n</Logic>\n\n{container}\n\n<Logic>\nx * 100\n</Logic>\n");
        let shown = values_in(&note);
        if shown.last().map(String::as_str) != Some("100") || !shown[..shown.len() - 1].iter().all(|v| v == "1") {
            problems.push(format!("{name}: {shown:?}"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn a_plot_uses_the_values_at_its_place() {
    let plot = "<LinePlot x={x} y={y} />";
    let note = format!("<Logic>\nlet x = [1.0, 2.0];\nlet y = [11.5, 12.5];\n</Logic>\n\n{plot}\n\n<Logic>\ny = [71.5, 72.5];\n</Logic>\n\n{plot}\n");
    let html = html(&note);
    let first = html.find("11.5").expect("The first plot has the first values");
    let second = html.find("71.5").expect("The second plot has the second values");
    assert!(first < second);
    assert_eq!(html.matches("data-cdrm-plot").count(), 2, "Both plots drew");
}

#[test]
fn slides_use_variables_from_outside_the_presentation() {
    let note = "---\npresentationMode: true\n---\n\n<Logic>\nlet x = 41;\n</Logic>\n\n<CDRMXPresentation>\n<CDRMXSlide>\n\n<Logic>\nx + 1\n</Logic>\n\n</CDRMXSlide>\n</CDRMXPresentation>\n";
    assert_eq!(values_in(note), ["42"]);
    let implicit = "---\npresentationMode: true\n---\n\n<Logic>\nlet x = 41;\n</Logic>\n\n---\n\n<Logic>\nx + 1\n</Logic>\n";
    assert_eq!(values_in(implicit), ["42"]);
}

#[test]
fn private_blocks_share_nothing() {
    let note = "<Logic>\nlet x = 1;\nfn f() { 1 }\n</Logic>\n\n<Logic private>\nlet x = 5;\nfn f() { 5 }\nx + f()\n</Logic>\n\n<Logic private inline>let x = 7; x</Logic>\n\n<Logic>\nx + f()\n</Logic>\n";
    assert_eq!(values_in(note), ["10", "7", "2"]);
    let html = html("<Logic>\nlet x = 1;\n</Logic>\n\n<Logic private>\nx\n</Logic>\n");
    assert!(html.contains("cdrm-logic-error"), "{html}");
    for mode in ["last", "all", "both"] {
        let note = format!("<Logic private render=\"{mode}\">\nlet x = 6;\nx * 7\n</Logic>\n");
        assert_eq!(values_in(&note), ["42"], "{mode}");
    }
}

#[test]
fn private_code_never_runs() {
    let note = "<Logic private render=\"code\">\nundefined_function()\n</Logic>\n";
    assert!(compile(note, ConundrumCompileTarget::Html, vec![]).warnings.is_empty());
    let ai = compile(note, ConundrumCompileTarget::Markdown, vec![ConundrumModifier::ForAIInput]);
    assert!(ai.warnings.is_empty() && ai.content.contains("undefined_function"), "{}", ai.content);
    assert!(!ai.content.contains("Error"), "{}", ai.content);
}

#[test]
fn code_blocks_pass_their_variables_on_and_report_nothing() {
    let note = "<Logic render=\"code\">\nlet x = 8;\nundefined_function();\n</Logic>\n\n<Logic>\nx\n</Logic>\n";
    let result = compile(note, ConundrumCompileTarget::Html, vec![]);
    assert_eq!(values(&result.content), ["8"]);
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
}

#[test]
fn every_broken_block_shows_its_own_error() {
    let note = "<Logic>\nlet = ;\n</Logic>\n\n<Logic>\nmissing_one\n</Logic>\n\n<Logic>\nmissing_two\n</Logic>\n";
    let result = compile(note, ConundrumCompileTarget::Html, vec![]);
    assert_eq!(result.content.matches("cdrm-logic-error").count(), 3, "{}", result.content);
    assert_eq!(result.warnings.len(), 3, "{:?}", result.warnings);
}

#[test]
fn math_values_go_into_an_equation() {
    let setup = "import \"linear_algebra\" as la;\nimport \"stats\" as stats;\n";
    for value in ["la::matrix([[1, 2], [3, 4]])",
                  "stats::normal(0, 2)",
                  "stats::student_t(4)",
                  "stats::chi_squared(3)",
                  "stats::f(2, 10)",
                  "stats::binomial(10, 0.5)",
                  "stats::poisson(4)",
                  "stats::linear_regression([1, 2, 3], [2, 4, 7])",
                  "expr(\"x^2 - 4\").solve(\"x\")",
                  "expr(\"x^2\").lambdify()",
                  "6.02e23"]
    {
        let html = html(&format!("<Logic>\n{setup}let m = {value};\ncdrm(`$$\n\\mathbf{{A}} = ${{m.latex()}}\n$$`)\n</Logic>\n"));
        assert!(html.contains("cdrm-logic-rendered") && html.contains("katex") && html.contains("mathbf"), "{value}: {html}");
        assert!(!html.contains("cdrm-logic-error") && !html.contains("katex-error"), "{value}: {html}");
    }
}

#[test]
fn physics_works_across_a_note() {
    let note = "<Logic>\nimport \"classical_physics\" as physics;\nimport \"relativistic_physics\" as rel;\nlet v = sym(\"v\");\n</Logic>\n\n\
                <Logic>\nphysics::kinetic_energy(1, 3)\n</Logic>\n\n\
                <Logic>\ncdrm(`$$ \\gamma = ${rel::lorentz_factor(v).latex()} $$`)\n</Logic>\n\n\
                <LinePlot y={(t) => physics::projectile_position(20, PI() / 4, t).y} xMin={0} xMax={2.9} />\n";
    let html = html(note);
    assert_eq!(values_in(note)[0], "4.5");
    assert!(html.contains("cdrm-logic-rendered") && html.contains("katex"), "{html}");
    assert!(!html.contains("cdrm-logic-error") && !html.contains("cdrm-plot-error"), "{html}");

    let error = compile("<Logic>\nimport \"relativistic_physics\" as rel;\nrel::lorentz_factor(4e8)\n</Logic>\n", ConundrumCompileTarget::Html, vec![]);
    assert!(error.content.contains("`speed` must be slower than light"), "{}", error.content);
}

#[test]
fn a_long_error_scrolls_in_its_own_box() {
    let html = html("<Logic>\nimport \"a_very_long_module_name_that_does_not_exist\" as m;\n</Logic>\n");
    let error = html.split("<div class=\"cdrm-logic-error").nth(1).expect("shows an error");
    let classes = error.split('"').next().unwrap_or_default();
    assert!(classes.contains("overflow-x-auto"), "{html}");
}

#[test]
fn documentation_in_a_note_leaves_its_variables_alone() {
    let note = "<Logic>\nlet x = 1;\n</Logic>\n\nLogic??\n\n<Logic>\nx\n</Logic>\n";
    assert_eq!(values_in(note).last().map(String::as_str), Some("1"));
}

#[test]
fn a_block_made_while_rendering_reads_the_final_variables() {
    let note = "<Logic>\nlet x = 1;\ncdrm(\"Made: <Logic inline>x += 1; x<\" + \"/Logic>\")\n</Logic>\n\n<Logic>\nx = 5;\nx\n</Logic>\n";
    let shown = values_in(note);
    assert_eq!(shown, ["6", "5"]);
}

#[test]
fn every_output_format_agrees() {
    let note = "<Logic>\nlet total = 1200;\n</Logic>\n\n<Logic>\ntotal += 34;\ntotal\n</Logic>\n";
    for target in [ConundrumCompileTarget::Html,
                   ConundrumCompileTarget::Markdown,
                   ConundrumCompileTarget::PlainText,
                   ConundrumCompileTarget::Terminal]
    {
        let content = compile(note, target.clone(), vec![]).content;
        assert!(content.contains("1234"), "{target:?}: {content}");
    }
}

/// Compiling a note as it's edited must give what compiling it from nothing gives.
#[test]
fn editing_a_note_matches_compiling_it_fresh() {
    let blocks = |a: &str, f: &str, end: &str| {
        format!("# Note\n\n<Logic>\nlet a = {a};\nlet list = [1, 2].map(|v| v * a);\n</Logic>\n\n- item <Logic inline>a += 1; a</Logic>\n\n<LinePlot x={{list}} y={{list}} />\n\n<Logic>\nfn f(v) {{ {f} }}\nf(a)\n</Logic>\n\n<Logic>\n{end}\n</Logic>\n")
    };
    let edits = [blocks("1", "v", "a"),
                 blocks("1", "v", "a +"),
                 blocks("1", "v", "a + 1"),
                 blocks("1", "v * 2", "a + 1"),
                 blocks("1", "v *", "a + 1"),
                 blocks("1", "v * 3", "a + 1"),
                 blocks("12", "v * 3", "a + 1"),
                 blocks("", "v * 3", "a + 1"),
                 blocks("5", "v * 3", "f(f(a))"),
                 blocks("5", "v * 3", "import \"x\" as x;"),
                 blocks("5", "v * 3", "loop {}"),
                 blocks("1", "v", "a")];
    let edited: Vec<String> = edits.iter().map(|note| html(note)).collect();
    for (note, edited) in edits.iter().zip(edited) {
        clear_logic_cache();
        assert_eq!(edited, html(note), "{note}");
    }
}

#[test]
fn many_notes_at_once_finish() {
    let notes: Vec<_> = (0..32).map(|n| {
                                   thread::spawn(move || {
                                       let mut note = format!("<Logic>\nlet x = {n};\nlet xs = linspace(0.0, 1.0, 20);\n</Logic>\n\n");
                                       for _ in 0..10 {
                                           note += "<Logic>\nx += 1;\nx\n</Logic>\n\n<LinePlot x={xs} y={(t) => t * 2.0} />\n\n";
                                       }
                                       (n, values_in(&note))
                                   })
                               })
                               .collect();
    for note in notes {
        let (n, shown) = note.join().expect("Compiles");
        let expected: Vec<String> = (1..=10).map(|i| (n + i).to_string()).collect();
        assert_eq!(shown, expected);
    }
}

#[test]
fn generated_code_is_shown_as_a_code_block() {
    let note = "<Logic>\nexpr(\"exp(x)\").to_numpy_fn(\"g\")\n</Logic>\n";
    let shown = html(note);
    assert!(shown.contains("cdrm-logic-code") && shown.contains("numpy"), "{shown}");
    assert!(!shown.contains("cdrm-logic-output-line"), "{shown}");

    let markdown = compile(note, ConundrumCompileTarget::Markdown, vec![]).content;
    assert!(markdown.contains("```python\nimport numpy\n\n\ndef g(x):\n    return numpy.exp(x)\n```"), "{markdown}");

    let text = compile(note, ConundrumCompileTarget::PlainText, vec![]).content;
    assert!(text.contains("def g(x):") && !text.contains("```"), "{text}");

    let rust = compile("<Logic>\nexpr(\"x^2\").to_rust_fn(\"g\")\n</Logic>\n", ConundrumCompileTarget::Markdown, vec![]).content;
    assert!(rust.contains("```rust\n") && rust.contains("pub fn g(x: f64)"), "{rust}");
}

#[test]
fn generated_code_works_inline_and_in_text() {
    let shown = html("The slope is <Logic inline>expr(\"sin(x)\").to_numpy()</Logic>.\n");
    assert!(shown.contains("<code class=\"cdrm-logic-inline-code\">numpy.sin(x)</code>"), "{shown}");
    let text = compile("<Logic>\ncdrm(`In Python: ${expr(\"sin(x)\").to_python()}`)\n</Logic>\n", ConundrumCompileTarget::Markdown, vec![]).content;
    assert!(text.contains("In Python: math.sin(x)"), "{text}");
}

#[test]
fn fractions_are_shown_as_fractions() {
    let markdown = compile("<Logic>\nrational(1, 3) + rational(1, 6)\n</Logic>\n", ConundrumCompileTarget::Markdown, vec![]).content;
    assert!(markdown.contains("\\frac{1}{2}"), "{markdown}");
}
