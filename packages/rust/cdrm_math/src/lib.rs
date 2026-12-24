//! # cdrm_math
//!
//! Symbolic math for [Rhai](https://rhai.rs), built on [symplex](https://crates.io/crates/symplex):
//! parse and build expressions, differentiate, integrate, take limits and Taylor series, solve,
//! simplify and factor, print LaTeX, and turn results into fast numeric functions.
//!
//! ```rhai
//! let x = sym("x");
//! let f = x ** 2 * sin(x);
//! let df = f.diff(x);               // 2 x sin(x) + x^2 cos(x)
//! df.latex()                        // "x^{2} \cos\left(x\right) + 2 x \sin\left(x\right)"
//! f.taylor(x, 0, 6)                 // x^3 - x^5/6 + O(x^6)
//! (x ** 2 - 4).solve(x)             // [-2, 2]
//! let g = df.lambdify();            // a numeric function of x
//! g.at([0.0, 0.5, 1.0])             // evaluated at each point
//! df.to_numpy_fn("slope")           // the same as a Python function
//! ```
//!
//! Errors are descriptive Rhai runtime errors (see [`MathError`]).
//!
//! The [`latex`] module works on its own: it prints symplex's serialized expression tree.

pub mod code;
pub mod error;
pub mod expr;
pub mod latex;
pub mod rhai_api;

pub use code::{Code, CodeLanguage};
pub use error::{MathError, MathResult};
pub use expr::{Expr, NumericFn};
pub use rhai_api::register;
