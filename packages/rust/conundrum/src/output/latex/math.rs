//! Equations, which notes write for KaTeX. Nearly all of it is LaTeX already.

use super::{
    escape::{code, label, reaches_outside},
    symbols::{Printed, printed},
};

/// Environments KaTeX takes on their own, that LaTeX wants written another way inside `equation`.
const INNER: [(&str, &str); 9] = [("align", "aligned"),
                                  ("align*", "aligned"),
                                  ("alignat", "alignedat"),
                                  ("alignat*", "alignedat"),
                                  ("gather", "gathered"),
                                  ("gather*", "gathered"),
                                  ("split", "split"),
                                  ("equation", ""),
                                  ("equation*", "")];

/// `$…$`. An equation LaTeX couldn't read is `Err`, with why.
pub fn inline(latex: &str) -> Result<String, String> {
    let body = clean(latex)?;
    Ok(if body.is_empty() { body } else { format!("${body}$") })
}

/// An equation on lines of its own.
pub fn display(latex: &str, numbered: bool, id: Option<&str>) -> Result<String, String> {
    let mut body = clean(latex)?;
    if body.is_empty() {
        return Ok(body);
    }
    if let Some((name, inner)) = INNER.iter().find_map(|(from, to)| {
                                               let inner = body.strip_prefix(&format!("\\begin{{{from}}}"))?
                                                               .strip_suffix(&format!("\\end{{{from}}}"))?;
                                               (!inner.contains(&format!("\\begin{{{from}}}"))).then_some((*to, inner))
                                           })
    {
        // Numbers belong to the whole equation here.
        let inner = without_tags(inner.trim());
        body = if name.is_empty() { inner } else { format!("\\begin{{{name}}}\n{inner}\n\\end{{{name}}}") };
    } else if let Some(name) = loose_lines(&body) {
        body = format!("\\begin{{{name}}}\n{}\n\\end{{{name}}}", without_tags(&body));
    }
    let body: String = body.lines().map(|line| format!("  {line}\n")).collect();
    Ok(if numbered {
           let id = id.map(|id| format!("  \\label{{{}}}\n", label("eq", id))).unwrap_or_default();
           format!("\\begin{{equation}}\n{id}{body}\\end{{equation}}")
       } else {
           format!("\\[\n{body}\\]")
       })
}

/// An equation LaTeX can't read, as its source. It keeps its number, so the ones after it do too.
pub fn as_written(latex: &str, numbered: bool, id: Option<&str>) -> String {
    let latex = code(&latex.split_whitespace().collect::<Vec<_>>().join(" "));
    if !numbered {
        return format!("\\begin{{center}}\n  \\texttt{{{latex}}}\n\\end{{center}}");
    }
    let id = id.map(|id| format!("  \\label{{{}}}\n", label("eq", id))).unwrap_or_default();
    format!("\\begin{{equation}}\n{id}  \\text{{\\texttt{{{latex}}}}}\n\\end{{equation}}")
}

/// KaTeX breaks lines anywhere; LaTeX needs an environment around them.
fn loose_lines(body: &str) -> Option<&'static str> {
    let (mut depth, mut environments) = (0i32, 0i32);
    let (mut breaks, mut aligns) = (false, false);
    let mut chars = body.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => {
                let rest = &body[i + 1..];
                environments += rest.starts_with("begin{") as i32 - rest.starts_with("end{") as i32;
                breaks |= rest.starts_with('\\') && depth == 0 && environments == 0;
                chars.next();
            }
            '{' => depth += 1,
            '}' => depth -= 1,
            '&' => aligns |= depth == 0 && environments == 0,
            _ => {}
        }
    }
    if aligns { Some("aligned") } else if breaks { Some("gathered") } else { None }
}

/// Without `\tag{…}` and `\notag`.
fn without_tags(body: &str) -> String {
    let mut body = body.replace("\\notag", "").replace("\\nonumber", "");
    while let Some(start) = body.find("\\tag") {
        let mut depth = 0;
        let end = body[start..].char_indices().find_map(|(i, c)| {
                                                  match c {
                                                      '{' => depth += 1,
                                                      '}' => depth -= 1,
                                                      _ => return None,
                                                  }
                                                  (depth == 0).then_some(start + i + 1)
                                              });
        body.replace_range(start..end.unwrap_or(start + 4), "");
    }
    body
}

/// The equation with its comments and blank lines gone and its symbols as commands, or what's wrong
/// with it: LaTeX stops at an equation that isn't closed, and takes the rest of the note with it.
fn clean(latex: &str) -> Result<String, String> {
    let lines: Vec<&str> = latex.lines().map(|line| without_comment(line).trim_end()).filter(|l| !l.trim().is_empty()).collect();
    let mut body = lines.join("\n").trim().to_string();
    while let Some(shorter) = body.strip_suffix("\\\\") {
        body = shorter.trim_end().to_string();
    }
    check(&body)?;
    // LaTeX has an `\empty` of its own, which prints nothing.
    let mut out = String::with_capacity(body.len());
    let mut rest = body.as_str();
    while let Some(at) = rest.find("\\empty") {
        let after = &rest[at + 6..];
        out.push_str(&rest[..at]);
        out.push_str(if after.starts_with(|c: char| c.is_ascii_alphabetic()) { "\\empty" } else { "\\emptyset" });
        rest = after;
    }
    out.push_str(rest);
    Ok(symbols(&out))
}

fn without_comment(line: &str) -> &str {
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        match c {
            '%' if !escaped => return &line[..i],
            '\\' => escaped = !escaped,
            _ => escaped = false,
        }
    }
    line
}

fn symbols(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    // `\text{…}` is the one place where a command for math needs to say so.
    let has_text = ["\\text", "\\mbox", "\\operatorname", "\\ce{", "\\pu{"].iter().any(|c| body.contains(c));
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        match printed(c) {
            Printed::Itself | Printed::Emoji | Printed::OtherScript if c.is_ascii() => out.push(c),
            Printed::Math(command) if command.starts_with('\'') || command.starts_with('^') || !command.starts_with('\\') => {
                out.push_str(command)
            }
            Printed::Math(command) => {
                if has_text {
                    out.push_str(&format!("\\ensuremath{{{command}}}"));
                } else {
                    out.push_str(command);
                    // Or the next letter would become part of the command.
                    if chars.peek().is_some_and(|n| n.is_ascii_alphabetic()) && !command.ends_with('}') {
                        out.push(' ');
                    }
                }
            }
            Printed::Superscript(plain) => {
                let mut run = String::from(plain);
                while let Some(Printed::Superscript(next)) = chars.peek().map(|n| printed(*n)) {
                    run.push(next);
                    chars.next();
                }
                out.push_str(&format!("^{{{run}}}"));
            }
            Printed::Subscript(plain) => {
                let mut run = String::from(plain);
                while let Some(Printed::Subscript(next)) = chars.peek().map(|n| printed(*n)) {
                    run.push(next);
                    chars.next();
                }
                out.push_str(&format!("_{{{run}}}"));
            }
            Printed::Text(command) => out.push_str(command),
            Printed::Nothing => {}
            _ if has_text => out.push(c),
            _ => out.push_str(&format!("\\text{{{c}}}")),
        }
    }
    out
}

fn check(body: &str) -> Result<(), String> {
    if let Some(command) = reaches_outside(body) {
        return Err(format!("it has {command} in it"));
    }
    let mut braces = 0i32;
    let mut environments: Vec<&str> = Vec::new();
    let (mut lefts, mut dollars) = (0i32, 0);
    let mut i = 0;
    while let Some(c) = body[i..].chars().next() {
        let rest = &body[i..];
        i += c.len_utf8();
        match c {
            '\\' => {
                let Some(next) = body[i..].chars().next() else { return Err("it ends with a backslash".into()) };
                let named = |command: &str| {
                    rest.strip_prefix(command).filter(|after| !after.starts_with(|c: char| c.is_ascii_alphabetic()))
                };
                let environment = |after: &'_ str| after.trim_start().strip_prefix('{').and_then(|n| n.find('}').map(|e| n[..e].to_string()));
                if let Some(after) = named("\\begin") {
                    let Some(name) = environment(after) else { return Err("a \\begin has no name".into()) };
                    let at = body.len() - after.len() + after.find(&name).unwrap_or(0);
                    environments.push(&body[at..at + name.len()]);
                } else if let Some(after) = named("\\end") {
                    let name = environment(after);
                    if environments.pop() != name.as_deref() {
                        return Err(format!("\\end{{{}}} doesn't match its \\begin", name.unwrap_or_default()));
                    }
                } else if named("\\left").is_some() {
                    lefts += 1;
                } else if named("\\right").is_some() {
                    lefts -= 1;
                }
                if lefts < 0 {
                    return Err("a \\right has no \\left".into());
                }
                i += next.len_utf8();
            }
            '{' => braces += 1,
            '}' => braces -= 1,
            '$' if braces == 0 => return Err("it has a $ in it".into()),
            '$' => dollars += 1,
            '#' => return Err("it has a # in it".into()),
            _ => {}
        }
        if braces < 0 {
            return Err("a } has no {".into());
        }
    }
    if braces > 0 {
        Err("a { isn't closed".into())
    } else if let Some(name) = environments.last() {
        Err(format!("\\begin{{{name}}} has no \\end"))
    } else if lefts > 0 {
        Err("a \\left has no \\right".into())
    } else if dollars % 2 != 0 {
        Err("it has a $ in it".into())
    } else {
        Ok(())
    }
}

/// Commands KaTeX has and LaTeX doesn't.
pub const DEFINITIONS: [(&str, &str); 25] = [("\\R", "\\mathbb{R}"),
                                             ("\\N", "\\mathbb{N}"),
                                             ("\\Z", "\\mathbb{Z}"),
                                             ("\\Q", "\\mathbb{Q}"),
                                             ("\\Reals", "\\mathbb{R}"),
                                             ("\\reals", "\\mathbb{R}"),
                                             ("\\natnums", "\\mathbb{N}"),
                                             ("\\cnums", "\\mathbb{C}"),
                                             ("\\Complex", "\\mathbb{C}"),
                                             ("\\argmin", "\\operatorname*{arg\\,min}"),
                                             ("\\argmax", "\\operatorname*{arg\\,max}"),
                                             ("\\bold", "\\mathbf"),
                                             ("\\Bbb", "\\mathbb"),
                                             ("\\lt", "<"),
                                             ("\\gt", ">"),
                                             ("\\degree", "^{\\circ}"),
                                             ("\\infin", "\\infty"),
                                             ("\\sdot", "\\cdot"),
                                             ("\\isin", "\\in"),
                                             ("\\exist", "\\exists"),
                                             ("\\sub", "\\subset"),
                                             ("\\sube", "\\subseteq"),
                                             ("\\plusmn", "\\pm"),
                                             ("\\thetasym", "\\vartheta"),
                                             ("\\Alpha", "\\mathrm{A}")];

/// The packages that have commands `amsmath` and `amssymb` don't.
pub const PACKAGES: [(&str, &[&str]); 9] =
    [("mhchem", &["\\ce", "\\pu"]),
     ("mathtools",
      &["\\coloneqq", "\\eqqcolon", "\\vcentcolon", "\\begin{dcases}", "\\begin{rcases}", "\\begin{drcases}", "\\begin{pmatrix*}",
        "\\begin{bmatrix*}", "\\begin{vmatrix*}", "\\begin{matrix*}", "\\xleftrightarrow", "\\xhookrightarrow", "\\xRightarrow",
        "\\underbracket", "\\overbracket", "\\mathclap", "\\mathllap", "\\mathrlap", "\\prescript"]),
     ("cancel", &["\\cancel", "\\bcancel", "\\xcancel"]),
     ("bm", &["\\bm"]),
     ("mathrsfs", &["\\mathscr"]),
     ("stmaryrd", &["\\llbracket", "\\rrbracket", "\\lightning"]),
     ("esint", &["\\oiint", "\\oiiint"]),
     ("braket", &["\\bra", "\\ket", "\\braket", "\\Bra", "\\Ket", "\\Braket", "\\Set"]),
     ("amscd", &["\\begin{CD}"])];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equations_keep_their_latex() {
        assert_eq!(inline(" x^2 ").unwrap(), "$x^2$");
        assert_eq!(inline("").unwrap(), "");
        assert_eq!(display("m\\ddot{x} = 0", true, Some("motion")).unwrap(),
                   "\\begin{equation}\n  \\label{eq:motion}\n  m\\ddot{x} = 0\n\\end{equation}");
        assert_eq!(display("x\n\n% why\n= 5 \\% \\\\", false, None).unwrap(), "\\[\n  x\n  = 5 \\%\n\\]");
    }

    #[test]
    fn lines_get_an_environment() {
        let aligned = "\\begin{equation}\n  \\begin{aligned}\n  a &= b \\\\\n  &= c \n  \\end{aligned}\n\\end{equation}";
        assert_eq!(display("\\begin{align}\na &= b \\\\\n&= c \\tag{3}\n\\end{align}", true, None).unwrap(), aligned);
        assert!(display("a &= b \\\\ &= c", true, None).unwrap().contains("\\begin{aligned}"));
        assert!(display("a \\\\ b", true, None).unwrap().contains("\\begin{gathered}"));
        let matrix = "\\begin{pmatrix} 1 & 2 \\\\ 3 & 4 \\end{pmatrix}";
        assert_eq!(display(matrix, false, None).unwrap(), format!("\\[\n  {matrix}\n\\]"));
        assert!(!display("\\substack{a \\\\ b}", false, None).unwrap().contains("gathered"));
        assert_eq!(display("x \\tag{A}", false, None).unwrap(), "\\[\n  x \\tag{A}\n\\]");
    }

    #[test]
    fn symbols_become_commands() {
        assert_eq!(inline("αx ≤ β²³ + a₁₂").unwrap(), "$\\alpha x \\leq \\beta^{23} + a_{12}$");
        assert_eq!(inline("\\text{angle θ}").unwrap(), "$\\text{angle \\ensuremath{\\theta}}$");
        assert_eq!(inline("\\empty \\emptyset").unwrap(), "$\\emptyset \\emptyset$");
        assert_eq!(inline("90°").unwrap(), "$90^{\\circ}$");
    }

    #[test]
    fn what_latex_would_stop_at_is_refused() {
        for broken in ["\\frac{1}{2", "a}", "\\begin{cases} a", "\\begin{a}\\end{b}", "\\left( x", "x \\right)", "x\\", "a $ b", "#1", "\\text{$a}", "\\input{a}"] {
            assert!(inline(broken).is_err(), "{broken}");
        }
        for fine in ["\\left( x \\right)", "\\leftarrow", "\\{ a \\}", "\\text{if $a$}", "\\left\\{ a \\right.", "\\#1"] {
            assert!(inline(fine).is_ok(), "{fine}");
        }
    }
}
