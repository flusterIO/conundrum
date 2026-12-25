//! Notes in, PDFs out.
use crate::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    },
    output::typst::render_pdf::{PdfResult, PdfSettings, TypstAsset, TypstFile, render_pdf, typst_assets, typst_project},
};

const BIB: &str = r#"
@book{french, author = {A. P. French}, title = {Vibrations and Waves}, publisher = {Norton}, year = {1971}}
@article{odd, author = {Unclosed
"#;

fn typst(note: &str) -> String {
    run_conundrum(ParseConundrumOptions { content: note.to_string(),
                                          target: ConundrumCompileTarget::Typst,
                                          trusted: true,
                                          ..Default::default() }).expect("Compiles")
                                                                 .content
}

fn pdf_with(note: &str, files: Vec<TypstFile>, style: Option<&str>) -> PdfResult {
    let source = typst(note);
    let settings = PdfSettings { author: "Emmy Noether".into(),
                                 date: "December 23, 2026".into(),
                                 ..Default::default() };
    let result = render_pdf(&source, files, BIB, style.map(String::from), settings)
        .unwrap_or_else(|e| panic!("{e}\n--- source\n{source}"));
    assert!(result.data.starts_with(b"%PDF"));
    result
}

/// Set `CDRM_PDF_OUT` to a folder to keep the PDFs and look at them.
fn keep(name: &str, pdf: &PdfResult) {
    if let Ok(folder) = std::env::var("CDRM_PDF_OUT") {
        std::fs::write(format!("{folder}/{name}.pdf"), &pdf.data).expect("Writes the PDF");
    }
}

#[test]
fn a_whole_note_becomes_a_paper() {
    let pdf = pdf_with(include_str!("../../testing/test_input/typst_paper.mdx"), vec![], None);
    keep("paper", &pdf);
    assert_eq!(pdf.warnings, Vec::<String>::new());
}

#[test]
fn every_kind_of_element_can_be_typeset() {
    for note in ["a **b** *c* ~~d~~ ***e*** `f`",
                 "> quoted\n>\n> more",
                 "1. one\n2. two\n   - nested\n\n- [ ] todo\n- [x] done",
                 "| a | b |\n| --- | ---: |\n| 1 | $x$ |\n| | |",
                 "```python -- title=\"T\"\nprint(\"\\\"\")\n```",
                 "```mermaid\ngraph TD\nA --> B\n```",
                 "Text[^1] again[^1].\n\n[^1]: A note with $x$.",
                 "[a](https://x.org) [b](id:nowhere) [c](note:other) [d](audio:x@1:00)",
                 ":smile: #[[tag]]\n\n---\n",
                 "<Admonition title=\"T\">Body</Admonition>\n\n<Hint>Body</Hint>",
                 "<Card title=\"T\" subtitle=\"S\">Body</Card>\n\n<Container>Body</Container>",
                 "<Tabs>\n<Tab label=\"One\">First</Tab>\n<Tab label=\"Two\">Second</Tab>\n</Tabs>",
                 "<Grid columns={2}>\n<Card title=\"A\">a</Card>\n<Card title=\"B\">b</Card>\n</Grid>",
                 "<Hl>lit</Hl> <Ul>under</Ul> <Color color=\"#ff0000\" />",
                 "<Image src=\"/a.png\" id=\"f\" caption=\"Cap $x$\" />\n\nFigure <FigRef id=\"f\" />",
                 "<Image src={[\"/a.png\", \"/b.png\"]} id=\"g\" caption=\"Both $x$\" />\n\nFigure <FigRef id=\"g\" />",
                 "<Image src={[\"/a.png\", \"/b.png\"]} caption={[\"One $x$\", \"Two\"]} />",
                 "<Toc />\n\n# A\n\n## B",
                 "<Logic render=\"both\">\nlet x = 2; x * 21\n</Logic>\n\n<Logic>\nexpr(\"x^2\").diff(\"x\")\n</Logic>",
                 "<Logic>\nexpr(\"x^2\").to_numpy_fn(\"f\")\n</Logic>\n\nInline <Logic inline>expr(\"sin(x)\").to_numpy()</Logic>",
                 "<Table caption=\"C\">\na,b\n1,x\n2,#y\n</Table>",
                 "<LinePlot y={(x) => x} caption=\"L\" />",
                 "<VectorFieldPlot u={(x, y, z) => -y} v={(x, y, z) => x} w={1} normalize />\n\n<VolumePlot value={(x, y, z) => x * y * z} samples={3} />",
                 "<DistributionPlot x={[1, 2, 2, 3]} />\n\n<PolarPlot r={(theta) => 1 + cos(theta)} />\n\n<CarpetContourPlot y={(a, b) => a + b} z={(a, b) => a * b} />",
                 "<KanbanBoard id=\"thesis\" />\n\n<Network />",
                 "<Template id=\"nowhere_#1\" />",
                 "<Youtube url=\"https://www.youtube.com/watch?v=dQw4w9WgXcQ\" />\n\n<Audio id=\"a\" />"]
    {
        let pdf = pdf_with(note, vec![], None);
        assert!(!pdf.warnings.iter().any(|w| w.contains("Typst")), "{note}: {:?}", pdf.warnings);
    }
}

#[test]
fn charts_are_drawn() {
    let note = "# Charts\n\n\
        <LinePlot id=\"waves\" y={(x) => sin(x)} label=\"sin\" y2={(x) => cos(x)} label2=\"cos\" xMin={-6.28} xMax={6.28} xLabel=\"Time (s)\" yLabel=\"Height #1\" caption=\"Two *waves*.\" />\n\n\
        <BarChart x={[\"Control\", \"Low dose\", \"High dose\"]} y={[4, 7.5, -2]} label=\"2025\" y2={[5, 6, 3]} label2=\"2026\" />\n\n\
        <BarChart x={[\"A rather long name\", \"Another long name\", \"A third long name\", \"The last long name\"]} y={[1, 2, 3, 4]} y2={[4, 3, 2, 1]} stacked />\n\n\
        <BarChart x={[\"A\", \"B\"]} y={[4, 7.5]} horizontal />\n\n\
        <ScatterPlot x={[1, 2, 3, 4]} y={[2, 3, 5, 9]} label=\"a\" y2={[1, 4, 4, 6]} label2=\"b\" />\n\n\
        <LinePlot x={[1, 10, 100, 1000]} y={[1, 100, 1000, 10000]} logX logY markers />\n\n\
        <PieChart labels={[\"Rent\", \"Food\", \"Books\", \"Stamps\"]} values={[50, 30, 18, 2]} donut={0.4} />\n";
    let source = typst(note);
    assert_eq!(typst_assets(&source), [], "Every chart is drawn: {source}");
    assert_eq!(source.matches("cdrm-chart(").count(), 6, "{source}");
    assert!(source.contains("cdrm-pie(hole: 0.4"), "{source}");
    let pdf = pdf_with(note, vec![], None);
    keep("charts", &pdf);
    assert_eq!(pdf.warnings, Vec::<String>::new());
}

#[test]
fn quiver_plots_are_drawn_in_black() {
    let note = "<QuiverPlot u={(x, y) => -y} v={(x, y) => x} samples={4} caption=\"A *vortex*.\" />\n";
    let source = typst(note);
    assert_eq!(typst_assets(&source), [], "{source}");
    assert_eq!(source.matches("(\"arrow\", 0, ").count(), 16, "{source}");
    assert!(!source.contains("(\"line\"") && !source.contains("Series 2"), "{source}");
    let pdf = pdf_with(note, vec![], None);
    keep("quiver", &pdf);
    assert_eq!(pdf.warnings, Vec::<String>::new());
}

#[test]
fn error_bars_are_drawn() {
    crate::ecosystem::datasets::dataset_registry::register_dataset_csv("blank_error_sides".to_string(),
                                                                       "x,y,up,down\n1,2,1,\n2,3,,\n3,4,1,1\n".to_string()).unwrap();
    let source = typst("<ScatterPlot data=\"blank_error_sides\" x=\"x\" y=\"y\" yError=\"up\" yErrorMinus=\"down\" />\n");
    assert_eq!(source.matches("(\"error\", 0, ").count(), 2, "Nothing where both sides are blank: {source}");
    let source = typst("<ScatterPlot x={[1, 2]} y={[3, 1]} yError={0.5} />\n\n<BarChart x={[\"A\", \"B\"]} y={[4, 7]} yError={[1, 2]} />\n");
    assert_eq!(source.matches("(\"error\", 0, ").count(), 4, "{source}");
    let pdf = pdf_with("<BarChart x={[\"A\", \"B\"]} y={[4, 7]} y2={[2, 3]} yError={[1, 2]} yErrorMinus={0.5} horizontal />\n", vec![], None);
    keep("error_bars", &pdf);
    assert_eq!(pdf.warnings, Vec::<String>::new());
}

#[test]
fn text_prints_as_written() {
    let source = typst("Pay \\$5 for #1 @ a//b, a_b & [x] = -1; (y) ~z");
    assert!(source.contains("\\@ a\\/\\/b\\,"), "{source}");
    pdf_with("= not a heading\n\n+ 3 @nobody <nothing> /* open", vec![], None);
}

#[test]
fn an_odd_equation_becomes_an_image() {
    let pdf = pdf_with("Fine: $x^2$. Odd: $\\ce{H2O}$.\n\n$$\n\\nonsense{\n$$", vec![], None);
    keep("odd_equations", &pdf);
    assert_eq!(pdf.warnings, ["1 equation is shown as an image", "1 equation is shown as LaTeX"]);
}

#[test]
fn citations_without_a_source_are_marked() {
    let pdf = pdf_with("Known [[cite:french]], unknown [[cite:nobody]], unreadable [[cite:odd]].", vec![], None);
    keep("citations", &pdf);
    assert_eq!(pdf.warnings.len(), 2, "{:?}", pdf.warnings);
}

#[test]
fn a_broken_style_or_picture_does_not_stop_the_export() {
    let note = "[[cite:french]]\n\n![a](/a.png)";
    let asset = TypstAsset { kind: "image".into(),
                             reference: "/a.png".into() };
    assert_eq!(typst_assets(&typst(note)), [asset.clone()]);
    let file = TypstFile { asset,
                           data: b"not a picture".to_vec() };
    let pdf = pdf_with(note, vec![file], Some("<nonsense/>"));
    assert_eq!(pdf.warnings.len(), 2, "{:?}", pdf.warnings);
}

#[test]
fn a_project_has_every_file_the_note_needs() {
    let note = "# Waves\n\n$x^2$ [[cite:french]]\n\n![a](/a.svg)";
    let picture = b"<svg xmlns='http://www.w3.org/2000/svg' width='9' height='9'/>".to_vec();
    let file = TypstFile { asset: TypstAsset { kind: "image".into(),
                                               reference: "/a.svg".into() },
                           data: picture.clone() };
    let project = typst_project(&typst(note), vec![file], BIB, None, PdfSettings::default()).expect("Typesets");
    let text = |path: &str| {
        let file = project.files.iter().find(|f| f.path == path).unwrap_or_else(|| panic!("No {path}"));
        String::from_utf8_lossy(&file.data).to_string()
    };
    assert!(text("main.typ").contains("#import \"conundrum/conundrum.typ\""), "{}", text("main.typ"));
    assert!(text("conundrum/references.bib").contains("Vibrations and Waves"));
    assert_eq!(text("conundrum/files/0").as_bytes(), picture);
    for path in ["conundrum/conundrum.typ", "conundrum/context.json", "conundrum/mitex/mitex.wasm"] {
        assert!(!text(path).is_empty(), "{path}");
    }
    // To compile with Typst itself: `typst compile main.typ` in this folder.
    if let Ok(folder) = std::env::var("CDRM_PDF_OUT") {
        for file in &project.files {
            let path = std::path::Path::new(&folder).join("project").join(&file.path);
            std::fs::create_dir_all(path.parent().expect("Has a folder")).expect("Makes the folder");
            std::fs::write(path, &file.data).expect("Writes the file");
        }
    }
}

#[test]
fn a_qr_code_is_drawn() {
    let pdf = pdf_with("# Code\n\n<QRCode value=\"https://flusterapp.com\" />\n", vec![], None);
    keep("qr_code", &pdf);
    assert_eq!(pdf.warnings, Vec::<String>::new());
}
