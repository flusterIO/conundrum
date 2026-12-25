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
        "classical_physics" => Some("Motion, forces, energy, collisions, rotation, springs, orbits and waves."),
        "linear_algebra" => Some("Matrices, vectors, linear systems, eigenvalues and decompositions."),
        "relativistic_physics" => Some("Special relativity, black holes, and gravity's effect on time and light."),
        "stats" => Some("Summaries, regression, significance tests and probability distributions."),
        "table" => Some("Read, filter, join, group and reshape tables of data, also with SQL."),
        _ => None,
    }
}

/// Everything in a built-in module. Empty for any other name.
pub fn module_reference(name: &str) -> &'static [ReferenceItem] {
    match name {
        "classical_physics" => CLASSICAL_PHYSICS,
        "linear_algebra" => LINEAR_ALGEBRA,
        "relativistic_physics" => RELATIVISTIC_PHYSICS,
        "stats" => STATS,
        "table" => TABLE,
        _ => &[],
    }
}

/// The symbolic math functions every note has, for turning results into fractions and code.
pub fn symbolic_reference() -> &'static [ReferenceItem] {
    SYMBOLIC
}

/// N-dimensional arrays, which every note has.
pub fn array_reference() -> &'static [ReferenceItem] {
    ARRAY
}

const ARRAY: &[ReferenceItem] =
    &[function("array(name)", "An array you saved to Fluster, like `array(\"heat-grid\")`. Or make one from lists: `array([[1, 2], [3, 4]])`."),
      property("NDArray", "shape", "How long each side is, like `[100, 100]`."),
      property("NDArray", "ndim", "How many dimensions it has."),
      property("NDArray", "size", "How many values it has."),
      method("NDArray", "row(index)", "A row of a 2D array, counting from 0."),
      method("NDArray", "column(index)", "A column of a 2D array, counting from 0."),
      method("NDArray", "take(axis, index)", "One item along any axis: `a.take(2, 0)` is the first item along the third axis."),
      method("NDArray", "slice(axis, start, end)", "Part of any axis, up to but not including `end`."),
      method("NDArray", "reshape(shape)", "The same values in another shape: `a.reshape([20, 50])`. One side can be -1, for whatever fits."),
      method("NDArray", "transpose()", "The axes in reverse order: rows become columns."),
      method("NDArray", "flatten()", "One long list of values, still an array."),
      method("NDArray", "to_list()", "Ordinary nested lists."),
      method("NDArray", "real()", "The real part of complex numbers."),
      method("NDArray", "imag()", "The imaginary part of complex numbers."),
      method("NDArray", "conj()", "Complex numbers with the sign of their imaginary part changed."),
      function("sum(values, axis)", "Everything added up. For an array, `a.sum(0)` adds along one axis."),
      function("mean(values, axis)", "The average. For an array, `a.mean(0)` averages along one axis."),
      function("min(values, axis)", "The smallest value. For an array, `a.min(0)` looks along one axis."),
      function("max(values, axis)", "The largest value. For an array, `a.max(0)` looks along one axis."),
      function("std(values, axis)", "The standard deviation, which says how spread out the values are. For an array, `a.std(0)` works along one axis."),
      function("cumsum(values)", "The running total of a list, or of an array with one dimension."),
      function("sin(x)", "The sine of an angle in radians, or of every value in a list or array."),
      function("cos(x)", "The cosine of an angle in radians, or of every value in a list or array."),
      function("tan(x)", "The tangent of an angle in radians, or of every value in a list or array."),
      function("asin(x)", "The angle, in radians, whose sine is `x`. Also works on every value in a list or array."),
      function("acos(x)", "The angle, in radians, whose cosine is `x`. Also works on every value in a list or array."),
      function("atan(x)", "The angle, in radians, whose tangent is `x`. Also works on every value in a list or array."),
      function("atan2(y, x)", "The angle, in radians, from the x axis to the point `(x, y)`. Also works on lists and arrays."),
      function("sinh(x)", "The hyperbolic sine of a number, or of every value in a list or array."),
      function("cosh(x)", "The hyperbolic cosine of a number, or of every value in a list or array."),
      function("tanh(x)", "The hyperbolic tangent of a number, or of every value in a list or array."),
      function("exp(x)", "e to the power `x`, for a number or every value in a list or array."),
      function("ln(x)", "The natural logarithm of a number, or of every value in a list or array."),
      function("log(x)", "The base 10 logarithm of a number, or of every value in a list or array."),
      function("sqrt(x)", "The square root of a number, or of every value in a list or array."),
      function("abs(x)", "The size of a number without its sign, or of every value in a list or array."),
      function("sign(x)", "1 for a number above zero and -1 for one below, or the same for every value in a list or array."),
      function("floor(x)", "The whole number at or below `x`, or the same for every value in a list or array."),
      function("ceiling(x)", "The whole number at or above `x`, or the same for every value in a list or array."),
      function("round(x, places)", "The nearest whole number, or rounded to some decimal places: `round(3.14159, 2)` is 3.14. Also works on lists and arrays.")];

const SYMBOLIC: &[ReferenceItem] =
    &[function("rational(numerator, denominator)", "An exact fraction: `rational(1, 3)` is 1/3, not 0.333. Also reads text, like `rational(\"0.1\")`."),
      method("Expr", "numerator()", "The top of the expression, written as one fraction."),
      method("Expr", "denominator()", "The bottom of the expression, written as one fraction."),
      method("Expr", "to_python()", "The expression as Python code, using the `math` module."),
      method("Expr", "to_python_fn(name, arguments)", "A Python function you can paste into a script. The arguments are optional, and set their order: `[\"t\", \"x\"]`."),
      method("Expr", "to_numpy()", "The expression as Python code that works on whole NumPy arrays."),
      method("Expr", "to_numpy_fn(name, arguments)", "A Python function that works on whole NumPy arrays. The arguments are optional, and set their order: `[\"t\", \"x\"]`."),
      method("Expr", "to_rust_fn(name, arguments)", "A Rust function. The arguments are optional, and set their order: `[\"t\", \"x\"]`.")];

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
      method("Regression", "latex()", "The line's formula as LaTeX, like `1 + 2x`, to write into an equation with `cdrm`."),
      method("Distribution", "pdf(x)", "The density at `x`, or for whole-number distributions the probability of exactly `x`."),
      method("Distribution", "cdf(x)", "The probability of `x` or less."),
      method("Distribution", "quantile(p)", "The value with a probability `p` of being at or below it."),
      method("Distribution", "latex()", "The distribution's notation as LaTeX, to write after `X \\sim` with `cdrm`."),
      property("Distribution", "mean", "The distribution's mean."),
      property("Distribution", "std", "The distribution's standard deviation.")];

/// Inputs are numbers, lists of them or symbols, in SI units and radians.
const CLASSICAL_PHYSICS: &[ReferenceItem] =
    &[function("velocity(initial_velocity, acceleration, time)", "The velocity after speeding up steadily for a time."),
      function("displacement(initial_velocity, acceleration, time)", "How far something moves while speeding up steadily."),
      function("final_speed(initial_speed, acceleration, distance)", "The speed after speeding up steadily over a distance."),
      function("projectile_range(speed, angle, gravity)", "How far a projectile lands on level ground, with the angle in radians. `gravity` is optional, and Earth's if left out."),
      function("projectile_height(speed, angle, gravity)", "The highest a projectile gets, with the angle in radians. `gravity` is optional, and Earth's if left out."),
      function("projectile_time(speed, angle, gravity)", "How long a projectile is in the air over level ground. `gravity` is optional, and Earth's if left out."),
      function("projectile_position(speed, angle, time, gravity)", "Where a projectile is after a time: a map with `x` and `y`. `gravity` is optional, and Earth's if left out."),
      function("force(mass, acceleration)", "The force that gives a mass an acceleration: F = ma."),
      function("weight(mass, gravity)", "The force of gravity on a mass. `gravity` is optional, and Earth's if left out."),
      function("friction(coefficient, normal_force)", "The force of friction between two surfaces."),
      function("centripetal_force(mass, speed, radius)", "The force that keeps something moving in a circle."),
      function("drag_force(density, speed, drag_coefficient, area)", "The force of air or a liquid on something moving through it. `density` is the fluid's."),
      function("terminal_speed(mass, density, drag_coefficient, area, gravity)", "The steady speed something falls at once drag balances its weight. `gravity` is optional, and Earth's if left out."),
      function("kinetic_energy(mass, speed)", "The energy of motion: ½mv²."),
      function("potential_energy(mass, height, gravity)", "The energy a mass has from its height. `gravity` is optional, and Earth's if left out."),
      function("work(force, distance, angle)", "The energy a force gives over a distance. `angle`, between the two in radians, is optional."),
      function("power(energy, time)", "Energy used or given per second."),
      function("momentum(mass, velocity)", "Mass times velocity."),
      function("impulse(force, time)", "The change in momentum from a force acting for a time."),
      function("elastic_collision(mass1, velocity1, mass2, velocity2)", "The velocities after two things bounce without losing energy: a map with `velocity1` and `velocity2`."),
      function("inelastic_collision(mass1, velocity1, mass2, velocity2)", "The velocity two things share after they collide and stick together."),
      function("torque(force, radius, angle)", "The turning effect of a force at a distance from the pivot. `angle`, in radians, is optional."),
      function("angular_momentum(inertia, angular_velocity)", "The momentum of something spinning."),
      function("rotational_energy(inertia, angular_velocity)", "The energy of something spinning."),
      function("point_inertia(mass, radius)", "The moment of inertia of a small mass at a distance from the axis."),
      function("disk_inertia(mass, radius)", "The moment of inertia of a solid disk or cylinder around its axis."),
      function("sphere_inertia(mass, radius)", "The moment of inertia of a solid ball."),
      function("shell_inertia(mass, radius)", "The moment of inertia of a hollow ball."),
      function("rod_inertia(mass, length)", "The moment of inertia of a thin rod around its middle."),
      function("spring_force(stiffness, displacement)", "The force of a stretched spring, back toward rest: F = -kx."),
      function("spring_energy(stiffness, displacement)", "The energy stored in a stretched or squeezed spring."),
      function("spring_period(mass, stiffness)", "How long a mass on a spring takes to go back and forth."),
      function("pendulum_period(length, gravity)", "How long a pendulum takes for a small swing back and forth. `gravity` is optional, and Earth's if left out."),
      function("oscillation(amplitude, angular_frequency, time, phase)", "Where something swinging back and forth is after a time. `phase` is optional."),
      function("gravitational_force(mass1, mass2, distance)", "The pull of gravity between two masses."),
      function("gravitational_field(mass, distance)", "The acceleration of gravity at a distance from the center of a mass."),
      function("gravitational_energy(mass1, mass2, distance)", "The energy two masses have from gravity. It's negative, and 0 when they're infinitely far apart."),
      function("escape_speed(mass, radius)", "The speed needed to leave a planet or star for good."),
      function("orbital_speed(mass, radius)", "The speed of a circular orbit around a mass."),
      function("orbital_period(mass, radius)", "The time an orbit takes. For an ellipse, `radius` is half its longest width."),
      function("wave_speed(frequency, wavelength)", "The speed of a wave."),
      function("string_wave_speed(tension, mass_per_length)", "The speed of a wave along a string."),
      function("doppler_shift(frequency, wave_speed, source_speed, observer_speed)", "The frequency heard when the source or observer moves. Speeds are positive toward each other.")];

const RELATIVISTIC_PHYSICS: &[ReferenceItem] =
    &[function("beta(speed)", "A speed as a fraction of the speed of light."),
      function("lorentz_factor(speed)", "γ: how much time slows and lengths shrink at a speed."),
      function("speed_from_lorentz_factor(gamma)", "The speed that has this Lorentz factor."),
      function("rapidity(speed)", "The speed as a rapidity, which adds up like ordinary speeds do."),
      function("add_velocities(velocity1, velocity2)", "Two velocities along a line combined, never faster than light."),
      function("doppler_shift(frequency, speed)", "The frequency of light seen from a source moving away, or toward you if `speed` is negative."),
      function("redshift(speed)", "z for a source moving away at this speed, or toward you if it's negative."),
      function("time_dilation(proper_time, speed)", "How long a moving clock's time takes for someone at rest."),
      function("length_contraction(proper_length, speed)", "How long a moving object is for someone at rest."),
      function("lorentz_transform(time, position, velocity)", "An event seen by someone moving at `velocity`: a map with `time` and `position`."),
      function("interval_squared(time, distance)", "The spacetime interval squared, (ct)² - x². Everyone agrees on it, whatever their speed."),
      function("proper_time(time, distance)", "The time on a clock that travels steadily between two events."),
      function("rest_energy(mass)", "The energy of a mass at rest: E = mc²."),
      function("total_energy(mass, speed)", "The energy of a moving mass, with its rest energy."),
      function("kinetic_energy(mass, speed)", "The energy of motion, right at any speed."),
      function("momentum(mass, velocity)", "The momentum, right at any speed."),
      function("energy_from_momentum(mass, momentum)", "The total energy, from E² = (pc)² + (mc²)². `mass` can be 0, as for light."),
      function("schwarzschild_radius(mass)", "The radius of a black hole's event horizon."),
      function("photon_sphere_radius(mass)", "Where light can circle a black hole."),
      function("innermost_stable_orbit(mass)", "The radius of the closest steady orbit around a black hole that doesn't spin."),
      function("gravitational_time_dilation(far_time, mass, radius)", "The time that passes near a mass while `far_time` passes far away."),
      function("gravitational_redshift(mass, radius)", "z for light that leaves from a radius around a mass and is seen far away."),
      function("light_deflection(mass, distance)", "The angle light bends by when it passes a mass, in radians."),
      function("orbit_precession(mass, semi_major_axis, eccentricity)", "How far an orbit turns each time around, in radians.")];

const LINEAR_ALGEBRA: &[ReferenceItem] =
    &[function("matrix(rows)", "A matrix from a list of rows, like `matrix([[1, 2], [3, 4]])`, or from a 2D array."),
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
      method("Matrix", "latex()", "The matrix as LaTeX, to write into an equation with `cdrm`. Shows six digits, and shortens more than 10 rows or columns."),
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
