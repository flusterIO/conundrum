//! What the built-in modules offer, in words, for editors to show while someone writes.
//!
//! Rhai knows which functions a module has, but not what their arguments are called or what they're
//! for. `conundrum_lsp` tests that everything registered is listed here, and nothing else.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceKind {
    /// Called with the module's name: `stats::mean(x)`.
    Function,
    /// Called on a value: `t.head(5)`.
    Method,
    /// Read from a value: `t.rows`.
    Property,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReferenceItem {
    pub kind: ReferenceKind,
    /// What a method or property belongs to. Empty for functions.
    pub on: &'static str,
    /// With the names of the arguments: `quantile(values, p)`.
    pub signature: &'static str,
    pub summary: &'static str,
}

impl ReferenceItem {
    pub fn name(&self) -> &'static str {
        self.signature.split('(').next().unwrap_or(self.signature)
    }
}

/// What a built-in module is for, in a sentence.
pub fn module_summary(name: &str) -> Option<&'static str> {
    match name {
        "linear_algebra" => Some("Matrices, vectors, linear systems, eigenvalues and decompositions."),
        "stats" => Some("Summaries, regression, significance tests and probability distributions."),
        "table" => Some("Read, filter, join, group and reshape tables of data, also with SQL."),
        _ => None,
    }
}

/// Everything in a built-in module. Empty for any other name.
pub fn module_reference(name: &str) -> &'static [ReferenceItem] {
    match name {
        "linear_algebra" => LINEAR_ALGEBRA,
        "stats" => STATS,
        "table" => TABLE,
        _ => &[],
    }
}

const fn function(signature: &'static str, summary: &'static str) -> ReferenceItem {
    ReferenceItem { kind: ReferenceKind::Function,
                    on: "",
                    signature,
                    summary }
}

const fn method(on: &'static str, signature: &'static str, summary: &'static str) -> ReferenceItem {
    ReferenceItem { kind: ReferenceKind::Method,
                    on,
                    signature,
                    summary }
}

const fn property(on: &'static str, signature: &'static str, summary: &'static str) -> ReferenceItem {
    ReferenceItem { kind: ReferenceKind::Property,
                    on,
                    signature,
                    summary }
}

const STATS: &[ReferenceItem] =
    &[function("mean(values)", "The average."),
      function("median(values)", "The middle value."),
      function("mode(values)", "The most common value, or the smallest of several that tie."),
      function("std(values)", "The standard deviation of a sample, dividing by n - 1."),
      function("variance(values)", "The variance of a sample, dividing by n - 1."),
      function("sem(values)", "The standard error of the mean."),
      function("min(values)", "The smallest value."),
      function("max(values)", "The largest value."),
      function("range(values)", "The largest value minus the smallest."),
      function("iqr(values)", "The interquartile range: the spread of the middle half."),
      function("quantile(values, p)", "The value that a share `p` of the data, from 0 to 1, lies below."),
      function("skewness(values)", "How lopsided the values are. 0 is symmetric."),
      function("kurtosis(values)", "How heavy the tails are. 0 for a normal distribution."),
      function("describe(values)", "A map with `count`, `missing`, `mean`, `std`, `min`, `q1`, `median`, `q3` and `max`."),
      function("covariance(x, y)", "The covariance of a sample."),
      function("correlation(x, y)", "Pearson's correlation, from -1 to 1."),
      function("spearman(x, y)", "Spearman's rank correlation, from -1 to 1."),
      function("linear_regression(x, y)", "The least-squares line, with `slope`, `intercept`, `r_squared` and `predict(x)`."),
      function("z_scores(values)", "How many standard deviations each value is from the mean."),
      function("ranks(values)", "Each value's place from the smallest, starting at 1. Ties share the average place."),
      function("histogram(values, bins)", "Counts the values in equal bins: a map with `counts`, `centers` and `edges`."),
      function("t_test(x, y)", "Whether two groups have different means (Welch's test), or `x` a mean other than the number `y`. A map with `statistic`, `p_value` and `df`."),
      function("paired_t_test(x, y)", "Whether paired measurements, like before and after, differ. A map with `statistic`, `p_value` and `df`."),
      function("anova(groups)", "Whether any group in a list of lists has a different mean. A map with `statistic`, `p_value`, `df` and `df_within`."),
      function("chi_square(observed, expected)", "Whether counts differ from the expected ones. A map with `statistic`, `p_value` and `df`."),
      function("confidence_interval(values, level)", "Where the mean probably lies, for a level like 0.95. A map with `mean`, `low`, `high` and `margin`."),
      function("normal(mean, std)", "A normal distribution."),
      function("student_t(df)", "Student's t distribution."),
      function("chi_squared(df)", "A chi-squared distribution."),
      function("f(df1, df2)", "An F distribution."),
      function("binomial(n, p)", "The number of successes in `n` tries, each with a chance of `p`."),
      function("poisson(rate)", "The number of events when `rate` are expected."),
      property("Regression", "slope", "How much y grows for each 1 of x."),
      property("Regression", "intercept", "The value of y where x is 0."),
      property("Regression", "r_squared", "The share of the variation in y that the line explains, from 0 to 1."),
      property("Regression", "slope_error", "The standard error of the slope."),
      property("Regression", "p_value", "How likely a slope this far from 0 would be by chance."),
      method("Regression", "predict(x)", "The line's y for a number, or for each of a list."),
      method("Distribution", "pdf(x)", "The density at `x`, or for whole-number distributions the probability of exactly `x`."),
      method("Distribution", "cdf(x)", "The probability of `x` or less."),
      method("Distribution", "quantile(p)", "The value with a probability `p` of being at or below it."),
      property("Distribution", "mean", "The distribution's mean."),
      property("Distribution", "std", "The distribution's standard deviation.")];

const LINEAR_ALGEBRA: &[ReferenceItem] =
    &[function("matrix(rows)", "A matrix from a list of rows: `matrix([[1, 2], [3, 4]])`."),
      function("vector(values)", "A vector, which is a matrix with one column."),
      function("identity(n)", "The identity matrix with `n` rows."),
      function("zeros(rows, columns)", "A matrix of zeros."),
      function("ones(rows, columns)", "A matrix of ones."),
      function("diagonal(values)", "A matrix with these values on its diagonal."),
      function("from_table(table)", "A matrix from a table whose columns are all numbers. Not available in a browser."),
      property("Matrix", "rows", "The number of rows."),
      property("Matrix", "columns", "The number of columns."),
      method("Matrix", "get(row, column)", "One value, counting from 0. For a vector, `get(index)`."),
      method("Matrix", "row(index)", "A row as a list, counting from 0."),
      method("Matrix", "column(index)", "A column as a list, counting from 0."),
      method("Matrix", "to_array()", "A list of rows, or a vector's values."),
      method("Matrix", "to_table(names)", "A table with a name for each column. Not available in a browser."),
      method("Matrix", "transpose()", "Rows turned into columns."),
      method("Matrix", "trace()", "The sum of the diagonal."),
      method("Matrix", "determinant()", "The determinant of a square matrix."),
      method("Matrix", "inverse()", "The inverse of a square matrix."),
      method("Matrix", "rank()", "The number of independent rows."),
      method("Matrix", "norm()", "A vector's length, or a matrix's Frobenius norm."),
      method("Matrix", "dot(other)", "The dot product of two vectors."),
      method("Matrix", "cross(other)", "The cross product of two vectors of 3 values."),
      method("Matrix", "normalize()", "The same direction with a length of 1."),
      method("Matrix", "angle(other)", "The angle between two vectors, in radians."),
      method("Matrix", "solve(b)", "The x in Ax = b, for a square matrix."),
      method("Matrix", "least_squares(b)", "The x that brings Ax closest to b."),
      method("Matrix", "lu()", "A map with `p`, `l` and `u`, where PA = LU."),
      method("Matrix", "qr()", "A map with `q` and `r`, where A = QR."),
      method("Matrix", "cholesky()", "The L in A = LLᵀ, for a symmetric matrix with positive eigenvalues."),
      method("Matrix", "svd()", "A map with `u`, `values` and `v`, where A = UΣVᵀ."),
      method("Matrix", "eigen()", "A map with the eigenvalues as `values` and, for a symmetric matrix, `vectors`.")];

const TABLE: &[ReferenceItem] =
    &[function("read(name)", "A dataset as a table: `table::read(\"trials\")`."),
      function("from_csv(text)", "A table from CSV text, with column names in the first row."),
      function("from_columns(columns)", "A table from a map of lists: `from_columns(#{ t: [1, 2], v: [3, 4] })`."),
      function("from_rows(rows)", "A table from a list of maps: `from_rows([#{ t: 1, v: 3 }])`."),
      property("Table", "rows", "The number of rows."),
      property("Table", "columns", "The names of the columns."),
      method("Table", "with_column(name, values)", "The table with a column added or replaced."),
      method("Table", "select(names)", "Only these columns, in this order."),
      method("Table", "drop(names)", "The table without one column, or a list of them."),
      method("Table", "rename(old, new)", "The table with a column renamed."),
      method("Table", "head(n)", "The first `n` rows."),
      method("Table", "tail(n)", "The last `n` rows."),
      method("Table", "slice(start, n)", "`n` rows from row `start`, counting from 0."),
      method("Table", "filter(condition)", "The rows where a condition is true: `t.filter(t[\"v\"] > 10)`."),
      method("Table", "sort(by, descending)", "The rows in order of one column or a list of them. `descending` is optional."),
      method("Table", "unique()", "The table without repeated rows."),
      method("Table", "drop_missing()", "Only the rows with nothing missing."),
      method("Table", "fill_missing(value)", "Missing values replaced, in the columns `value` fits."),
      method("Table", "join(other, on, how)", "Matches rows by a shared column. `how` is \"inner\" (the default), \"left\" or \"full\"."),
      method("Table", "append(other)", "The rows of both tables, which need the same columns."),
      method("Table", "group_by(by, summaries)", "A row for each group: `t.group_by(\"site\", #{ speed: \"mean\" })`."),
      method("Table", "transpose(names)", "Rows turned into columns, named by the values of the column `names`, which is optional."),
      method("Table", "describe()", "A table that summarizes each column of numbers."),
      method("Table", "sql(query)", "The rows a query gives, where `self` is this table."),
      method("Table", "row(index)", "One row as a map, counting from 0. -1 is the last."),
      method("Table", "to_rows()", "Every row as a map, in a list."),
      method("Table", "to_csv()", "The table as CSV text."),
      property("Column", "name", "The column's name."),
      method("Column", "len()", "How many rows there are, including missing values."),
      method("Column", "count()", "How many values aren't missing."),
      method("Column", "sum()", "The total."),
      method("Column", "mean()", "The average."),
      method("Column", "median()", "The middle value."),
      method("Column", "std()", "The standard deviation of a sample."),
      method("Column", "min()", "The smallest value."),
      method("Column", "max()", "The largest value."),
      method("Column", "cumsum()", "The running total."),
      method("Column", "round(places)", "Each value rounded to this many decimal places."),
      method("Column", "unique()", "Each different value once."),
      method("Column", "is_missing()", "Whether each value is missing."),
      method("Column", "fill_missing(value)", "The column with missing values replaced."),
      method("Column", "to_numbers()", "Text as numbers. Text that isn't one becomes missing."),
      method("Column", "to_text()", "Every value as text."),
      method("Column", "to_array()", "The values as a list."),
      method("Column", "map(function)", "The result of a function for each value: `c.map(|v| v * 2)`."),
      method("Column", "abs()", "Each value without its sign."),
      method("Column", "sqrt()", "The square root of each value."),
      method("Column", "exp()", "e to the power of each value."),
      method("Column", "ln()", "The natural logarithm of each value."),
      method("Column", "log()", "The base 10 logarithm of each value."),
      method("Column", "floor()", "Each value rounded down."),
      method("Column", "ceiling()", "Each value rounded up."),
      method("Column", "sin()", "The sine of each value, in radians."),
      method("Column", "cos()", "The cosine of each value, in radians."),
      method("Column", "tan()", "The tangent of each value, in radians."),
      method("Column", "asin()", "The inverse sine of each value."),
      method("Column", "acos()", "The inverse cosine of each value."),
      method("Column", "atan()", "The inverse tangent of each value."),
      method("Column", "sinh()", "The hyperbolic sine of each value."),
      method("Column", "cosh()", "The hyperbolic cosine of each value."),
      method("Column", "tanh()", "The hyperbolic tangent of each value.")];
