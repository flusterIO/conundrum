//! [`Expr`]: a symbolic expression, wrapping symplex's.

use std::fmt;

use symplex::prelude::{CompiledFn, Context, Ex};

use crate::{
    error::{MathError, MathResult},
    latex::tree_to_latex,
};

/// A symbolic expression.
///
/// Cheap to clone. Expressions built from one another share symplex's [`Context`] (the arena
/// their nodes live in), which every operation takes from its operands.
#[derive(Clone)]
pub struct Expr(pub Ex);

/// Functions of one argument that `Expr::apply` (and Rhai's `sin(e)`, …) accept, with symplex's
/// name for each.
pub const FUNCTIONS: &[&str] = &["sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "asinh",
                                 "acosh", "atanh", "exp", "ln", "log", "sqrt", "abs", "sign", "floor",
                                 "ceiling", "gamma", "erf", "erfc"];

impl Expr {
    // MARK: Building

    /// Parses an expression: `x^2 + sin(x)`, `2x + 1` (implicit multiplication), `pi`, `e`.
    pub fn parse(ctx: &Context, source: &str) -> MathResult<Expr> {
        let source = source.trim();
        if source.is_empty() {
            return Err(MathError::new("parse an expression", "the expression is empty"));
        }
        match ctx.parse(source) {
            Ok(e) => Ok(Expr(e)),
            // Accept implicit multiplication (`2x`, `x y`) when the strict form fails.
            Err(strict) => ctx.parse_implicit(source)
                              .map(Expr)
                              .map_err(|_| parse_error(source, strict)),
        }
    }

    /// A symbol: `x`, `theta`, `v_max`.
    pub fn symbol(ctx: &Context, name: &str) -> MathResult<Expr> {
        let name = name.trim();
        ctx.try_symbol(name).map(Expr).map_err(|e| {
                                           MathError::from_symplex(format!("make the symbol `{}`", name), e)
                                               .with_hint("symbol names are letters, digits and `_`, starting with a letter")
                                       })
    }

    pub fn int(ctx: &Context, n: i64) -> Expr {
        Expr(ctx.int(n))
    }

    /// A float, as the exact rational symplex stores it.
    pub fn float(ctx: &Context, v: f64) -> MathResult<Expr> {
        if !v.is_finite() {
            return Err(MathError::new("use a number in an expression", format!("{} isn't a finite number", v)));
        }
        ctx.from_f64(v).map(Expr).map_err(|e| MathError::from_symplex(format!("use {} in an expression", v), e))
    }

    /// The exact fraction `p/q`, in lowest terms.
    pub fn rational(ctx: &Context, p: i64, q: i64) -> MathResult<Expr> {
        if q == 0 {
            return Err(MathError::new(format!("make the fraction {}/0", p), "the denominator is zero"));
        }
        Ok(Expr(ctx.rational(p, q)))
    }

    /// The exact value of a number as it's written: `0.1` is 1/10. Also reads `1/3` and `-2.5e-3`.
    pub fn rational_from_decimal(ctx: &Context, text: &str) -> MathResult<Expr> {
        let operation = || format!("make a fraction from `{}`", text);
        let read = |part: &str| {
            decimal_parts(part).ok_or_else(|| {
                                   MathError::new(operation(), "it isn't a number, or has too many digits")
                                       .with_hint("write it like `rational(\"0.25\")`, `rational(\"1/3\")` or `rational(1, 3)`")
                               })
        };
        match text.split_once('/') {
            None => {
                let (p, q) = read(text)?;
                Expr::rational(ctx, p, q)
            }
            Some((top, bottom)) => {
                let ((p, q), (r, s)) = (read(top)?, read(bottom)?);
                if r == 0 {
                    return Err(MathError::new(operation(), "the denominator is zero"));
                }
                Expr::rational(ctx, p, q)?.div(&Expr::rational(ctx, r, s)?)
            }
        }
    }

    /// The context this expression's nodes live in.
    pub fn context(&self) -> Context {
        self.0.context()
    }

    // MARK: Arithmetic

    pub fn add(&self, other: &Expr) -> Expr {
        Expr(&self.0 + &other.0)
    }

    pub fn sub(&self, other: &Expr) -> Expr {
        Expr(&self.0 - &other.0)
    }

    pub fn mul(&self, other: &Expr) -> Expr {
        Expr(&self.0 * &other.0)
    }

    pub fn div(&self, other: &Expr) -> MathResult<Expr> {
        if other.0.as_i64() == Some(0) {
            return Err(MathError::new(format!("divide {} by zero", self), "division by zero"));
        }
        Ok(Expr(&self.0 / &other.0))
    }

    pub fn neg(&self) -> Expr {
        Expr(-self.0.clone())
    }

    pub fn pow(&self, exponent: &Expr) -> Expr {
        Expr(self.0.pow(&exponent.0))
    }

    /// A function of this expression by name (`sin`, `exp`, …, see [`FUNCTIONS`]).
    pub fn apply(&self, function: &str) -> MathResult<Expr> {
        self.context()
            .apply(function, &[self.0.clone()])
            .map(Expr)
            .map_err(|e| MathError::from_symplex(format!("apply `{}` to {}", function, self), e))
    }

    // MARK: Calculus

    /// The derivative with respect to `var`.
    pub fn diff(&self, var: &Expr) -> MathResult<Expr> {
        expect_symbol(var, "differentiate")?;
        Ok(Expr(self.0.diff(&var.0)))
    }

    /// The `n`th derivative with respect to `var`.
    pub fn diff_n(&self, var: &Expr, n: usize) -> MathResult<Expr> {
        expect_symbol(var, "differentiate")?;
        Ok(Expr(self.0.diff_n(&var.0, n)))
    }

    /// The indefinite integral. Integrands symplex can't integrate stay as an unevaluated integral.
    pub fn integrate(&self, var: &Expr) -> MathResult<Expr> {
        expect_symbol(var, "integrate")?;
        Ok(Expr(self.0.integrate(&var.0)))
    }

    /// The definite integral from `lower` to `upper` (which may be infinite).
    pub fn integrate_definite(&self, var: &Expr, lower: &Expr, upper: &Expr) -> MathResult<Expr> {
        expect_symbol(var, "integrate")?;
        Ok(Expr(self.0.integrate_definite(&var.0, &lower.0, &upper.0)))
    }

    /// The limit as `var` approaches `point`.
    pub fn limit(&self, var: &Expr, point: &Expr) -> MathResult<Expr> {
        expect_symbol(var, "take a limit")?;
        Ok(Expr(self.0.limit(&var.0, &point.0)))
    }

    /// The series (Taylor, or more general asymptotic) expansion about `point`, keeping terms with
    /// exponents below `order`.
    pub fn series(&self, var: &Expr, point: &Expr, order: u32) -> MathResult<Expr> {
        expect_symbol(var, "expand as a series")?;
        if order == 0 {
            return Err(MathError::new("expand as a series", "the order must be at least 1")
                       .with_hint("`taylor(x, 0, 4)` keeps the terms up to x^3"));
        }
        Ok(Expr(self.0.series(&var.0, &point.0, order)))
    }

    // MARK: Algebra

    /// The values of `var` that make this expression zero.
    pub fn solve(&self, var: &Expr) -> MathResult<Vec<Expr>> {
        expect_symbol(var, "solve")?;
        self.0
            .solve(&var.0)
            .map(|roots| roots.into_iter().map(Expr).collect())
            .map_err(|e| MathError::from_symplex(format!("solve {} = 0 for {}", self, var), e))
    }

    pub fn simplify(&self) -> Expr {
        Expr(self.0.simplify())
    }

    pub fn expand(&self) -> Expr {
        Expr(self.0.expand())
    }

    /// Factors over the integers, in every variable.
    pub fn factor(&self) -> Expr {
        Expr(self.0.factor_all())
    }

    /// Factors as a polynomial in `var`.
    pub fn factor_in(&self, var: &Expr) -> MathResult<Expr> {
        expect_symbol(var, "factor")?;
        Ok(Expr(self.0.factor(&var.0)))
    }

    pub fn collect(&self, var: &Expr) -> MathResult<Expr> {
        expect_symbol(var, "collect terms")?;
        Ok(Expr(self.0.collect(&var.0)))
    }

    pub fn cancel(&self, var: &Expr) -> MathResult<Expr> {
        expect_symbol(var, "cancel common factors")?;
        Ok(Expr(self.0.cancel(&var.0)))
    }

    pub fn together(&self) -> Expr {
        Expr(self.0.together())
    }

    /// The top of the expression written as one fraction.
    pub fn numerator(&self) -> Expr {
        Expr(self.0.as_numer_denom().0)
    }

    /// The bottom of the expression written as one fraction. 1 if there isn't one.
    pub fn denominator(&self) -> Expr {
        Expr(self.0.as_numer_denom().1)
    }

    /// `var` replaced with `value` everywhere.
    pub fn subs(&self, var: &Expr, value: &Expr) -> Expr {
        Expr(self.0.subs(&var.0, &value.0))
    }

    /// The symbols in the expression, sorted by name.
    pub fn free_symbols(&self) -> Vec<Expr> {
        let mut symbols: Vec<Expr> = self.0.free_symbols().into_iter().map(Expr).collect();
        symbols.sort_by_key(|s| s.to_string());
        symbols
    }

    // MARK: Numbers

    /// The value as a float. Fails if a symbol has no value.
    pub fn value(&self) -> MathResult<f64> {
        self.0.eval_f64().map_err(|e| MathError::from_symplex(format!("evaluate {}", self), e))
    }

    /// The value with symbols given values.
    pub fn value_with(&self, values: &[(Expr, f64)]) -> MathResult<f64> {
        let ctx = self.context();
        let mut e = self.clone();
        for (var, v) in values {
            e = e.subs(var, &Expr::float(&ctx, *v)?);
        }
        e.value()
    }

    /// A fast numeric function of the given variables, in order.
    pub fn lambdify(&self, vars: &[String]) -> MathResult<NumericFn> {
        let names: Vec<&str> = vars.iter().map(String::as_str).collect();
        let missing: Vec<String> = self.free_symbols()
                                       .iter()
                                       .map(Expr::to_string)
                                       .filter(|s| !vars.contains(s))
                                       .collect();
        if !missing.is_empty() {
            return Err(MathError::new(format!("make a numeric function of {}", vars.join(", ")),
                                      format!("{} also depends on {}", self, missing.join(", ")))
                       .with_hint(format!("list every variable, e.g. `lambdify([{}])`, or substitute values first",
                                          vars.iter()
                                              .chain(missing.iter())
                                              .map(|v| format!("\"{}\"", v))
                                              .collect::<Vec<String>>()
                                              .join(", "))));
        }
        self.0
            .compile(&names)
            .map(|f| NumericFn { f,
                                 vars: vars.to_vec(),
                                 source: self.clone() })
            .map_err(|e| MathError::from_symplex(format!("make a numeric function of {}", vars.join(", ")), e))
    }

    // MARK: Output

    /// LaTeX for the expression (no `$` delimiters), in the form Conundrum renders.
    pub fn latex(&self) -> String {
        let tree = serde_json::to_value(self.0.to_tree()).unwrap_or(serde_json::Value::Null);
        tree_to_latex(&tree)
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Debug for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Expr({})", self.0)
    }
}

impl PartialEq for Expr {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

/// A numeric function made from an expression with [`Expr::lambdify`].
#[derive(Clone)]
pub struct NumericFn {
    f: CompiledFn,
    vars: Vec<String>,
    /// What it was made from.
    source: Expr,
}

impl NumericFn {
    pub fn vars(&self) -> &[String] {
        &self.vars
    }

    pub fn arity(&self) -> usize {
        self.vars.len()
    }

    /// LaTeX for the expression the function computes.
    pub fn latex(&self) -> String {
        self.source.latex()
    }

    fn operation(&self) -> String {
        if self.vars.is_empty() {
            String::from("evaluate a constant function")
        } else {
            format!("evaluate a function of {}", self.vars.join(", "))
        }
    }

    /// The value at `args` (one per variable).
    pub fn call(&self, args: &[f64]) -> MathResult<f64> {
        if args.len() != self.vars.len() {
            return Err(MathError::new(self.operation(),
                                      format!("it takes {} value(s), but got {}", self.vars.len(), args.len()))
                       .with_hint("pass one value per variable, in the order given to `lambdify`"));
        }
        self.f
            .try_call(args)
            .map_err(|e| MathError::from_symplex(self.operation(), e))
    }

    /// The values at many points: one array per variable, all the same length.
    pub fn call_many(&self, columns: &[Vec<f64>]) -> MathResult<Vec<f64>> {
        let op = || self.operation();
        if columns.len() != self.vars.len() {
            return Err(MathError::new(op(), format!("it takes {} input(s), but got {}", self.vars.len(), columns.len())));
        }
        let n = columns.first().map(Vec::len).unwrap_or(0);
        if columns.iter().any(|c| c.len() != n) {
            return Err(MathError::new(op(), "the input arrays have different lengths"));
        }
        let mut args = vec![0.0; columns.len()];
        Ok((0..n).map(|i| {
                     for (a, column) in args.iter_mut().zip(columns) {
                         *a = column[i];
                     }
                     // A point where the function is undefined is NaN, like the rest of the plots.
                     self.f.call(&args)
                 })
                 .collect())
    }
}

impl fmt::Debug for NumericFn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NumericFn({})", self.vars.join(", "))
    }
}

/// A decimal as an integer over a power of ten. `None` if it isn't one, or doesn't fit.
fn decimal_parts(text: &str) -> Option<(i64, i64)> {
    let text = text.trim();
    let (number, exponent) = match text.split_once(['e', 'E']) {
        Some((number, exponent)) => (number, exponent.parse::<i32>().ok()?),
        None => (text, 0),
    };
    let (sign, digits) = match number.strip_prefix('-') {
        Some(digits) => ("-", digits),
        None => ("", number.strip_prefix('+').unwrap_or(number)),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let all = format!("{whole}{fraction}");
    if all.is_empty() || !all.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let value: i64 = format!("{sign}{all}").parse().ok()?;
    let power = exponent.checked_sub(i32::try_from(fraction.len()).ok()?)?;
    let scale = 10_i64.checked_pow(power.unsigned_abs())?;
    if power < 0 { Some((value, scale)) } else { Some((value.checked_mul(scale)?, 1)) }
}

/// Calculus operations need a symbol to work in.
fn expect_symbol(var: &Expr, operation: &str) -> MathResult<()> {
    if var.0.expr_type() == symplex::prelude::ExprType::Symbol {
        Ok(())
    } else {
        Err(MathError::new(format!("{} with respect to {}", operation, var), format!("{} isn't a symbol", var))
            .with_hint("pass a symbol, like `sym(\"x\")` or just \"x\""))
    }
}

/// A parse error, with hints for the usual mistakes.
fn parse_error(source: &str, error: symplex::prelude::SymplexError) -> MathError {
    let mut e = MathError::from_symplex(format!("parse `{}`", source), error);
    let opens = source.matches(['(', '[']).count();
    let closes = source.matches([')', ']']).count();
    e.hint = if opens != closes {
        Some(format!("the parentheses don't match ({} opening, {} closing)", opens, closes))
    } else if source.contains("**") {
        Some(String::from("write powers with `^`, e.g. `x^2`"))
    } else if source.contains('=') {
        Some(String::from("an expression can't contain `=`; to solve `a = b`, solve `a - b`, as in `(a - b).solve(x)`"))
    } else if source.chars().any(|c| matches!(c, '\\' | '{' | '}')) {
        Some(String::from("write the expression in plain math syntax (`sqrt(x)/2`), not LaTeX"))
    } else {
        e.hint
    };
    e
}
