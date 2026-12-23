//! `import "relativistic_physics" as rel;`: special relativity, and gravity around one round mass.

use rhai::{Module, Shared};

use super::{formula, quantity};
use quantity::{Constants, Quantity};

const INSIDE: &str = "`radius` must be outside the event horizon, which is at `schwarzschild_radius(mass)`.";

pub(crate) fn module() -> Shared<Module> {
    let mut m = Module::new();
    m.set_id("relativistic_physics");
    speeds(&mut m);
    space_and_time(&mut m);
    energy(&mut m);
    gravity(&mut m);
    m.build_index();
    m.into()
}

/// √(1 − v²/c²). Numbers use (1 − β)(1 + β), which keeps its digits near the speed of light.
fn slowing(speed: &Quantity, k: &Constants) -> Quantity {
    if k.symbolic() {
        return (1.0 - speed.squared() / k.c().squared()).sqrt();
    }
    let beta = speed / k.c();
    ((1.0 - &beta) * (1.0 + &beta)).sqrt()
}

/// 1/√(1 − x) − 1. Subtracting would leave nothing of a small `x`, so numbers use an equal form.
fn excess(x: Quantity, k: &Constants) -> Quantity {
    let root = (1.0 - &x).sqrt();
    if k.symbolic() { 1.0 / root - 1.0 } else { x / (&root * (1.0 + &root)) }
}

fn lorentz(speed: &Quantity, k: &Constants) -> Quantity {
    1.0 / slowing(speed, k)
}

fn speeds(m: &mut Module) {
    formula!(m, |k| beta(speed: UpToLight) = speed / k.c());
    formula!(m, |k| lorentz_factor(speed: BelowLight) = lorentz(&speed, &k));
    formula!(m, |k| speed_from_lorentz_factor(gamma: AtLeastOne) = k.c() * (1.0 - 1.0 / gamma.squared()).sqrt());
    formula!(m, |k| rapidity(speed: BelowLight) = (speed / k.c()).atanh());
    formula!(m, |k| add_velocities(velocity1: UpToLight, velocity2: UpToLight)
        = (&velocity1 + &velocity2) / (1.0 + velocity1 * velocity2 / k.c().squared()));
    // Positive speeds are apart.
    formula!(m, |k| doppler_shift(frequency: NotNegative, speed: BelowLight) = {
        let beta = speed / k.c();
        frequency * ((1.0 - &beta) / (1.0 + &beta)).sqrt()
    });
    formula!(m, |k| redshift(speed: BelowLight) = {
        let beta = speed / k.c();
        let ratio = ((1.0 + &beta) / (1.0 - &beta)).sqrt();
        // Equal, but it keeps the digits of slow speeds.
        if k.symbolic() { ratio - 1.0 } else { 2.0 * &beta / ((1.0 - &beta) * (ratio + 1.0)) }
    });
}

fn space_and_time(m: &mut Module) {
    formula!(m, |k| time_dilation(proper_time: Any, speed: BelowLight) = proper_time / slowing(&speed, &k));
    formula!(m, |k| length_contraction(proper_length: NotNegative, speed: BelowLight) = proper_length * slowing(&speed, &k));
    formula!(m, |k| lorentz_transform(time: Any, position: Any, velocity: BelowLight) = {
        let gamma = lorentz(&velocity, &k);
        [("time", &gamma * (&time - &velocity * &position / k.c().squared())), ("position", gamma * (position - velocity * time))]
    });
    formula!(m, |k| interval_squared(time: Any, distance: Any) = (k.c() * time).squared() - distance.squared());
    formula!(m, |k| proper_time(time: Any, distance: Any) = (time.squared() - (distance / k.c()).squared()).sqrt());
}

fn energy(m: &mut Module) {
    formula!(m, |k| rest_energy(mass: NotNegative) = mass * k.c().squared());
    formula!(m, |k| total_energy(mass: NotNegative, speed: BelowLight) = mass * k.c().squared() / slowing(&speed, &k));
    formula!(m, |k| kinetic_energy(mass: NotNegative, speed: BelowLight)
        = excess((speed / k.c()).squared(), &k) * mass * k.c().squared());
    formula!(m, |k| momentum(mass: NotNegative, velocity: BelowLight) = mass * &velocity / slowing(&velocity, &k));
    formula!(m, |k| energy_from_momentum(mass: NotNegative, momentum: Any)
        = ((momentum * k.c()).squared() + (mass * k.c().squared()).squared()).sqrt());
}

fn horizon(mass: &Quantity, k: &Constants) -> Quantity {
    2.0 * k.big_g() * mass / k.c().squared()
}

fn gravity(m: &mut Module) {
    formula!(m, |k| schwarzschild_radius(mass: NotNegative) = horizon(&mass, &k));
    formula!(m, |k| photon_sphere_radius(mass: NotNegative) = 1.5 * horizon(&mass, &k));
    formula!(m, |k| innermost_stable_orbit(mass: NotNegative) = 3.0 * horizon(&mass, &k));
    formula!(m, |k| gravitational_time_dilation(far_time: Any, mass: NotNegative, radius: Positive) = {
        let horizon = horizon(&mass, &k);
        far_time * (1.0 - &horizon / radius.only_above(&horizon, INSIDE)).sqrt()
    });
    formula!(m, |k| gravitational_redshift(mass: NotNegative, radius: Positive) = {
        let horizon = horizon(&mass, &k);
        excess(&horizon / radius.only_above(&horizon, INSIDE), &k)
    });
    formula!(m, |k| light_deflection(mass: NotNegative, distance: Positive) = 4.0 * k.big_g() * mass / (k.c().squared() * distance));
    formula!(m, |k| orbit_precession(mass: NotNegative, semi_major_axis: Positive, eccentricity: Eccentricity)
        = 6.0 * k.pi() * k.big_g() * mass / (k.c().squared() * semi_major_axis * (1.0 - eccentricity.squared())));
}

#[cfg(test)]
mod tests {
    use super::super::tests::{close, close_list, latex_contains, refuses, same_with_symbols};

    #[test]
    fn matches_known_values() {
        let c = 299_792_458.0;
        for (code, expected) in [("rel::beta(Const::c / 2)", 0.5),
                                 ("rel::lorentz_factor(0.6 * Const::c)", 1.25),
                                 ("rel::lorentz_factor(-0.8 * Const::c)", 5.0 / 3.0),
                                 ("rel::lorentz_factor(0)", 1.0),
                                 ("rel::speed_from_lorentz_factor(1.25)", 0.6 * c),
                                 ("rel::rapidity(0.6 * Const::c)", std::f64::consts::LN_2),
                                 ("rel::add_velocities(0.5 * Const::c, 0.5 * Const::c)", 0.8 * c),
                                 ("rel::add_velocities(Const::c, 0.3 * Const::c)", c),
                                 ("rel::doppler_shift(100, 0.6 * Const::c)", 50.0),
                                 ("rel::doppler_shift(100, -0.6 * Const::c)", 200.0),
                                 ("rel::redshift(0.6 * Const::c)", 1.0),
                                 ("rel::time_dilation(10, 0.6 * Const::c)", 12.5),
                                 ("rel::length_contraction(10, 0.6 * Const::c)", 8.0),
                                 ("rel::lorentz_transform(1, 0, 0.6 * Const::c).time", 1.25),
                                 ("rel::lorentz_transform(1, 0, 0.6 * Const::c).position", -0.75 * c),
                                 ("rel::interval_squared(1, 0)", c * c),
                                 ("rel::proper_time(5, 3 * Const::c)", 4.0),
                                 ("rel::rest_energy(1)", c * c),
                                 ("rel::total_energy(1, 0.6 * Const::c)", 1.25 * c * c),
                                 ("rel::kinetic_energy(1, 0.6 * Const::c)", 0.25 * c * c),
                                 ("rel::momentum(1, 0.6 * Const::c)", 0.75 * c),
                                 ("rel::energy_from_momentum(4, 3 * Const::c)", 5.0 * c * c),
                                 ("rel::schwarzschild_radius(Const::M_sun)", 2953.25),
                                 ("rel::photon_sphere_radius(Const::M_sun)", 1.5 * 2953.25),
                                 ("rel::innermost_stable_orbit(Const::M_sun)", 3.0 * 2953.25),
                                 ("rel::gravitational_time_dilation(1, Const::M_sun, rel::schwarzschild_radius(Const::M_sun) * 4 / 3)", 0.5),
                                 ("rel::gravitational_redshift(Const::M_sun, rel::schwarzschild_radius(Const::M_sun) * 4 / 3)", 1.0),
                                 ("rel::gravitational_redshift(Const::M_sun, 6.957e8)", 2.1225e-6)]
        {
            close(code, expected, 1e-4);
        }
        // 1.75 arcseconds at the edge of the Sun, and Mercury's 43 arcseconds in a century.
        close("rel::light_deflection(Const::M_sun, 6.957e8) * 180 * 3600 / PI()", 1.7517, 1e-3);
        close("rel::orbit_precession(Const::M_sun, 5.7909e10, 0.2056) * 180 * 3600 / PI() * 36525 / 87.969", 42.98, 1e-3);
    }

    #[test]
    fn small_effects_keep_their_digits() {
        close("rel::kinetic_energy(2, 1)", 1.0, 1e-9);
        close("rel::redshift(3)", 1.000_692_286e-8, 1e-8);
        close("rel::gravitational_redshift(1, 1)", 7.4261e-28, 1e-4);
    }

    #[test]
    fn works_on_lists_and_symbols() {
        close_list("rel::lorentz_factor([0, 0.6 * Const::c])", &[1.0, 1.25]);
        latex_contains("rel::lorentz_factor(sym(\"v\"))", &["\\sqrt", "v^{2}", "c^{2}"]);
        latex_contains("rel::schwarzschild_radius(sym(\"M\"))", &["G", "M", "c^{2}"]);
        same_with_symbols("rel::lorentz_factor", &[("v", 1e8)]);
        same_with_symbols("rel::kinetic_energy", &[("m", 2.0), ("v", 1e8)]);
        same_with_symbols("rel::redshift", &[("v", 1e8)]);
        same_with_symbols("rel::rapidity", &[("v", 1e8)]);
        same_with_symbols("rel::gravitational_redshift", &[("M", 2e30), ("r", 1e4)]);
        same_with_symbols("rel::orbit_precession", &[("M", 2e30), ("a", 5.8e10), ("e", 0.2)]);
    }

    #[test]
    fn refuses_what_cannot_be() {
        refuses("rel::lorentz_factor(4e8)", "`speed` must be slower than light, 299792458 m/s, not 400000000");
        refuses("rel::lorentz_factor([0, Const::c])", "slower than light");
        refuses("rel::add_velocities(4e8, 0)", "at most the speed of light");
        refuses("rel::speed_from_lorentz_factor(0.5)", "`gamma` must be 1 or more");
        refuses("rel::gravitational_time_dilation(1, Const::M_sun, 1000)", "outside the event horizon");
        refuses("rel::gravitational_redshift(Const::M_sun, [1e9, 1000])", "outside the event horizon");
        refuses("rel::orbit_precession(1, 1, 1)", "`eccentricity` must be from 0");
        refuses("rel::proper_time(1, 2 * Const::c)", "has no answer");
    }
}
