//! Python, NumPy and Rust code from expressions, for taking a result out of a note.

use std::{collections::BTreeSet, fmt};

use symplex::prelude::SymplexError;

use crate::{
    error::{MathError, MathResult},
    expr::Expr,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeLanguage {
    Python,
    Rust,
}

impl CodeLanguage {
    /// The language's name after the backticks of a code block.
    pub fn fence(self) -> &'static str {
        match self {
            CodeLanguage::Python => "python",
            CodeLanguage::Rust => "rust",
        }
    }

    fn name(self) -> &'static str {
        match self {
            CodeLanguage::Python => "Python",
            CodeLanguage::Rust => "Rust",
        }
    }

    /// Names that can't be used for a symbol or a function: keywords, and what the generated code
    /// itself refers to.
    fn reserved(self) -> &'static [&'static str] {
        match self {
            CodeLanguage::Python => &["False", "None", "True", "and", "as", "assert", "async", "await", "break", "class",
                                      "continue", "def", "del", "elif", "else", "except", "finally", "for", "from",
                                      "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass",
                                      "raise", "return", "try", "while", "with", "yield", "math", "numpy", "abs", "min",
                                      "max"],
            CodeLanguage::Rust => &["as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
                                    "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
                                    "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
                                    "trait", "true", "type", "unsafe", "use", "where", "while", "abstract", "become",
                                    "box", "do", "final", "gen", "macro", "override", "priv", "typeof", "unsized",
                                    "virtual", "yield", "try", "f64", "symplex_rt"],
        }
    }
}

/// Code written from an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Code {
    pub language: CodeLanguage,
    pub source: String,
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.source)
    }
}

/// Above a function written with `math` because NumPy couldn't express it.
const FALLBACK_COMMENT: &str = "# NumPy has no version of a function used here, so this takes one number at a time.";

/// How Python code calls mathematical functions.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PythonLibrary {
    Math,
    NumPy,
}

impl Expr {
    /// A Python expression that uses the `math` module: `math.sin(x)`.
    pub fn to_python(&self) -> MathResult<Code> {
        self.python_expression(PythonLibrary::Math)
    }

    /// A Python expression that uses NumPy, so it works on whole arrays: `numpy.sin(x)`. Written
    /// with `math` instead if NumPy lacks a function, like `gamma`.
    pub fn to_numpy(&self) -> MathResult<Code> {
        self.python_expression(PythonLibrary::NumPy)
    }

    /// A Python function of `args`, in order, with the import it needs.
    pub fn to_python_fn(&self, name: &str, args: &[String]) -> MathResult<Code> {
        self.python_function(name, args, PythonLibrary::Math)
    }

    /// Like [`to_python_fn`](Self::to_python_fn) with NumPy, falling back as
    /// [`to_numpy`](Self::to_numpy) does.
    pub fn to_numpy_fn(&self, name: &str, args: &[String]) -> MathResult<Code> {
        self.python_function(name, args, PythonLibrary::NumPy)
    }

    /// A Rust function of `args`, in order, that takes and returns `f64`s.
    pub fn to_rust_fn(&self, name: &str, args: &[String]) -> MathResult<Code> {
        let language = CodeLanguage::Rust;
        self.check_function(name, args, language)?;
        let source = self.function_source(args, |e, args| e.0.to_rust_fn(name, args))
                         .map_err(|e| MathError::from_symplex(write_operation(self, language), e))?;
        Ok(Code { language, source })
    }

    fn python_expression(&self, library: PythonLibrary) -> MathResult<Code> {
        let language = CodeLanguage::Python;
        for symbol in self.symbol_names() {
            check_name(&symbol, "the symbol", language)?;
        }
        let written = match library {
            PythonLibrary::Math => self.0.to_python(),
            PythonLibrary::NumPy => match self.0.to_numpy() {
                Err(SymplexError::NotImplemented(_)) => self.0.to_python(),
                other => other,
            },
        };
        written.map(|source| Code { language, source })
               .map_err(|e| MathError::from_symplex(write_operation(self, language), e))
    }

    fn python_function(&self, name: &str, args: &[String], library: PythonLibrary) -> MathResult<Code> {
        let language = CodeLanguage::Python;
        self.check_function(name, args, language)?;
        let with_math = || self.function_source(args, |e, args| e.0.to_python_fn(name, args));
        let (written, fell_back) = match library {
            PythonLibrary::Math => (with_math(), false),
            PythonLibrary::NumPy => match self.function_source(args, |e, args| e.0.to_numpy_fn(name, args)) {
                Err(SymplexError::NotImplemented(_)) => (with_math(), true),
                other => (other, false),
            },
        };
        let definition = written.map_err(|e| MathError::from_symplex(write_operation(self, language), e))?;
        let mut source = String::new();
        for module in ["math", "numpy"] {
            if definition.contains(&format!("{module}.")) {
                source += &format!("import {module}\n");
            }
        }
        if !source.is_empty() {
            source += "\n\n";
        }
        if fell_back {
            source += FALLBACK_COMMENT;
            source.push('\n');
        }
        source += &definition;
        Ok(Code { language, source })
    }

    fn symbol_names(&self) -> Vec<String> {
        self.free_symbols().iter().map(Expr::to_string).collect()
    }

    fn check_function(&self, name: &str, args: &[String], language: CodeLanguage) -> MathResult<()> {
        check_name(name, "the function name", language)?;
        let mut seen = BTreeSet::new();
        for arg in args {
            check_name(arg, "the symbol", language)?;
            if !seen.insert(arg) {
                return Err(MathError::new(write_operation(self, language), format!("the argument `{arg}` is listed twice")));
            }
        }
        let missing: Vec<String> = self.symbol_names().into_iter().filter(|s| !args.contains(s)).collect();
        if missing.is_empty() {
            return Ok(());
        }
        let all: Vec<String> = args.iter().chain(&missing).map(|a| format!("\"{a}\"")).collect();
        Err(MathError::new(write_operation(self, language), format!("{} also depends on {}", self, missing.join(", ")))
            .with_hint(format!("list every symbol, like `[{}]`, or substitute values first", all.join(", "))))
    }

    /// Runs one of symplex's function writers.
    ///
    /// It keeps repeated parts in `t0`, `t1`, …, which would overwrite an argument of that name. If
    /// there is one, the parts are called `part0`, `part1`, … instead.
    fn function_source(&self,
                       args: &[String],
                       write: impl Fn(&Expr, &[&str]) -> Result<String, SymplexError>)
                       -> Result<String, SymplexError> {
        const HELD: &str = "cdrm_held_";
        if !args.iter().any(|a| is_temporary(a)) {
            return write(self, &args.iter().map(String::as_str).collect::<Vec<&str>>());
        }
        let ctx = self.context();
        let held: Vec<String> = args.iter().map(|a| if is_temporary(a) { format!("{HELD}{a}") } else { a.clone() }).collect();
        let mut renamed = self.clone();
        for (arg, held) in args.iter().zip(&held).filter(|(arg, held)| arg != held) {
            renamed = Expr(renamed.0.subs(&ctx.symbol(arg), &ctx.symbol(held)));
        }
        let source = write(&renamed, &held.iter().map(String::as_str).collect::<Vec<&str>>())?;
        let taken: BTreeSet<&str> = args.iter().map(String::as_str).collect();
        let mut prefix = String::from("part");
        while taken.iter().any(|a| a.starts_with(&prefix)) {
            prefix.push('_');
        }
        Ok(replace_words(&source, |word| {
               if is_temporary(word) {
                   Some(format!("{prefix}{}", &word[1..]))
               } else {
                   word.strip_prefix(HELD).map(str::to_string)
               }
           }))
    }
}

fn write_operation(e: &Expr, language: CodeLanguage) -> String {
    format!("write {} as {}", e, language.name())
}

/// `t0`, `t1`, …: how symplex names the parts of a function it computes once.
fn is_temporary(name: &str) -> bool {
    name.strip_prefix('t').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Replaces whole words (names and numbers with their suffixes, like `3_f64`).
fn replace_words(source: &str, replacement: impl Fn(&str) -> Option<String>) -> String {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while !rest.is_empty() {
        let end = rest.find(|c: char| !is_word(c)).unwrap_or(rest.len());
        let (word, after) = rest.split_at(end);
        match replacement(word) {
            Some(new) => out += &new,
            None => out += word,
        }
        let next = after.find(is_word).unwrap_or(after.len());
        out += &after[..next];
        rest = &after[next..];
    }
    out
}

/// Fails unless `name` can be a name in `language`.
fn check_name(name: &str, what: &str, language: CodeLanguage) -> MathResult<()> {
    let operation = || format!("use `{}` in {} code", name, language.name());
    if language.reserved().contains(&name) {
        let error = MathError::new(operation(), format!("{} means something else in {}", name, language.name()));
        let short: String = name.chars().take(3).collect();
        let other = if short == name { format!("{name}_1") } else { short };
        return Err(if what == "the symbol" {
                       error.with_hint(format!("rename it first, like `e.subs(\"{name}\", sym(\"{other}\"))`"))
                   } else {
                       error.with_hint(format!("choose another name, like `{other}`"))
                   });
    }
    let starts_well = name.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_');
    if starts_well && name != "_" && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Ok(());
    }
    let mut suggestion: String = name.trim().chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
    if !suggestion.chars().next().is_some_and(char::is_alphabetic) {
        suggestion.insert_str(0, "f_");
    }
    Err(MathError::new(operation(), format!("{what} can only have letters, digits and `_`, and can't start with a digit"))
        .with_hint(format!("try `{suggestion}`")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_whole_words_only() {
        let new = replace_words("t0 = 3_f64.t0x(t0)", |w| (w == "t0").then(|| String::from("a")));
        assert_eq!(new, "a = 3_f64.t0x(a)");
    }

    #[test]
    fn knows_temporaries() {
        assert!(is_temporary("t0") && is_temporary("t12"));
        assert!(!is_temporary("t") && !is_temporary("t_0") && !is_temporary("theta0"));
    }
}
