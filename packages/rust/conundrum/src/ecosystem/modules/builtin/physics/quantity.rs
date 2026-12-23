//! What physics formulas calculate with: a number, a list of them or a symbolic expression.

use std::ops::{Add, Div, Mul, Neg, Sub};

use cdrm_math::Expr;
use rhai::{Array, Dynamic, EvalAltResult, Map, Position};

use crate::parsers::conundrum::rhai::{physical_constants::find, rhai_value_format::format_float};

type Outcome<T> = Result<T, Box<EvalAltResult>>;

fn fail<T>(message: impl Into<String>) -> Outcome<T> {
    Err(Box::new(EvalAltResult::ErrorRuntime(Dynamic::from(message.into()), Position::NONE)))
}

pub(super) fn constant(name: &str) -> f64 {
    find(name).map_or(f64::NAN, |c| c.value)
}

/// What an input's values must be. Symbols could be anything, so they aren't checked.
#[derive(Clone, Copy, Debug)]
pub(super) enum Limit {
    Any,
    Positive,
    NotNegative,
    /// Slower than light, in either direction.
    BelowLight,
    /// As fast as light at most, in either direction.
    UpToLight,
    AtLeastOne,
    /// How stretched an orbit that closes is.
    Eccentricity,
}

impl Limit {
    /// What `value` should have been, if it isn't allowed.
    fn problem(self, value: f64) -> Option<String> {
        let c = constant("c");
        let (allowed, needed) = match self {
            Self::Any => (true, ""),
            Self::Positive => (value > 0.0, "above 0"),
            Self::NotNegative => (value >= 0.0, "0 or more"),
            Self::BelowLight => (value.abs() < c, "slower than light, 299792458 m/s"),
            Self::UpToLight => (value.abs() <= c, "at most the speed of light, 299792458 m/s"),
            Self::AtLeastOne => (value >= 1.0, "1 or more"),
            Self::Eccentricity => ((0.0..1.0).contains(&value), "from 0 up to, but not including, 1"),
        };
        if !value.is_finite() {
            return Some("an ordinary number".to_string());
        }
        (!allowed).then(|| needed.to_string())
    }
}

#[derive(Clone, Debug)]
pub(super) enum Quantity {
    Number(f64),
    /// With gaps where a table's column has them.
    List(Vec<Option<f64>>),
    Symbol(Expr),
    /// What went wrong on the way. Everything calculated from it fails the same way, so formulas can
    /// be written as formulas.
    Failed(String),
}

use Quantity::{Failed, List, Number, Symbol};

impl Quantity {
    pub fn read(name: &str, value: &Dynamic, limit: Limit) -> Outcome<Quantity> {
        let number = |v: &Dynamic| v.as_float().ok().or_else(|| v.as_int().ok().map(|i| i as f64));
        let quantity = if let Some(n) = number(value) {
            Number(n)
        } else if let Some(e) = value.read_lock::<Expr>() {
            return Ok(Symbol(e.clone()));
        } else if let Some(list) = value.read_lock::<Array>() {
            let mut numbers = Vec::with_capacity(list.len());
            for item in list.iter() {
                match number(item) {
                    Some(n) => numbers.push(Some(n)),
                    None if item.is_unit() => numbers.push(None),
                    None => return fail(format!("`{}` is a list, so it needs numbers, but it has {}.", name, item.type_name())),
                }
            }
            List(numbers)
        } else {
            match column(value) {
                Some(numbers) => List(numbers.or_else(fail)?),
                None => return fail(format!("`{}` needs a number, a list of numbers or a symbol, not {}.", name, value.type_name())),
            }
        };
        let problem = |n: &f64| limit.problem(*n).map(|needed| format!("`{}` must be {}, not {}.", name, needed, format_float(*n)));
        let found = match &quantity {
            Number(n) => problem(n),
            List(list) => list.iter().flatten().find_map(problem),
            _ => None,
        };
        found.map_or(Ok(quantity), fail)
    }

    fn combine(&self, other: &Quantity, numbers: impl Fn(f64, f64) -> f64, symbols: impl Fn(&Expr, &Expr) -> cdrm_math::MathResult<Expr>) -> Quantity {
        let symbol = |r: cdrm_math::MathResult<Expr>| r.map_or_else(|e| Failed(e.to_string()), Symbol);
        match (self, other) {
            (Failed(problem), _) | (_, Failed(problem)) => Failed(problem.clone()),
            (Number(a), Number(b)) => Number(numbers(*a, *b)),
            (List(a), Number(b)) => List(a.iter().map(|a| a.map(|a| numbers(a, *b))).collect()),
            (Number(a), List(b)) => List(b.iter().map(|b| b.map(|b| numbers(*a, b))).collect()),
            (List(a), List(b)) if a.len() != b.len() => {
                Failed(format!("The lists need the same length, but one has {} values and another {}.", a.len(), b.len()))
            }
            (List(a), List(b)) => List(a.iter().zip(b).map(|(a, b)| Some(numbers((*a)?, (*b)?))).collect()),
            (Symbol(a), Symbol(b)) => symbol(symbols(a, b)),
            (Symbol(a), Number(b)) => symbol(Expr::float(&a.context(), *b).and_then(|b| symbols(a, &b))),
            (Number(a), Symbol(b)) => symbol(Expr::float(&b.context(), *a).and_then(|a| symbols(&a, b))),
            (Symbol(_), List(_)) | (List(_), Symbol(_)) => {
                Failed("A list and a symbol can't be used together. Use symbols alone, then `lambdify` the result to use it on lists.".to_string())
            }
        }
    }

    fn apply(&self, name: &str, numbers: impl Fn(f64) -> f64) -> Quantity {
        match self {
            Number(n) => Number(numbers(*n)),
            List(list) => List(list.iter().map(|n| n.map(&numbers)).collect()),
            Symbol(e) => e.apply(name).map_or_else(|e| Failed(e.to_string()), Symbol),
            Failed(problem) => Failed(problem.clone()),
        }
    }

    pub fn squared(&self) -> Quantity {
        self.to_power(2)
    }

    pub fn cubed(&self) -> Quantity {
        self.to_power(3)
    }

    fn to_power(&self, n: i32) -> Quantity {
        match self {
            Symbol(e) => Symbol(e.pow(&Expr::int(&e.context(), n.into()))),
            _ => self.apply("", |v| v.powi(n)),
        }
    }

    pub fn sqrt(&self) -> Quantity {
        self.apply("sqrt", f64::sqrt)
    }

    pub fn sin(&self) -> Quantity {
        self.apply("sin", f64::sin)
    }

    pub fn cos(&self) -> Quantity {
        self.apply("cos", f64::cos)
    }

    pub fn atanh(&self) -> Quantity {
        self.apply("atanh", f64::atanh)
    }

    /// This, if its numbers are all above `other`'s.
    pub fn only_above(&self, other: &Quantity, problem: &str) -> Quantity {
        let above = self.combine(other, |a, b| if a > b { 1.0 } else { 0.0 }, |a, _| Ok(a.clone()));
        match above {
            Failed(problem) => Failed(problem),
            Number(0.0) => Failed(problem.to_string()),
            List(list) if list.contains(&Some(0.0)) => Failed(problem.to_string()),
            _ => self.clone(),
        }
    }

    /// As a value for a script.
    fn finish(self, name: &str) -> Outcome<Dynamic> {
        match self {
            Number(n) if n.is_finite() => Ok(Dynamic::from_float(n)),
            Number(_) => fail(format!("`{}` has no answer for these values.", name)),
            List(list) => Ok(list.into_iter().map(|n| n.map_or(Dynamic::UNIT, Dynamic::from_float)).collect::<Array>().into()),
            Symbol(e) => Ok(Dynamic::from(e)),
            Failed(problem) => fail(problem),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn column(value: &Dynamic) -> Option<Result<Vec<Option<f64>>, String>> {
    value.read_lock::<crate::ecosystem::modules::builtin::table::TableColumn>().map(|column| column.numbers())
}

#[cfg(target_arch = "wasm32")]
fn column(_: &Dynamic) -> Option<Result<Vec<Option<f64>>, String>> {
    None
}

macro_rules! operator {
    ($trait:ident, $method:ident, $numbers:expr, $symbols:expr) => {
        operator!(@ $trait, $method, $numbers, $symbols, Quantity, Quantity, |a| a, |b| b);
        operator!(@ $trait, $method, $numbers, $symbols, Quantity, &Quantity, |a| a, |b| b);
        operator!(@ $trait, $method, $numbers, $symbols, &Quantity, Quantity, |a| a, |b| b);
        operator!(@ $trait, $method, $numbers, $symbols, &Quantity, &Quantity, |a| a, |b| b);
        operator!(@ $trait, $method, $numbers, $symbols, Quantity, f64, |a| a, |b| Number(b));
        operator!(@ $trait, $method, $numbers, $symbols, &Quantity, f64, |a| a, |b| Number(b));
        operator!(@ $trait, $method, $numbers, $symbols, f64, Quantity, |a| Number(a), |b| b);
        operator!(@ $trait, $method, $numbers, $symbols, f64, &Quantity, |a| Number(a), |b| b);
    };
    (@ $trait:ident, $method:ident, $numbers:expr, $symbols:expr, $left:ty, $right:ty, |$a:ident| $from_a:expr, |$b:ident| $from_b:expr) => {
        impl $trait<$right> for $left {
            type Output = Quantity;

            #[allow(clippy::needless_borrow)]
            fn $method(self, $b: $right) -> Quantity {
                let $a = self;
                let (left, right) = ($from_a, $from_b);
                Quantity::combine(&left, &right, $numbers, $symbols)
            }
        }
    };
}

operator!(Add, add, |a, b| a + b, |a, b| Ok(a.add(b)));
operator!(Sub, sub, |a, b| a - b, |a, b| Ok(a.sub(b)));
operator!(Mul, mul, |a, b| a * b, |a, b| Ok(a.mul(b)));
operator!(Div, div, |a, b| a / b, |a, b| a.div(b));

impl Neg for Quantity {
    type Output = Quantity;

    fn neg(self) -> Quantity {
        match self {
            Symbol(e) => Symbol(e.neg()),
            other => other.apply("", |n| -n),
        }
    }
}

/// The constants for a formula: numbers, or letters when any of its inputs is a symbol.
pub(super) struct Constants {
    symbol: Option<Expr>,
}

impl Constants {
    pub fn beside(inputs: &[&Quantity]) -> Constants {
        Constants { symbol: inputs.iter().find_map(|q| match q {
                        Symbol(e) => Some(e.clone()),
                        _ => None,
                    }) }
    }

    /// Whether the answer is for reading, not a number.
    pub fn symbolic(&self) -> bool {
        self.symbol.is_some()
    }

    fn get(&self, name: &str) -> Quantity {
        match &self.symbol {
            Some(e) => Expr::symbol(&e.context(), name).map_or_else(|e| Failed(e.to_string()), Symbol),
            None => Number(constant(name)),
        }
    }

    /// The speed of light.
    pub fn c(&self) -> Quantity {
        self.get("c")
    }

    /// The gravitational constant.
    pub fn big_g(&self) -> Quantity {
        self.get("G")
    }

    /// Gravity at the Earth's surface.
    pub fn g(&self) -> Quantity {
        self.get("g")
    }

    pub fn pi(&self) -> Quantity {
        match &self.symbol {
            Some(e) => Expr::parse(&e.context(), "pi").map_or_else(|e| Failed(e.to_string()), Symbol),
            None => Number(std::f64::consts::PI),
        }
    }
}

/// What a formula gives: one quantity, or several with names.
pub(super) enum Answer {
    One(Quantity),
    Several(Vec<(&'static str, Quantity)>),
}

impl From<Quantity> for Answer {
    fn from(quantity: Quantity) -> Self {
        Self::One(quantity)
    }
}

impl<const N: usize> From<[(&'static str, Quantity); N]> for Answer {
    fn from(quantities: [(&'static str, Quantity); N]) -> Self {
        Self::Several(quantities.into())
    }
}

impl Answer {
    pub fn finish(self, name: &str) -> Outcome<Dynamic> {
        match self {
            Self::One(quantity) => quantity.finish(name),
            Self::Several(quantities) => {
                let mut map = Map::new();
                for (key, quantity) in quantities {
                    map.insert(key.into(), quantity.finish(name)?);
                }
                Ok(map.into())
            }
        }
    }
}
