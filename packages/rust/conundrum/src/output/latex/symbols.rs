//! Characters LaTeX has to be told how to print.

/// How a character prints with pdfLaTeX, the usual one of journals and Overleaf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Printed {
    /// As it is.
    Itself,
    /// Nothing: it only matters on a screen.
    Nothing,
    /// A command that works in text.
    Text(&'static str),
    /// A command that works in math.
    Math(&'static str),
    Superscript(char),
    Subscript(char),
    /// Drawn as a picture.
    Emoji,
    /// Only with XeLaTeX or LuaLaTeX, and a font that has it.
    OtherScript,
}

const SUPERSCRIPTS: &str = "⁰0¹1²2³3⁴4⁵5⁶6⁷7⁸8⁹9⁺+⁻-⁼=⁽(⁾)ⁿnⁱi";
const SUBSCRIPTS: &str = "₀0₁1₂2₃3₄4₅5₆6₇7₈8₉9₊+₋-₌=₍(₎)";

fn pair(table: &str, c: char) -> Option<char> {
    let mut chars = table.chars();
    while let (Some(from), Some(to)) = (chars.next(), chars.next()) {
        if from == c {
            return Some(to);
        }
    }
    None
}

pub fn printed(c: char) -> Printed {
    if c.is_ascii() {
        return Printed::Itself;
    }
    if let Some(plain) = pair(SUPERSCRIPTS, c) {
        return Printed::Superscript(plain);
    }
    if let Some(plain) = pair(SUBSCRIPTS, c) {
        return Printed::Subscript(plain);
    }
    if let Some(command) = math(c) {
        return Printed::Math(command);
    }
    match c {
        '\u{a0}' | '\u{2007}' => Printed::Text("~"),
        '\u{2009}' | '\u{202f}' | '\u{200a}' | '\u{2006}' => Printed::Text("\\,"),
        '\u{2002}' | '\u{2003}' | '\u{2004}' | '\u{2005}' | '\u{2008}' | '\u{2028}' | '\u{2029}' => Printed::Text(" "),
        '\u{ad}' => Printed::Text("\\-"),
        '\u{2010}' | '\u{2011}' => Printed::Text("-"),
        '\u{2015}' => Printed::Text("—"),
        // The lines of tables and folder trees.
        '─' | '━' | '═' => Printed::Text("-"),
        '│' | '┃' | '║' => Printed::Text("|"),
        '\u{2500}'..='\u{257f}' => Printed::Text("+"),
        '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}' | '\u{feff}' | '\u{fe00}'..='\u{fe0f}' => Printed::Nothing,
        // The rest of Latin-1, and what T1 fonts have of Latin Extended-A.
        '\u{a1}'..='\u{ff}' => Printed::Itself,
        '\u{126}' | '\u{127}' | '\u{138}' | '\u{149}' | '\u{166}' | '\u{167}' | '\u{17f}' => Printed::OtherScript,
        '\u{100}'..='\u{17e}' | 'Ș' | 'ș' | 'Ț' | 'ț' => Printed::Itself,
        '–' | '—' | '‘' | '’' | '‚' | '“' | '”' | '„' | '†' | '‡' | '•' | '…' | '‰' | '‹' | '›' | '€' | '™' => Printed::Itself,
        c if is_emoji(c) => Printed::Emoji,
        _ => Printed::OtherScript,
    }
}

pub fn is_emoji(c: char) -> bool {
    matches!(c, '\u{1f000}'..='\u{1faff}' | '\u{2600}'..='\u{27bf}' | '\u{2b00}'..='\u{2bff}' | '\u{231a}' | '\u{231b}' | '\u{23e9}'..='\u{23fa}')
}

/// Joins emoji into one: skin tones, `👩‍🔬`, flags and `❤️`.
pub fn continues_emoji(c: char) -> bool {
    matches!(c, '\u{200d}' | '\u{fe0f}' | '\u{20e3}' | '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e007f}')
}

/// Chinese, Japanese and Korean, which have a package of their own.
pub fn is_cjk(c: char) -> bool {
    matches!(c, '\u{1100}'..='\u{11ff}' | '\u{2e80}'..='\u{303f}' | '\u{3040}'..='\u{30ff}' | '\u{3100}'..='\u{4dbf}'
        | '\u{4e00}'..='\u{9fff}' | '\u{ac00}'..='\u{d7af}' | '\u{f900}'..='\u{faff}' | '\u{ff00}'..='\u{ffef}' | '\u{20000}'..='\u{3134f}')
}

fn math(c: char) -> Option<&'static str> {
    Some(match c {
        'α' => "\\alpha", 'β' => "\\beta", 'γ' => "\\gamma", 'δ' => "\\delta", 'ε' => "\\varepsilon", 'ϵ' => "\\epsilon",
        'ζ' => "\\zeta", 'η' => "\\eta", 'θ' => "\\theta", 'ϑ' => "\\vartheta", 'ι' => "\\iota", 'κ' => "\\kappa",
        'λ' => "\\lambda", 'μ' | 'µ' => "\\mu", 'ν' => "\\nu", 'ξ' => "\\xi", 'ο' => "o", 'π' => "\\pi", 'ϖ' => "\\varpi",
        'ρ' => "\\rho", 'ϱ' => "\\varrho", 'σ' => "\\sigma", 'ς' => "\\varsigma", 'τ' => "\\tau", 'υ' => "\\upsilon",
        'φ' => "\\varphi", 'ϕ' => "\\phi", 'χ' => "\\chi", 'ψ' => "\\psi", 'ω' => "\\omega",
        'Α' => "\\mathrm{A}", 'Β' => "\\mathrm{B}", 'Γ' => "\\Gamma", 'Δ' | '∆' => "\\Delta", 'Ε' => "\\mathrm{E}",
        'Ζ' => "\\mathrm{Z}", 'Η' => "\\mathrm{H}", 'Θ' => "\\Theta", 'Ι' => "\\mathrm{I}", 'Κ' => "\\mathrm{K}",
        'Λ' => "\\Lambda", 'Μ' => "\\mathrm{M}", 'Ν' => "\\mathrm{N}", 'Ξ' => "\\Xi", 'Ο' => "\\mathrm{O}", 'Π' => "\\Pi",
        'Ρ' => "\\mathrm{P}", 'Σ' => "\\Sigma", 'Τ' => "\\mathrm{T}", 'Υ' => "\\Upsilon", 'Φ' => "\\Phi",
        'Χ' => "\\mathrm{X}", 'Ψ' => "\\Psi", 'Ω' | '\u{2126}' => "\\Omega",
        '±' => "\\pm", '∓' => "\\mp", '×' => "\\times", '÷' => "\\div", '·' | '⋅' => "\\cdot", '−' => "-", '¬' => "\\neg",
        '∗' => "\\ast", '∘' => "\\circ", '∙' => "\\bullet", '√' => "\\surd", '∞' => "\\infty", '∂' => "\\partial",
        '∇' => "\\nabla", '∑' => "\\sum", '∏' => "\\prod", '∐' => "\\coprod", '∫' => "\\int", '∬' => "\\iint",
        '∭' => "\\iiint", '∮' => "\\oint", '∝' => "\\propto", '∠' => "\\angle", '°' => "^{\\circ}", '′' => "'", '″' => "''",
        '≠' => "\\neq", '≈' => "\\approx", '≡' => "\\equiv", '≅' => "\\cong", '≃' => "\\simeq", '∼' => "\\sim",
        '≤' | '⩽' => "\\leq", '≥' | '⩾' => "\\geq", '≪' => "\\ll", '≫' => "\\gg", '≲' => "\\lesssim", '≳' => "\\gtrsim",
        '≺' => "\\prec", '≻' => "\\succ", '≔' => ":=", '∈' => "\\in", '∉' => "\\notin", '∋' => "\\ni", '⊂' => "\\subset",
        '⊃' => "\\supset", '⊆' => "\\subseteq", '⊇' => "\\supseteq", '∪' => "\\cup", '∩' => "\\cap", '∅' => "\\emptyset",
        '∖' => "\\setminus", '∀' => "\\forall", '∃' => "\\exists", '∄' => "\\nexists", '∧' => "\\wedge", '∨' => "\\vee",
        '⊢' => "\\vdash", '⊨' => "\\models", '⊤' => "\\top", '⊥' => "\\perp", '∥' => "\\parallel", '⊕' => "\\oplus",
        '⊗' => "\\otimes", '⊙' => "\\odot", '†' => return None, '∴' => "\\therefore", '∵' => "\\because",
        '→' => "\\rightarrow", '←' => "\\leftarrow", '↔' => "\\leftrightarrow", '↑' => "\\uparrow", '↓' => "\\downarrow",
        '⇒' => "\\Rightarrow", '⇐' => "\\Leftarrow", '⇔' => "\\Leftrightarrow", '↦' => "\\mapsto", '⟶' => "\\longrightarrow",
        '⟹' => "\\Longrightarrow", '⟺' => "\\Longleftrightarrow", '↪' => "\\hookrightarrow", '⇌' => "\\rightleftharpoons",
        '⟨' | '〈' => "\\langle", '⟩' | '〉' => "\\rangle", '⌈' => "\\lceil", '⌉' => "\\rceil", '⌊' => "\\lfloor", '⌋' => "\\rfloor",
        '…' => return None, '⋯' => "\\cdots", '⋮' => "\\vdots", '⋱' => "\\ddots", 'ℏ' => "\\hbar", 'ℓ' => "\\ell", 'ℜ' => "\\Re",
        'ℑ' => "\\Im", 'ℵ' => "\\aleph", 'ℝ' => "\\mathbb{R}", 'ℂ' => "\\mathbb{C}", 'ℕ' => "\\mathbb{N}", 'ℤ' => "\\mathbb{Z}",
        'ℚ' => "\\mathbb{Q}", 'ℙ' => "\\mathbb{P}", '𝔼' => "\\mathbb{E}", '□' | '▢' | '☐' => "\\square", '■' | '▪' => "\\blacksquare",
        '○' | '◯' => "\\bigcirc", '●' => "\\bullet", '◦' => "\\circ", '△' | '▵' => "\\triangle", '▲' => "\\blacktriangle",
        '▶' | '►' => "\\blacktriangleright", '▼' => "\\blacktriangledown", '◆' => "\\blacklozenge", '◇' => "\\Diamond", '★' => "\\bigstar",
        '✓' | '✔' => "\\checkmark", '✗' | '✘' | '✕' => "\\times", '☑' | '☒' => "\\boxtimes",
        _ => return None,
    })
}
