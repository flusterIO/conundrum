//! Errors with enough detail to fix the note: what was being done, what went wrong, and (where
//! there's a usual cause) a hint.

use std::fmt;

use symplex::prelude::SymplexError;

/// A failed symbolic operation.
///
/// `Display` gives a complete, readable message (`operation: message` and a hint line), which is
/// what Rhai shows. The fields are public for tools that show errors in their own UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MathError {
    /// What was being done, e.g. "parse `x^^2`" or "solve for x".
    pub operation: String,
    /// What went wrong.
    pub message: String,
    /// How it's usually fixed, if there's a common cause.
    pub hint: Option<String>,
}

impl MathError {
    pub fn new(operation: impl Into<String>, message: impl Into<String>) -> Self {
        MathError { operation: operation.into(),
                    message: message.into(),
                    hint: None }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// An error from symplex, with a hint for the causes users run into.
    pub fn from_symplex(operation: impl Into<String>, error: SymplexError) -> Self {
        let message = error.to_string();
        let hint = match &error {
            SymplexError::FreeSymbol { name } => Some(format!("give `{name}` a value first, e.g. \
                                                               `e.subs(\"{name}\", 2)` or `e.value(#{{ {name}: 2.0 }})`")),
            SymplexError::NoSolution { .. } => {
                Some(String::from("`solve` finds the values that make the expression equal zero; \
                                   for `a = b`, solve `a - b`"))
            }
            SymplexError::InfiniteSolutions { .. } => {
                Some(String::from("the expression is zero for every value of the variable (an identity)"))
            }
            SymplexError::NotImplemented(_) => {
                Some(String::from("symplex doesn't support this yet; try rewriting the expression \
                                   (e.g. `expand()` or `simplify()` first)"))
            }
            SymplexError::Divergent { .. } => Some(String::from("the result is infinite or doesn't converge")),
            SymplexError::BudgetExhausted { .. } | SymplexError::ExpressionSwell { .. } => {
                Some(String::from("the computation grew too large; try `simplify()` or splitting the \
                                   problem into smaller steps"))
            }
            _ => None,
        };
        MathError { operation: operation.into(),
                    message,
                    hint }
    }
}

impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Couldn't {}: {}", self.operation, self.message)?;
        if let Some(hint) = &self.hint {
            write!(f, "\nHint: {}", hint)?;
        }
        Ok(())
    }
}

impl std::error::Error for MathError {}

pub type MathResult<T> = Result<T, MathError>;
