//! Notes in, LaTeX projects out.
use crate::{
    lang::runtime::{
        run_conundrum::{ParseConundrumOptions, run_conundrum},
        state::parse_state::ConundrumCompileTarget,
    },
    output::{
        latex::export::{LatexProject, latex_assets, latex_citations, latex_project},
        typst::render_pdf::{PdfSettings, TypstAsset, TypstFile},
    },
};

const BIB: &str = "@book{french, author = {A. P. French}, title = {Vibrations and Waves}, publisher = {Norton}, year = {1971}}";

fn latex(note: &str) -> String {
    run_conundrum(ParseConundrumOptions { content: note.to_string(),
                                          target: ConundrumCompileTarget::Latex,
                                          trusted: true,
                                          ..Default::default() }).expect("Compiles")
                                                                 .content
}

fn file(project: &LatexProject, path: &str) -> String {
    let file = project.files.iter().find(|f| f.path == path).unwrap_or_else(|| panic!("No {path}"));
    String::from_utf8_lossy(&file.data).to_string()
}

/// Set `CDRM_LATEX_OUT` to a folder to keep the projects.
fn project(name: &str, note: &str, files: Vec<TypstFile>) -> LatexProject {
    let project = latex_project(&latex(note), files, BIB, PdfSettings::default());
    if let Ok(folder) = std::env::var("CDRM_LATEX_OUT") {
        for file in &project.files {
            let path = std::path::Path::new(&folder).join(name).join(&file.path);
            std::fs::create_dir_all(path.parent().expect("Has a folder")).expect("Makes the folder");
            std::fs::write(path, &file.data).expect("Writes the file");
        }
    }
    project
}

fn main_file(note: &str) -> String {
    file(&project("note", note, vec![]), "main.tex")
}

/// What LaTeX would stop at: an environment or brace that isn't closed, or a part left unfinished.
fn assert_balanced(note: &str, main: &str) {
    assert!(!main.contains("\\cdrm"), "Unfinished: {note}\n{main}");
    let mut open: Vec<&str> = Vec::new();
    let body = &main[main.find("\\begin{document}").expect("Has a body")..];
    for (i, _) in body.match_indices('\\') {
        let rest = &body[i + 1..];
        let name = |after: &'static str| rest.strip_prefix(after).and_then(|r| r.split('}').next());
        if let Some(name) = name("begin{") {
            open.push(name);
        } else if let Some(name) = name("end{") {
            assert_eq!(open.pop(), Some(name), "{note}\n{main}");
        }
    }
    assert!(open.is_empty(), "{open:?}: {note}\n{main}");
    let (mut depth, mut escaped) = (0i32, false);
    for c in body.chars() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        assert!(depth >= 0, "{note}\n{main}");
    }
    assert_eq!(depth, 0, "{note}\n{main}");
}

#[test]
fn a_whole_note_becomes_a_paper() {
    let project = project("paper", include_str!("../../testing/test_input/typst_paper.mdx"), vec![]);
    let main = file(&project, "main.tex");
    assert_balanced("paper", &main);
    for part in ["\\title{Damped Oscillations}",
                 "\\section{Introduction}\\label{sec:intro}",
                 "\\subsection{Results}",
                 "\\begin{equation}\n  \\label{eq:motion}\n  m\\ddot{x} + c\\dot{x} + kx = 0\n\\end{equation}",
                 "Dividing equation \\ref{eq:motion} by $m$",
                 "\\cite{french}",
                 "\\footnote{\\label{fn:1}Some books write $\\gamma = c / 2m$ instead.}",
                 "\\begin{callout}{Definition}",
                 "\\caption{Peaks, in millimeters.}",
                 "\\hyperref[sec:intro]{the introduction}",
                 "\\href{https://typst.app}{the web}",
                 "\\begin{lstlisting}[language=Python]\nx = x0 * exp(-z * w * t)\n\\end{lstlisting}",
                 "\\highlight{Important}",
                 "\\includegraphics[height=1em]{figures/tada.pdf}",
                 "\\bibliography{references}"]
    {
        assert!(main.contains(part), "{part}\n{main}");
    }
    assert!(file(&project, "references.bib").contains("Vibrations and Waves"));
    // Its Chinese words.
    assert_eq!(project.warnings.len(), 1, "{:?}", project.warnings);
}

#[test]
fn every_kind_of_element_can_be_written() {
    for note in ["a **b** *c* ~~d~~ ***e*** `f`",
                 "> quoted\n>\n> more",
                 "1. one\n2. two\n   - nested\n\n- [ ] todo\n- [x] done",
                 "| a | b |\n| --- | ---: |\n| 1 | $x$ |\n| | |",
                 "```python -- title=\"T\"\nprint(\"\\\"\")\n```",
                 "```mermaid\ngraph TD\nA --> B\n```",
                 "Text[^1] again[^1].\n\n[^1]: A note with $x$.",
                 "# Heading[^1]\n\n## Another[^2]\n\n[^1]: One.\n[^2]: Two.",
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
                 "<Table caption=\"C\">\na,b\n1,x\n2,#y\n</Table>",
                 "<LinePlot y={(x) => x} caption=\"L\" />",
                 "<VolumePlot value={(x, y, z) => x * y * z} samples={3} />\n\n<PolarPlot r={(theta) => 1 + cos(theta)} />",
                 "<KanbanBoard id=\"thesis\" />\n\n<Network />",
                 "<Template id=\"nowhere_#1\" />",
                 "<QRCode value=\"https://flusterapp.com\" />",
                 "<Youtube url=\"https://www.youtube.com/watch?v=dQw4w9WgXcQ\" />\n\n<Audio id=\"a\" />"]
    {
        assert_balanced(note, &main_file(note));
    }
}

#[test]
fn charts_are_drawn_and_pictures_asked_for() {
    let note = "<LinePlot id=\"waves\" y={(x) => sin(x)} caption=\"A wave.\" />\n\n![A spring](/photos/spring.svg)\n\n![b](/gone.png)";
    let source = latex(note);
    let asset = |reference: &str| TypstAsset { kind: "image".into(),
                                               reference: reference.into() };
    let assets = latex_assets(&source);
    assert!(assets.iter().all(|a| a.kind == "image") && assets.contains(&asset("/gone.png")), "{assets:?}");
    let svg = b"<svg xmlns='http://www.w3.org/2000/svg' width='9' height='9'/>".to_vec();
    let files = assets.into_iter().filter(|a| a.reference.ends_with("svg")).map(|asset| TypstFile { asset, data: svg.clone() }).collect();
    let project = project("pictures", note, files);
    let main = file(&project, "main.tex");
    assert!(main.contains("\\label{fig:waves}") && main.contains("\\placeholder{b}"), "{main}");
    let pictures: Vec<_> = project.files.iter().filter(|f| f.path.starts_with("figures/")).collect();
    assert_eq!(pictures.len(), 2, "The chart, and the SVG as a PDF");
    for picture in pictures {
        assert!(picture.data.starts_with(b"%PDF") && main.contains(&picture.path), "{}", picture.path);
    }
}

#[test]
fn a_picture_that_cannot_be_read_does_not_stop_the_export() {
    let note = "![a](/a.png)";
    let files = latex_assets(&latex(note)).into_iter()
                                          .map(|asset| TypstFile { asset,
                                                                   data: b"not a picture".to_vec() })
                                          .collect();
    let project = project("unreadable", note, files);
    assert_eq!(project.warnings, ["1 picture couldn't be read"]);
}

#[test]
fn an_odd_equation_keeps_its_number() {
    let main = main_file("Fine: $x^2$. Not: $\\input{/etc/passwd}$.\n\n$$ {#odd}\n\\nonsense{\n$$\n\nSee <EqRef id=\"odd\" />.");
    assert_balanced("odd", &main);
    assert!(main.contains("$x^2$") && !main.contains("\\input{"), "{main}");
    assert!(main.contains("\\label{eq:odd}\n  \\text{\\texttt{\\textbackslash{}nonsense\\{}}"), "{main}");
}

#[test]
fn citations_are_found_wherever_they_are() {
    let source = latex("# Title [[cite:a]]\n\nText [[cite:b]] [[cite:a]].[^1]\n\n[^1]: Note [[cite:c]].");
    let mut keys = latex_citations(&source);
    keys.sort();
    assert_eq!(keys, ["a", "b", "c"]);
}
