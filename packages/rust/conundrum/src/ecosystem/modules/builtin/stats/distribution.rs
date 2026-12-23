//! Six distributions. `statrs` gives the functions under them, but not the distributions: its own
//! panic on a probability outside 0 to 1, lose the digits of small tails, and search for quantiles
//! in 16 steps.

use std::fmt;

use statrs::function::{erf::erfc, gamma::{gamma_lr, gamma_ur, ln_gamma}};

use crate::parsers::conundrum::rhai::rhai_latex::number_latex;

/// The largest degrees of freedom, rate or number of tries. Beyond it digits are lost.
pub(super) const MAX_PARAMETER: f64 = 10_000_000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Distribution {
    Normal { mean: f64, std: f64 },
    StudentT { df: f64 },
    ChiSquared { df: f64 },
    F { df1: f64, df2: f64 },
    Binomial { n: f64, p: f64 },
    Poisson { rate: f64 },
}

impl fmt::Display for Distribution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Normal { mean, std } => write!(f, "normal({}, {})", mean, std),
            Self::StudentT { df } => write!(f, "student_t({})", df),
            Self::ChiSquared { df } => write!(f, "chi_squared({})", df),
            Self::F { df1, df2 } => write!(f, "f({}, {})", df1, df2),
            Self::Binomial { n, p } => write!(f, "binomial({}, {})", n, p),
            Self::Poisson { rate } => write!(f, "poisson({})", rate),
        }
    }
}

impl Distribution {
    /// The usual notation, as it's written after `X \sim`.
    pub(crate) fn latex(&self) -> String {
        let n = number_latex;
        match *self {
            Self::Normal { mean, std } => {
                let spread = n(std);
                let variance = if std == 1.0 {
                    spread
                } else if spread.contains("\\times") {
                    format!("\\left({}\\right)^{{2}}", spread)
                } else {
                    format!("{}^{{2}}", spread)
                };
                format!("\\mathcal{{N}}\\left({}, {}\\right)", n(mean), variance)
            }
            Self::StudentT { df } => format!("t_{{{}}}", n(df)),
            Self::ChiSquared { df } => format!("\\chi^{{2}}_{{{}}}", n(df)),
            Self::F { df1, df2 } => format!("F_{{{}, {}}}", n(df1), n(df2)),
            Self::Binomial { n: tries, p } => format!("\\operatorname{{B}}\\left({}, {}\\right)", n(tries), n(p)),
            Self::Poisson { rate } => format!("\\operatorname{{Poisson}}\\left({}\\right)", n(rate)),
        }
    }

    /// The chance of `x` or less.
    pub fn lower(&self, x: f64) -> f64 {
        self.tails(x).0
    }

    /// The chance of more than `x`. Exact even when it's tiny, unlike 1 − `lower`.
    pub fn upper(&self, x: f64) -> f64 {
        self.tails(x).1
    }

    fn tails(&self, x: f64) -> (f64, f64) {
        if x == f64::INFINITY {
            return (1.0, 0.0);
        }
        if x == f64::NEG_INFINITY {
            return (0.0, 1.0);
        }
        match *self {
            Self::Normal { mean, std } => {
                let z = (x - mean) / std / std::f64::consts::SQRT_2;
                (0.5 * erfc(-z), 0.5 * erfc(z))
            }
            Self::StudentT { df } => {
                let squared = x * x;
                let tail = if squared.is_infinite() { 0.0 } else { 0.5 * beta_share(df / 2.0, 0.5, df / (df + squared), squared / (df + squared)) };
                if x > 0.0 { (1.0 - tail, tail) } else { (tail, 1.0 - tail) }
            }
            Self::ChiSquared { df } => gamma_tails(df / 2.0, x / 2.0),
            Self::F { .. } if x <= 0.0 => (0.0, 1.0),
            Self::F { df1, df2 } => {
                // Divided through, so a large x can't overflow.
                let ratio = df1 / df2 * x;
                let (share, rest) = if ratio.is_infinite() { (1.0, 0.0) } else { (ratio / (1.0 + ratio), 1.0 / (1.0 + ratio)) };
                (beta_share(df1 / 2.0, df2 / 2.0, share, rest), beta_share(df2 / 2.0, df1 / 2.0, rest, share))
            }
            Self::Binomial { n, p } => {
                let k = x.floor();
                if k < 0.0 {
                    (0.0, 1.0)
                } else if k >= n {
                    (1.0, 0.0)
                } else {
                    (beta_share(n - k, k + 1.0, 1.0 - p, p), beta_share(k + 1.0, n - k, p, 1.0 - p))
                }
            }
            Self::Poisson { .. } if x < 0.0 => (0.0, 1.0),
            Self::Poisson { rate } => {
                let (lower, upper) = gamma_tails(x.floor() + 1.0, rate);
                (upper, lower)
            }
        }
    }

    /// The density at `x`, or for whole numbers the chance of exactly `x`.
    pub fn density(&self, x: f64) -> f64 {
        if x.is_infinite() {
            return 0.0;
        }
        match *self {
            Self::Normal { mean, std } => (-0.5 * ((x - mean) / std).powi(2)).exp() / (std * (2.0 * std::f64::consts::PI).sqrt()),
            Self::StudentT { df } => (-ln_beta(df / 2.0, 0.5) - 0.5 * df.ln() - (df + 1.0) / 2.0 * (x * x / df).ln_1p()).exp(),
            Self::ChiSquared { .. } | Self::F { .. } if x < 0.0 => 0.0,
            Self::ChiSquared { df } if x == 0.0 => at_zero(df, 0.5),
            Self::ChiSquared { df } => {
                let a = df / 2.0;
                ((a - 1.0) * (x / 2.0).ln() - x / 2.0 - ln_gamma(a)).exp() / 2.0
            }
            Self::F { df1, .. } if x == 0.0 => at_zero(df1, 1.0),
            Self::F { df1, df2 } => {
                let ratio = df1 / df2 * x;
                (df1 / 2.0 * ratio.ln() - (df1 + df2) / 2.0 * ratio.ln_1p() - ln_beta(df1 / 2.0, df2 / 2.0)).exp() / x
            }
            Self::Binomial { .. } | Self::Poisson { .. } if x < 0.0 || x.fract() != 0.0 => 0.0,
            Self::Binomial { n, .. } if x > n => 0.0,
            Self::Binomial { n, p } => {
                // ln(0) is only a problem when it's multiplied by 0.
                let times = |count: f64, chance: f64| if count == 0.0 { 0.0 } else { count * chance.ln() };
                let ways = ln_gamma(n + 1.0) - ln_gamma(x + 1.0) - ln_gamma(n - x + 1.0);
                (ways + times(x, p) + times(n - x, 1.0 - p)).exp()
            }
            // Past what a logarithm can hold, where the chance is 0.
            Self::Poisson { .. } if ln_gamma(x + 1.0) == f64::INFINITY => 0.0,
            Self::Poisson { rate } => (x * rate.ln() - rate - ln_gamma(x + 1.0)).exp(),
        }
    }

    /// The smallest `x` with a chance of at least `p` of being that or less.
    pub fn quantile(&self, p: f64) -> f64 {
        match *self {
            Self::Normal { mean, std } => mean + std * both_sides(p, |z| 0.5 * erfc(z / std::f64::consts::SQRT_2)),
            Self::StudentT { .. } => both_sides(p, |t| self.upper(t)),
            Self::ChiSquared { .. } | Self::F { .. } => {
                if p == 0.0 { 0.0 } else if p == 1.0 { f64::INFINITY } else { search(|x| self.reaches(x, p)) }
            }
            Self::Binomial { n, .. } => self.whole_quantile(p, n),
            Self::Poisson { .. } => self.whole_quantile(p, f64::INFINITY),
        }
    }

    /// Whether the chance of `x` or less is at least `p`, compared on the side that has more digits.
    fn reaches(&self, x: f64, p: f64) -> bool {
        let (lower, upper) = self.tails(x);
        if p <= 0.5 { lower >= p } else { upper <= 1.0 - p }
    }

    fn whole_quantile(&self, p: f64, largest: f64) -> f64 {
        if p == 1.0 {
            return largest;
        }
        // A chance that should equal `p` can round to just under it.
        let reaches = |x: f64| self.reaches(x, p) || (self.lower(x) - p).abs() <= 1e-14 * p;
        if reaches(0.0) {
            return 0.0;
        }
        let (mut low, mut high) = (0.0, 1.0);
        while !reaches(high) {
            (low, high) = (high, high * 2.0);
        }
        while high - low > 1.0 {
            let middle = ((low + high) / 2.0).floor();
            if reaches(middle) { high = middle } else { low = middle }
        }
        high
    }

    /// `None` where it has none, as for Student's t with one degree of freedom.
    pub fn mean(&self) -> Option<f64> {
        match *self {
            Self::Normal { mean, .. } => Some(mean),
            Self::StudentT { df } => (df > 1.0).then_some(0.0),
            Self::ChiSquared { df } => Some(df),
            Self::F { df2, .. } => (df2 > 2.0).then(|| df2 / (df2 - 2.0)),
            Self::Binomial { n, p } => Some(n * p),
            Self::Poisson { rate } => Some(rate),
        }
    }

    pub fn std(&self) -> Option<f64> {
        let variance = match *self {
            Self::Normal { std, .. } => return Some(std),
            Self::StudentT { df } => (df > 2.0).then(|| df / (df - 2.0)),
            Self::ChiSquared { df } => Some(2.0 * df),
            Self::F { df1, df2 } => (df2 > 4.0).then(|| 2.0 * (df2 / (df2 - 2.0)).powi(2) * (df1 + df2 - 2.0) / (df1 * (df2 - 4.0))),
            Self::Binomial { n, p } => Some(n * p * (1.0 - p)),
            Self::Poisson { rate } => Some(rate),
        };
        variance.map(f64::sqrt)
    }
}

/// The density at 0, which depends on whether there are more than 2 degrees of freedom.
fn at_zero(df: f64, at_two: f64) -> f64 {
    if df < 2.0 { f64::INFINITY } else if df == 2.0 { at_two } else { 0.0 }
}

/// A quantile of a distribution that's the same on both sides of 0, from its upper tail.
fn both_sides(p: f64, upper: impl Fn(f64) -> f64) -> f64 {
    let tail = p.min(1.0 - p);
    if tail == 0.5 {
        return 0.0;
    }
    let size = if tail == 0.0 { f64::INFINITY } else { search(|x| upper(x) <= tail) };
    if p < 0.5 { -size } else { size }
}

/// The smallest positive number that `reaches`, which every larger one does too. It halves until no
/// number is left between the two sides, so it always ends.
fn search(reaches: impl Fn(f64) -> bool) -> f64 {
    let (mut low, mut high) = (0.0, 1.0);
    while !reaches(high) {
        (low, high) = (high, high * 2.0);
        if high.is_infinite() {
            return high;
        }
    }
    loop {
        let middle = low + (high - low) / 2.0;
        if middle <= low || middle >= high {
            return high;
        }
        if reaches(middle) { high = middle } else { low = middle }
    }
}

/// The two shares of a gamma distribution, below and above `x`.
fn gamma_tails(a: f64, x: f64) -> (f64, f64) {
    // `a` can be so large that its logarithm overflows, and then the share is all above `x`.
    if x <= 0.0 || ln_gamma(a) == f64::INFINITY {
        return (0.0, 1.0);
    }
    // statrs takes anything under 1e-15 as 0, but with few degrees of freedom there's a real share
    // below it. This close to 0 the first two terms of the series are exact.
    if x < 1e-9 {
        let lower = (a * x.ln() - x - ln_gamma(a + 1.0)).exp() * (1.0 + x / (a + 1.0));
        return (lower, 1.0 - lower);
    }
    (gamma_lr(a, x), gamma_ur(a, x))
}

fn ln_beta(a: f64, b: f64) -> f64 {
    ln_gamma(a) + ln_gamma(b) - ln_gamma(a + b)
}

/// The share of a beta distribution below `x` (the regularized incomplete beta function). `rest` is
/// 1 − `x`, which the caller knows more exactly.
fn beta_share(a: f64, b: f64, x: f64, rest: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if rest <= 0.0 {
        return 1.0;
    }
    let front = (a * x.ln() + b * rest.ln() - ln_beta(a, b)).exp();
    let share = if x < (a + 1.0) / (a + b + 2.0) {
        front * beta_fraction(a, b, x) / a
    } else {
        1.0 - front * beta_fraction(b, a, rest) / b
    };
    share.clamp(0.0, 1.0)
}

/// Its continued fraction, by Lentz's method. The steps it needs grow with the square root of the
/// larger parameter, which `MAX_PARAMETER` keeps under the limit here.
fn beta_fraction(a: f64, b: f64, x: f64) -> f64 {
    let nonzero = |v: f64| if v.abs() < 1e-300 { 1e-300 } else { v };
    let mut c = 1.0;
    let mut d = 1.0 / nonzero(1.0 - (a + b) * x / (a + 1.0));
    let mut result = d;
    for step in 1..100_000 {
        let m = step as f64;
        let even = m * (b - m) * x / ((a + 2.0 * m - 1.0) * (a + 2.0 * m));
        d = 1.0 / nonzero(1.0 + even * d);
        c = nonzero(1.0 + even / c);
        result *= d * c;
        let odd = -(a + m) * (a + b + m) * x / ((a + 2.0 * m) * (a + 2.0 * m + 1.0));
        d = 1.0 / nonzero(1.0 + odd * d);
        c = nonzero(1.0 + odd / c);
        result *= d * c;
        if (d * c - 1.0).abs() < 4e-16 {
            break;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Distribution, x, density, chance of x or less, chance of more. From SciPy 1.16.
    const POINTS: &[(Distribution, f64, f64, f64, f64)] = &[
        (Distribution::Normal { mean: 0.0, std: 1.0 }, -8.0, 5.052271083536893e-15, 6.22096057427174e-16, 0.9999999999999993),
        (Distribution::Normal { mean: 0.0, std: 1.0 }, -1.96, 0.058440944333451476, 0.024997895148220435, 0.9750021048517795),
        (Distribution::Normal { mean: 0.0, std: 1.0 }, 0.0, 0.3989422804014327, 0.5, 0.5),
        (Distribution::Normal { mean: 0.0, std: 1.0 }, 0.5, 0.3520653267642995, 0.6914624612740131, 0.3085375387259869),
        (Distribution::Normal { mean: 0.0, std: 1.0 }, 3.0, 0.0044318484119380075, 0.9986501019683699, 0.001349898031630093),
        (Distribution::Normal { mean: 0.0, std: 1.0 }, 12.0, 2.1463837356630605e-32, 1.0, 1.776482112077654e-33),
        (Distribution::Normal { mean: 5.0, std: 0.25 }, 4.0, 0.0005353209030595415, 3.167124183311986e-05, 0.9999683287581669),
        (Distribution::Normal { mean: 5.0, std: 0.25 }, 5.1, 1.4730805612132942, 0.6554217416103236, 0.3445782583896764),
        (Distribution::Normal { mean: 5.0, std: 0.25 }, 6.5, 2.4303531399293144e-08, 0.9999999990134123, 9.865876450376944e-10),
        (Distribution::StudentT { df: 1.0 }, -40.0, 0.00019881941672941338, 0.007956089912025812, 0.9920439100879742),
        (Distribution::StudentT { df: 1.0 }, -0.3, 0.29202741851723923, 0.4072264209222577, 0.5927735790777423),
        (Distribution::StudentT { df: 1.0 }, 0.0, 0.31830988618379075, 0.5, 0.5),
        (Distribution::StudentT { df: 1.0 }, 2.0, 0.06366197723675814, 0.8524163823495667, 0.1475836176504332),
        (Distribution::StudentT { df: 1.0 }, 1000000.0, 3.1830988618347185e-13, 0.9999996816901139, 3.1830988618368455e-07),
        (Distribution::StudentT { df: 9.5 }, -12.0, 1.7598758491958675e-07, 2.3562585071971586e-07, 0.9999997643741493),
        (Distribution::StudentT { df: 9.5 }, -0.0001, 0.38859937283721524, 0.4999611400625731, 0.5000388599374269),
        (Distribution::StudentT { df: 9.5 }, 1.0, 0.22977734415279885, 0.828950109877774, 0.17104989012222604),
        (Distribution::StudentT { df: 9.5 }, 4.0, 0.00217878851962555, 0.9986049962162443, 0.0013950037837556649),
        (Distribution::StudentT { df: 9.5 }, 60.0, 1.111614065171181e-14, 0.9999999999999296, 7.037632972904821e-14),
        (Distribution::StudentT { df: 200000.0 }, -3.0, 0.004432191882281069, 0.0013500642313883946, 0.9986499357686116),
        (Distribution::StudentT { df: 200000.0 }, 0.7, 0.3122532542545417, 0.7580359406762474, 0.2419640593237527),
        (Distribution::StudentT { df: 200000.0 }, 9.0, 1.0362293172272299e-18, 1.0, 1.1381088842164134e-19),
        (Distribution::ChiSquared { df: 1.0 }, 1e-06, 398.9420809303426, 0.0007978844278221254, 0.9992021155721779),
        (Distribution::ChiSquared { df: 1.0 }, 0.5, 0.43939128946772243, 0.5204998778130466, 0.47950012218695337),
        (Distribution::ChiSquared { df: 1.0 }, 3.84, 0.029846887483060566, 0.949956478751295, 0.050043521248705085),
        (Distribution::ChiSquared { df: 1.0 }, 90.0, 1.2037522875785252e-21, 1.0, 2.381600164396296e-21),
        (Distribution::ChiSquared { df: 7.0 }, 0.2, 0.0004304912689907634, 2.515625083091615e-05, 0.9999748437491691),
        (Distribution::ChiSquared { df: 7.0 }, 6.0, 0.11676521599113947, 0.4602506496044427, 0.5397493503955573),
        (Distribution::ChiSquared { df: 7.0 }, 60.0, 6.94004802263542e-11, 0.9999999998490444, 1.5095553022989154e-10),
        (Distribution::ChiSquared { df: 5000.0 }, 4700.0, 3.904577258415423e-05, 0.001123461383799376, 0.9988765386162006),
        (Distribution::ChiSquared { df: 5000.0 }, 5000.0, 0.003989289825488014, 0.5026596211076548, 0.4973403788923451),
        (Distribution::ChiSquared { df: 5000.0 }, 5400.0, 1.853378712814012e-06, 0.999952823644053, 4.717635594693637e-05),
        (Distribution::F { df1: 3.0, df2: 10.0 }, 0.01, 0.21811678672717824, 0.0014654929493905483, 0.9985345070506094),
        (Distribution::F { df1: 3.0, df2: 10.0 }, 1.0, 0.404122811488563, 0.5676627969783027, 0.4323372030216968),
        (Distribution::F { df1: 3.0, df2: 10.0 }, 3.7, 0.03337413807073356, 0.9497250659199401, 0.0502749340800599),
        (Distribution::F { df1: 3.0, df2: 10.0 }, 200.0, 7.81657008072613e-11, 0.9999999968168518, 3.1831481745761687e-09),
        (Distribution::F { df1: 1.0, df2: 1.0 }, 0.2, 0.5931354528476477, 0.2677204728012301, 0.73227952719877),
        (Distribution::F { df1: 1.0, df2: 1.0 }, 5.0, 0.023725418113905907, 0.73227952719877, 0.2677204728012301),
        (Distribution::F { df1: 1.0, df2: 1.0 }, 4000.0, 1.2579158236562629e-06, 0.9899349962735041, 0.010065003726496234),
        (Distribution::F { df1: 400.0, df2: 9000.0 }, 0.8, 0.07995255737585703, 0.0015220439879672582, 0.9984779560120326),
        (Distribution::F { df1: 400.0, df2: 9000.0 }, 1.0, 5.518246461228051, 0.5087924790636924, 0.49120752093146663),
        (Distribution::F { df1: 400.0, df2: 9000.0 }, 1.3, 0.0033402787760198546, 0.999928298098292, 7.170190170805697e-05),
        (Distribution::Binomial { n: 10.0, p: 0.5 }, 0.0, 0.0009765624999999993, 0.0009765625, 0.9990234375),
        (Distribution::Binomial { n: 10.0, p: 0.5 }, 3.0, 0.11718750000000004, 0.171875, 0.828125),
        (Distribution::Binomial { n: 10.0, p: 0.5 }, 9.0, 0.009765625000000009, 0.9990234375, 0.0009765625),
        (Distribution::Binomial { n: 10.0, p: 0.5 }, 10.0, 0.0009765625, 1.0, 0.0),
        (Distribution::Binomial { n: 50.0, p: 0.02 }, 0.0, 0.3641696800871172, 0.3641696800871171, 0.635830319912883),
        (Distribution::Binomial { n: 50.0, p: 0.02 }, 1.0, 0.37160171437460954, 0.7357713944617262, 0.26422860553827376),
        (Distribution::Binomial { n: 50.0, p: 0.02 }, 12.0, 2.307641087030782e-10, 0.9999999999854533, 1.454669595248033e-11),
        (Distribution::Binomial { n: 1000000.0, p: 0.3 }, 298500.0, 4.089057467891924e-06, 0.0005309455333642984, 0.9994690544666357),
        (Distribution::Binomial { n: 1000000.0, p: 0.3 }, 300000.0, 0.0008705631546183161, 0.500493319068471, 0.4995066809315289),
        (Distribution::Binomial { n: 1000000.0, p: 0.3 }, 302000.0, 6.427913308424996e-08, 0.999993580546952, 6.419453048046251e-06),
        (Distribution::Poisson { rate: 4.0 }, 0.0, 0.01831563888873418, 0.018315638888734182, 0.9816843611112658),
        (Distribution::Poisson { rate: 4.0 }, 2.0, 0.14652511110987343, 0.2381033055535443, 0.7618966944464557),
        (Distribution::Poisson { rate: 4.0 }, 20.0, 8.277463646553656e-09, 0.9999999980769415, 1.9230584594146956e-09),
        (Distribution::Poisson { rate: 100000.0 }, 99000.0, 8.40127193357673e-06, 0.0007742008294447383, 0.9992257991705553),
        (Distribution::Poisson { rate: 100000.0 }, 100000.0, 0.0012615652099855362, 0.5008410430993401, 0.49915895690065987),
        (Distribution::Poisson { rate: 100000.0 }, 101200.0, 9.634570374740825e-07, 0.9999244584207976, 7.5541579202406e-05),
    ];

    /// Distribution, p, quantile. From SciPy 1.16.
    // scipy gives rounding noise around 1e-17 for the middle of a t distribution, which is exactly 0.
    // The first two F values at 1e-9 are from a 40-digit calculation: scipy is off in the eighth digit.
    const QUANTILES: &[(Distribution, f64, f64)] = &[
        (Distribution::Normal { mean: 0.0, std: 1.0 }, 1e-09, -5.9978070150076865),
        (Distribution::Normal { mean: 0.0, std: 1.0 }, 0.025, -1.9599639845400545),
        (Distribution::Normal { mean: 0.0, std: 1.0 }, 0.3, -0.5244005127080409),
        (Distribution::Normal { mean: 0.0, std: 1.0 }, 0.5, 0.0),
        (Distribution::Normal { mean: 0.0, std: 1.0 }, 0.95, 1.644853626951472),
        (Distribution::Normal { mean: 0.0, std: 1.0 }, 0.999, 3.090232306167813),
        (Distribution::Normal { mean: 5.0, std: 0.25 }, 1e-09, 3.500548246248078),
        (Distribution::Normal { mean: 5.0, std: 0.25 }, 0.025, 4.510009003864987),
        (Distribution::Normal { mean: 5.0, std: 0.25 }, 0.3, 4.86889987182299),
        (Distribution::Normal { mean: 5.0, std: 0.25 }, 0.5, 5.0),
        (Distribution::Normal { mean: 5.0, std: 0.25 }, 0.95, 5.411213406737868),
        (Distribution::Normal { mean: 5.0, std: 0.25 }, 0.999, 5.772558076541953),
        (Distribution::StudentT { df: 1.0 }, 1e-09, -318309886.1837907),
        (Distribution::StudentT { df: 1.0 }, 0.025, -12.706204736432102),
        (Distribution::StudentT { df: 1.0 }, 0.3, -0.7265425280172028),
        (Distribution::StudentT { df: 1.0 }, 0.5, 0.0),
        (Distribution::StudentT { df: 1.0 }, 0.95, 6.313751514800932),
        (Distribution::StudentT { df: 1.0 }, 0.999, 318.3088389855419),
        (Distribution::StudentT { df: 9.5 }, 1e-09, -21.75810642747872),
        (Distribution::StudentT { df: 9.5 }, 0.025, -2.2441374614577776),
        (Distribution::StudentT { df: 9.5 }, 0.3, -0.5424515826188235),
        (Distribution::StudentT { df: 9.5 }, 0.5, 0.0),
        (Distribution::StudentT { df: 9.5 }, 0.95, 1.822189301317131),
        (Distribution::StudentT { df: 9.5 }, 0.999, 4.215146109508154),
        (Distribution::StudentT { df: 200000.0 }, 1e-09, -5.998084227332206),
        (Distribution::StudentT { df: 200000.0 }, 0.025, -1.9599758459667684),
        (Distribution::StudentT { df: 200000.0 }, 0.3, -0.524401348469731),
        (Distribution::StudentT { df: 200000.0 }, 0.5, 0.0),
        (Distribution::StudentT { df: 200000.0 }, 0.95, 1.6448612458327154),
        (Distribution::StudentT { df: 200000.0 }, 0.999, 3.0902730573051986),
        (Distribution::ChiSquared { df: 1.0 }, 1e-09, 1.5707963267948974e-18),
        (Distribution::ChiSquared { df: 1.0 }, 0.025, 0.0009820691171752555),
        (Distribution::ChiSquared { df: 1.0 }, 0.3, 0.14847186183254538),
        (Distribution::ChiSquared { df: 1.0 }, 0.5, 0.454936423119572),
        (Distribution::ChiSquared { df: 1.0 }, 0.95, 3.8414588206941205),
        (Distribution::ChiSquared { df: 1.0 }, 0.999, 10.827566170662733),
        (Distribution::ChiSquared { df: 7.0 }, 1e-09, 0.010829133627517041),
        (Distribution::ChiSquared { df: 7.0 }, 0.025, 1.6898691806773551),
        (Distribution::ChiSquared { df: 7.0 }, 0.3, 4.671330448981074),
        (Distribution::ChiSquared { df: 7.0 }, 0.5, 6.345811195521517),
        (Distribution::ChiSquared { df: 7.0 }, 0.95, 14.067140449340167),
        (Distribution::ChiSquared { df: 7.0 }, 0.999, 24.321886347856857),
        (Distribution::ChiSquared { df: 5000.0 }, 1e-09, 4423.337886506965),
        (Distribution::ChiSquared { df: 5000.0 }, 0.025, 4805.904730862248),
        (Distribution::ChiSquared { df: 5000.0 }, 0.3, 4947.080544857741),
        (Distribution::ChiSquared { df: 5000.0 }, 0.5, 4999.33334913811),
        (Distribution::ChiSquared { df: 5000.0 }, 0.95, 5165.614518675803),
        (Distribution::ChiSquared { df: 5000.0 }, 0.999, 5314.731358301196),
        (Distribution::F { df1: 3.0, df2: 10.0 }, 1e-09, 7.690672706922012e-07),
        (Distribution::F { df1: 3.0, df2: 10.0 }, 0.025, 0.06935321586551411),
        (Distribution::F { df1: 3.0, df2: 10.0 }, 0.3, 0.48528349630537243),
        (Distribution::F { df1: 3.0, df2: 10.0 }, 0.5, 0.8450805765917139),
        (Distribution::F { df1: 3.0, df2: 10.0 }, 0.95, 3.7082648190468435),
        (Distribution::F { df1: 3.0, df2: 10.0 }, 0.999, 12.552745388943727),
        (Distribution::F { df1: 1.0, df2: 1.0 }, 1e-09, 2.4674011002723395e-18),
        (Distribution::F { df1: 1.0, df2: 1.0 }, 0.025, 0.0015437125086741326),
        (Distribution::F { df1: 1.0, df2: 1.0 }, 0.3, 0.2596161836824997),
        (Distribution::F { df1: 1.0, df2: 1.0 }, 0.5, 1.0000000000000013),
        (Distribution::F { df1: 1.0, df2: 1.0 }, 0.95, 161.44763879758827),
        (Distribution::F { df1: 1.0, df2: 1.0 }, 0.999, 405284.0679028485),
        (Distribution::F { df1: 400.0, df2: 9000.0 }, 1e-09, 0.627327560157948),
        (Distribution::F { df1: 400.0, df2: 9000.0 }, 0.025, 0.8637573601558041),
        (Distribution::F { df1: 400.0, df2: 9000.0 }, 0.3, 0.9610441067784709),
        (Distribution::F { df1: 400.0, df2: 9000.0 }, 0.5, 0.9984077932653429),
        (Distribution::F { df1: 400.0, df2: 9000.0 }, 0.95, 1.1221399577368674),
        (Distribution::F { df1: 400.0, df2: 9000.0 }, 0.999, 1.239298057153645),
        (Distribution::Binomial { n: 10.0, p: 0.5 }, 1e-09, 0.0),
        (Distribution::Binomial { n: 10.0, p: 0.5 }, 0.025, 2.0),
        (Distribution::Binomial { n: 10.0, p: 0.5 }, 0.3, 4.0),
        (Distribution::Binomial { n: 10.0, p: 0.5 }, 0.5, 5.0),
        (Distribution::Binomial { n: 10.0, p: 0.5 }, 0.95, 8.0),
        (Distribution::Binomial { n: 10.0, p: 0.5 }, 0.999, 9.0),
        (Distribution::Binomial { n: 50.0, p: 0.02 }, 1e-09, 0.0),
        (Distribution::Binomial { n: 50.0, p: 0.02 }, 0.025, 0.0),
        (Distribution::Binomial { n: 50.0, p: 0.02 }, 0.3, 0.0),
        (Distribution::Binomial { n: 50.0, p: 0.02 }, 0.5, 1.0),
        (Distribution::Binomial { n: 50.0, p: 0.02 }, 0.95, 3.0),
        (Distribution::Binomial { n: 50.0, p: 0.02 }, 0.999, 5.0),
        (Distribution::Binomial { n: 1000000.0, p: 0.3 }, 1e-09, 297254.0),
        (Distribution::Binomial { n: 1000000.0, p: 0.3 }, 0.025, 299102.0),
        (Distribution::Binomial { n: 1000000.0, p: 0.3 }, 0.3, 299760.0),
        (Distribution::Binomial { n: 1000000.0, p: 0.3 }, 0.5, 300000.0),
        (Distribution::Binomial { n: 1000000.0, p: 0.3 }, 0.95, 300754.0),
        (Distribution::Binomial { n: 1000000.0, p: 0.3 }, 0.999, 301417.0),
        (Distribution::Poisson { rate: 4.0 }, 1e-09, 0.0),
        (Distribution::Poisson { rate: 4.0 }, 0.025, 1.0),
        (Distribution::Poisson { rate: 4.0 }, 0.3, 3.0),
        (Distribution::Poisson { rate: 4.0 }, 0.5, 4.0),
        (Distribution::Poisson { rate: 4.0 }, 0.95, 8.0),
        (Distribution::Poisson { rate: 4.0 }, 0.999, 11.0),
        (Distribution::Poisson { rate: 100000.0 }, 1e-09, 98109.0),
        (Distribution::Poisson { rate: 100000.0 }, 0.025, 99381.0),
        (Distribution::Poisson { rate: 100000.0 }, 0.3, 99834.0),
        (Distribution::Poisson { rate: 100000.0 }, 0.5, 100000.0),
        (Distribution::Poisson { rate: 100000.0 }, 0.95, 100520.0),
        (Distribution::Poisson { rate: 100000.0 }, 0.999, 100979.0),
    ];

    /// Compares by size, so tiny tails have to be right too.
    fn assert_close(what: &str, ours: f64, theirs: f64, allowed: f64) {
        assert!(ours == theirs || (ours - theirs).abs() <= allowed * theirs.abs(), "{what}: {ours}, not {theirs}");
    }

    #[test]
    fn matches_scipy() {
        for (d, x, density, lower, upper) in POINTS {
            assert_close(&format!("{d} density at {x}"), d.density(*x), *density, 1e-8);
            assert_close(&format!("{d} up to {x}"), d.lower(*x), *lower, 1e-8);
            assert_close(&format!("{d} above {x}"), d.upper(*x), *upper, 1e-8);
        }
        for (d, p, quantile) in QUANTILES {
            assert_close(&format!("{d} quantile {p}"), d.quantile(*p), *quantile, 1e-8);
        }
    }

    #[test]
    fn tiny_values_are_not_zero() {
        // For one degree of freedom the share below x is erf(sqrt(x / 2)), about sqrt(2x / pi).
        let d = Distribution::ChiSquared { df: 1.0 };
        for x in [1e-30, 1e-18, 9e-16, 1e-12, 0.9999e-9, 1.0001e-9] {
            assert_close(&format!("up to {x}"), d.lower(x), (2.0 * x / std::f64::consts::PI).sqrt() * (1.0 - x / 6.0), 1e-9);
            assert_close(&format!("back to {x}"), d.quantile(d.lower(x)), x, 1e-8);
        }
        assert_close("poisson", Distribution::Poisson { rate: 1e-20 }.upper(0.0), 1e-20, 1e-12);
    }

    #[test]
    fn extremes_always_finish() {
        let all = [Distribution::Normal { mean: 0.0, std: 1.0 }, Distribution::StudentT { df: 0.01 }, Distribution::StudentT { df: MAX_PARAMETER },
                   Distribution::ChiSquared { df: 0.01 }, Distribution::ChiSquared { df: MAX_PARAMETER }, Distribution::F { df1: 0.01, df2: 0.01 },
                   Distribution::F { df1: MAX_PARAMETER, df2: MAX_PARAMETER }, Distribution::Binomial { n: 0.0, p: 0.5 },
                   Distribution::Binomial { n: 10.0, p: 0.0 }, Distribution::Binomial { n: 10.0, p: 1.0 },
                   Distribution::Binomial { n: MAX_PARAMETER, p: 0.5 }, Distribution::Poisson { rate: 1e-9 }, Distribution::Poisson { rate: MAX_PARAMETER }];
        for d in all {
            for p in [0.0, 1e-300, 0.1, 0.5, 0.9, 1.0 - 1e-16, 1.0] {
                assert!(!d.quantile(p).is_nan(), "{d} quantile {p}");
            }
            for x in [f64::NEG_INFINITY, f64::MIN, -1.0, -0.0, 0.0, 1e-300, 1.0, 9.999e6, f64::MAX, f64::INFINITY] {
                assert!((0.0..=1.0).contains(&d.lower(x)) && (0.0..=1.0).contains(&d.upper(x)), "{d} at {x}");
                assert!(d.density(x) >= 0.0, "{d} density at {x}: {}", d.density(x));
            }
        }
        assert_eq!(Distribution::Binomial { n: 10.0, p: 1.0 }.quantile(0.5), 10.0);
        assert_eq!(Distribution::Binomial { n: 10.0, p: 0.0 }.density(0.0), 1.0);
    }
}
