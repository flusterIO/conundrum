//! Symbol names as LaTeX: Greek letters, subscripts and accents, so `theta_0`, `v_max` and
//! `xdot` come out as $\theta_{0}$, $v_{\mathrm{max}}$ and $\dot{x}$.

/// Greek letters (and a few physics names) by their spelled-out name.
const GREEK: &[(&str, &str)] = &[("alpha", "\\alpha"),
                                 ("beta", "\\beta"),
                                 ("gamma", "\\gamma"),
                                 ("delta", "\\delta"),
                                 ("epsilon", "\\epsilon"),
                                 ("varepsilon", "\\varepsilon"),
                                 ("zeta", "\\zeta"),
                                 ("eta", "\\eta"),
                                 ("theta", "\\theta"),
                                 ("vartheta", "\\vartheta"),
                                 ("iota", "\\iota"),
                                 ("kappa", "\\kappa"),
                                 ("lambda", "\\lambda"),
                                 ("lamda", "\\lambda"),
                                 ("mu", "\\mu"),
                                 ("nu", "\\nu"),
                                 ("xi", "\\xi"),
                                 ("omicron", "o"),
                                 ("pi", "\\pi"),
                                 ("varpi", "\\varpi"),
                                 ("rho", "\\rho"),
                                 ("varrho", "\\varrho"),
                                 ("sigma", "\\sigma"),
                                 ("varsigma", "\\varsigma"),
                                 ("tau", "\\tau"),
                                 ("upsilon", "\\upsilon"),
                                 ("phi", "\\phi"),
                                 ("varphi", "\\varphi"),
                                 ("chi", "\\chi"),
                                 ("psi", "\\psi"),
                                 ("omega", "\\omega"),
                                 ("Alpha", "A"),
                                 ("Beta", "B"),
                                 ("Gamma", "\\Gamma"),
                                 ("Delta", "\\Delta"),
                                 ("Epsilon", "E"),
                                 ("Zeta", "Z"),
                                 ("Eta", "H"),
                                 ("Theta", "\\Theta"),
                                 ("Iota", "I"),
                                 ("Kappa", "K"),
                                 ("Lambda", "\\Lambda"),
                                 ("Mu", "M"),
                                 ("Nu", "N"),
                                 ("Xi", "\\Xi"),
                                 ("Omicron", "O"),
                                 ("Pi", "\\Pi"),
                                 ("Rho", "P"),
                                 ("Sigma", "\\Sigma"),
                                 ("Tau", "T"),
                                 ("Upsilon", "\\Upsilon"),
                                 ("Phi", "\\Phi"),
                                 ("Chi", "X"),
                                 ("Psi", "\\Psi"),
                                 ("Omega", "\\Omega"),
                                 ("hbar", "\\hbar"),
                                 ("ell", "\\ell"),
                                 ("nabla", "\\nabla"),
                                 ("partial", "\\partial")];

/// Accents written as a suffix of the name, longest first so `ddot` wins over `dot`.
const ACCENTS: &[(&str, &str)] = &[("ddot", "\\ddot"),
                                   ("dot", "\\dot"),
                                   ("hat", "\\hat"),
                                   ("bar", "\\bar"),
                                   ("vec", "\\vec"),
                                   ("tilde", "\\tilde")];

fn greek(name: &str) -> Option<&'static str> {
    GREEK.iter().find(|(n, _)| *n == name).map(|(_, l)| *l)
}

/// Escapes characters LaTeX treats specially in text.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\backslash "),
            '{' | '}' | '#' | '$' | '%' | '&' | '_' => {
                out.push('\\');
                out.push(c);
            }
            '^' => out.push_str("\\hat{}"),
            '~' => out.push_str("\\sim "),
            _ => out.push(c),
        }
    }
    out
}

/// One part of a name (no underscores): a Greek letter, a single character, digits, an accented
/// name, or several letters, set upright when `upright` (subscripts) and italic otherwise.
fn part(text: &str, upright: bool) -> String {
    if let Some(letter) = greek(text) {
        return letter.to_string();
    }
    if text.chars().count() == 1 || text.chars().all(|c| c.is_ascii_digit()) {
        return escape(text);
    }
    for (suffix, accent) in ACCENTS {
        if let Some(base) = text.strip_suffix(suffix) {
            if !base.is_empty() {
                return format!("{}{{{}}}", accent, part(base, upright));
            }
        }
    }
    // A letter followed by digits: `x1` → x_{1}.
    let letters: String = text.chars().take_while(|c| c.is_alphabetic()).collect();
    let rest = &text[letters.len()..];
    if !letters.is_empty() && !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
        return format!("{}_{{{}}}", part(&letters, upright), rest);
    }
    if upright {
        format!("\\mathrm{{{}}}", escape(text))
    } else {
        format!("\\mathit{{{}}}", escape(text))
    }
}

/// A symbol's name as LaTeX. Underscores start subscripts: `x_1`, `v_max`, `T_i_j` →
/// $T_{i,j}$.
pub fn symbol_latex(name: &str) -> String {
    let mut parts = name.split('_').filter(|p| !p.is_empty());
    let Some(head) = parts.next() else {
        return escape(name);
    };
    let subscripts: Vec<String> = parts.map(|p| part(p, p.chars().count() > 1 && greek(p).is_none())).collect();
    let head = part(head, false);
    if subscripts.is_empty() {
        head
    } else {
        format!("{}_{{{}}}", head, subscripts.join(","))
    }
}

/// A function's name: `\operatorname{name}` unless it's a single letter or Greek.
pub fn function_name_latex(name: &str) -> String {
    if let Some(letter) = greek(name) {
        return letter.to_string();
    }
    if name.chars().count() == 1 {
        return escape(name);
    }
    if name.contains('_') {
        return symbol_latex(name);
    }
    format!("\\operatorname{{{}}}", escape(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(symbol_latex("x"), "x");
        assert_eq!(symbol_latex("theta"), "\\theta");
        assert_eq!(symbol_latex("Omega"), "\\Omega");
        assert_eq!(symbol_latex("x1"), "x_{1}");
        assert_eq!(symbol_latex("theta_0"), "\\theta_{0}");
        assert_eq!(symbol_latex("v_max"), "v_{\\mathrm{max}}");
        assert_eq!(symbol_latex("T_i_j"), "T_{i,j}");
        assert_eq!(symbol_latex("xdot"), "\\dot{x}");
        assert_eq!(symbol_latex("thetaddot"), "\\ddot{\\theta}");
        assert_eq!(symbol_latex("phat"), "\\hat{p}");
        assert_eq!(symbol_latex("velocity"), "\\mathit{velocity}");
        assert_eq!(symbol_latex("hbar"), "\\hbar");
        assert_eq!(symbol_latex("dot"), "\\mathit{dot}");
        assert_eq!(function_name_latex("f"), "f");
        assert_eq!(function_name_latex("psi"), "\\psi");
        assert_eq!(function_name_latex("energy"), "\\operatorname{energy}");
    }
}
