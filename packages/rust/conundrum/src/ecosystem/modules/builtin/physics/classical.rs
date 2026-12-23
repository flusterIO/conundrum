//! `import "classical_physics" as physics;`: mechanics, gravity and waves.

use rhai::{Module, Shared};

use super::{formula, quantity};
use quantity::Quantity;

pub(crate) fn module() -> Shared<Module> {
    let mut m = Module::new();
    m.set_id("classical_physics");
    motion(&mut m);
    forces(&mut m);
    energy(&mut m);
    rotation(&mut m);
    oscillation(&mut m);
    gravity(&mut m);
    waves(&mut m);
    m.build_index();
    m.into()
}

fn motion(m: &mut Module) {
    formula!(m, |_| velocity(initial_velocity: Any, acceleration: Any, time: Any) = initial_velocity + acceleration * time);
    formula!(m, |_| displacement(initial_velocity: Any, acceleration: Any, time: Any)
        = initial_velocity * &time + acceleration * time.squared() / 2.0);
    formula!(m, |_| final_speed(initial_speed: NotNegative, acceleration: Any, distance: Any)
        = (initial_speed.squared() + 2.0 * acceleration * distance).sqrt());

    // On level ground, without air.
    let range = |speed: Quantity, angle: Quantity, g: Quantity| speed.squared() * (2.0 * angle).sin() / g;
    formula!(m, |k| projectile_range(speed: NotNegative, angle: Any) = range(speed, angle, k.g()));
    formula!(m, |_| projectile_range(speed: NotNegative, angle: Any, gravity: Positive) = range(speed, angle, gravity));
    let height = |speed: Quantity, angle: Quantity, g: Quantity| speed.squared() * angle.sin().squared() / (2.0 * g);
    formula!(m, |k| projectile_height(speed: NotNegative, angle: Any) = height(speed, angle, k.g()));
    formula!(m, |_| projectile_height(speed: NotNegative, angle: Any, gravity: Positive) = height(speed, angle, gravity));
    let time = |speed: Quantity, angle: Quantity, g: Quantity| 2.0 * speed * angle.sin() / g;
    formula!(m, |k| projectile_time(speed: NotNegative, angle: Any) = time(speed, angle, k.g()));
    formula!(m, |_| projectile_time(speed: NotNegative, angle: Any, gravity: Positive) = time(speed, angle, gravity));
    let position = |speed: Quantity, angle: Quantity, time: Quantity, g: Quantity| {
        [("x", &speed * angle.cos() * &time), ("y", speed * angle.sin() * &time - g * time.squared() / 2.0)]
    };
    formula!(m, |k| projectile_position(speed: NotNegative, angle: Any, time: Any) = position(speed, angle, time, k.g()));
    formula!(m, |_| projectile_position(speed: NotNegative, angle: Any, time: Any, gravity: Positive) = position(speed, angle, time, gravity));
}

fn forces(m: &mut Module) {
    formula!(m, |_| force(mass: NotNegative, acceleration: Any) = mass * acceleration);
    formula!(m, |k| weight(mass: NotNegative) = mass * k.g());
    formula!(m, |_| weight(mass: NotNegative, gravity: Any) = mass * gravity);
    formula!(m, |_| friction(coefficient: NotNegative, normal_force: NotNegative) = coefficient * normal_force);
    formula!(m, |_| centripetal_force(mass: NotNegative, speed: Any, radius: Positive) = mass * speed.squared() / radius);
    formula!(m, |_| drag_force(density: NotNegative, speed: NotNegative, drag_coefficient: NotNegative, area: NotNegative)
        = density * speed.squared() * drag_coefficient * area / 2.0);
    let terminal = |mass: Quantity, density: Quantity, coefficient: Quantity, area: Quantity, g: Quantity| {
        (2.0 * mass * g / (density * coefficient * area)).sqrt()
    };
    formula!(m, |k| terminal_speed(mass: NotNegative, density: Positive, drag_coefficient: Positive, area: Positive)
        = terminal(mass, density, drag_coefficient, area, k.g()));
    formula!(m, |_| terminal_speed(mass: NotNegative, density: Positive, drag_coefficient: Positive, area: Positive, gravity: Positive)
        = terminal(mass, density, drag_coefficient, area, gravity));
}

fn energy(m: &mut Module) {
    formula!(m, |_| kinetic_energy(mass: NotNegative, speed: Any) = mass * speed.squared() / 2.0);
    formula!(m, |k| potential_energy(mass: NotNegative, height: Any) = mass * k.g() * height);
    formula!(m, |_| potential_energy(mass: NotNegative, height: Any, gravity: Any) = mass * gravity * height);
    formula!(m, |_| work(force: Any, distance: Any) = force * distance);
    formula!(m, |_| work(force: Any, distance: Any, angle: Any) = force * distance * angle.cos());
    formula!(m, |_| power(energy: Any, time: Positive) = energy / time);
    formula!(m, |_| momentum(mass: NotNegative, velocity: Any) = mass * velocity);
    formula!(m, |_| impulse(force: Any, time: Any) = force * time);

    // Along a line.
    formula!(m, |_| elastic_collision(mass1: Positive, velocity1: Any, mass2: Positive, velocity2: Any) = {
        let total = &mass1 + &mass2;
        let after = |m1: &Quantity, v1: &Quantity, m2: &Quantity, v2: &Quantity| ((m1 - m2) * v1 + 2.0 * m2 * v2) / &total;
        [("velocity1", after(&mass1, &velocity1, &mass2, &velocity2)), ("velocity2", after(&mass2, &velocity2, &mass1, &velocity1))]
    });
    formula!(m, |_| inelastic_collision(mass1: Positive, velocity1: Any, mass2: Positive, velocity2: Any)
        = (&mass1 * velocity1 + &mass2 * velocity2) / (mass1 + mass2));
}

fn rotation(m: &mut Module) {
    formula!(m, |_| torque(force: Any, radius: Any) = force * radius);
    formula!(m, |_| torque(force: Any, radius: Any, angle: Any) = force * radius * angle.sin());
    formula!(m, |_| angular_momentum(inertia: NotNegative, angular_velocity: Any) = inertia * angular_velocity);
    formula!(m, |_| rotational_energy(inertia: NotNegative, angular_velocity: Any) = inertia * angular_velocity.squared() / 2.0);
    formula!(m, |_| point_inertia(mass: NotNegative, radius: NotNegative) = mass * radius.squared());
    formula!(m, |_| disk_inertia(mass: NotNegative, radius: NotNegative) = mass * radius.squared() / 2.0);
    formula!(m, |_| sphere_inertia(mass: NotNegative, radius: NotNegative) = 2.0 * mass * radius.squared() / 5.0);
    formula!(m, |_| shell_inertia(mass: NotNegative, radius: NotNegative) = 2.0 * mass * radius.squared() / 3.0);
    formula!(m, |_| rod_inertia(mass: NotNegative, length: NotNegative) = mass * length.squared() / 12.0);
}

fn oscillation(m: &mut Module) {
    formula!(m, |_| spring_force(stiffness: NotNegative, displacement: Any) = -(stiffness * displacement));
    formula!(m, |_| spring_energy(stiffness: NotNegative, displacement: Any) = stiffness * displacement.squared() / 2.0);
    formula!(m, |k| spring_period(mass: NotNegative, stiffness: Positive) = 2.0 * k.pi() * (mass / stiffness).sqrt());
    formula!(m, |k| pendulum_period(length: NotNegative) = 2.0 * k.pi() * (length / k.g()).sqrt());
    formula!(m, |k| pendulum_period(length: NotNegative, gravity: Positive) = 2.0 * k.pi() * (length / gravity).sqrt());
    formula!(m, |_| oscillation(amplitude: Any, angular_frequency: Any, time: Any) = amplitude * (angular_frequency * time).cos());
    formula!(m, |_| oscillation(amplitude: Any, angular_frequency: Any, time: Any, phase: Any)
        = amplitude * (angular_frequency * time + phase).cos());
}

fn gravity(m: &mut Module) {
    formula!(m, |k| gravitational_force(mass1: NotNegative, mass2: NotNegative, distance: Positive)
        = k.big_g() * mass1 * mass2 / distance.squared());
    formula!(m, |k| gravitational_field(mass: NotNegative, distance: Positive) = k.big_g() * mass / distance.squared());
    formula!(m, |k| gravitational_energy(mass1: NotNegative, mass2: NotNegative, distance: Positive)
        = -(k.big_g() * mass1 * mass2 / distance));
    formula!(m, |k| escape_speed(mass: NotNegative, radius: Positive) = (2.0 * k.big_g() * mass / radius).sqrt());
    formula!(m, |k| orbital_speed(mass: NotNegative, radius: Positive) = (k.big_g() * mass / radius).sqrt());
    formula!(m, |k| orbital_period(mass: Positive, radius: Positive) = 2.0 * k.pi() * (radius.cubed() / (k.big_g() * mass)).sqrt());
}

fn waves(m: &mut Module) {
    formula!(m, |_| wave_speed(frequency: NotNegative, wavelength: NotNegative) = frequency * wavelength);
    formula!(m, |_| string_wave_speed(tension: NotNegative, mass_per_length: Positive) = (tension / mass_per_length).sqrt());
    // Speeds are toward the other, and slower than the wave.
    formula!(m, |_| doppler_shift(frequency: NotNegative, wave_speed: Positive, source_speed: Any, observer_speed: Any) = {
        const TOO_FAST: &str = "`doppler_shift` needs a source and an observer that are slower than the wave.";
        let source_speed = -(-source_speed).only_above(&-wave_speed.clone(), TOO_FAST);
        let observer_speed = observer_speed.only_above(&-wave_speed.clone(), TOO_FAST);
        frequency * (&wave_speed + observer_speed) / (wave_speed - source_speed)
    });
}

#[cfg(test)]
mod tests {
    use super::super::tests::{close, close_list, latex_contains, refuses, same_with_symbols};

    #[test]
    fn matches_known_values() {
        for (code, expected) in [("p::kinetic_energy(1, 3)", 4.5),
                                 ("p::velocity(2, 3, 4)", 14.0),
                                 ("p::displacement(2, 3, 4)", 32.0),
                                 ("p::final_speed(3, 2, 4)", 5.0),
                                 ("p::projectile_range(20, PI() / 4)", 400.0 / 9.80665),
                                 ("p::projectile_range(20, PI() / 4, 10)", 40.0),
                                 ("p::projectile_height(20, PI() / 2, 10)", 20.0),
                                 ("p::projectile_time(20, PI() / 2, 10)", 4.0),
                                 ("p::projectile_position(20, PI() / 2, 1, 10).y", 15.0),
                                 ("p::force(2, -3)", -6.0),
                                 ("p::weight(10)", 98.0665),
                                 ("p::weight(10, 1.62)", 16.2),
                                 ("p::friction(0.5, 10)", 5.0),
                                 ("p::centripetal_force(2, 3, 6)", 3.0),
                                 ("p::drag_force(1, 2, 3, 4)", 24.0),
                                 ("p::terminal_speed(2, 1, 1, 1, 9)", 6.0),
                                 ("p::potential_energy(2, 3, 10)", 60.0),
                                 ("p::work(2, 3)", 6.0),
                                 ("p::work(2, 3, PI() / 3)", 3.0),
                                 ("p::power(10, 4)", 2.5),
                                 ("p::momentum(2, -3)", -6.0),
                                 ("p::impulse(2, 3)", 6.0),
                                 ("p::elastic_collision(1, 5, 1, 0).velocity2", 5.0),
                                 ("p::elastic_collision(2, 3, 1, 0).velocity1", 1.0),
                                 ("p::elastic_collision(2, 3, 1, 0).velocity2", 4.0),
                                 ("p::inelastic_collision(2, 3, 1, 0)", 2.0),
                                 ("p::torque(2, 3)", 6.0),
                                 ("p::torque(2, 3, PI() / 6)", 3.0),
                                 ("p::angular_momentum(2, 3)", 6.0),
                                 ("p::rotational_energy(2, 3)", 9.0),
                                 ("p::point_inertia(2, 3)", 18.0),
                                 ("p::disk_inertia(2, 3)", 9.0),
                                 ("p::sphere_inertia(5, 1)", 2.0),
                                 ("p::shell_inertia(3, 1)", 2.0),
                                 ("p::rod_inertia(12, 2)", 4.0),
                                 ("p::spring_force(2, 3)", -6.0),
                                 ("p::spring_energy(2, 3)", 9.0),
                                 ("p::spring_period(1, 4)", std::f64::consts::PI),
                                 ("p::pendulum_period(1)", 2.006409),
                                 ("p::pendulum_period(10, 10)", std::f64::consts::TAU),
                                 ("p::oscillation(2, PI(), 1)", -2.0),
                                 ("p::oscillation(2, PI(), 1, PI())", 2.0),
                                 ("p::gravitational_field(Const::M_earth, Const::R_earth)", 9.798),
                                 ("p::gravitational_force(1, 1, 1)", 6.6743e-11),
                                 ("p::gravitational_energy(1, 1, 2)", -3.33715e-11),
                                 ("p::escape_speed(Const::M_earth, Const::R_earth)", 11_180.0),
                                 ("p::orbital_speed(Const::M_earth, Const::R_earth)", 7_905.4),
                                 // A year, from the distance to the Sun.
                                 ("p::orbital_period(Const::M_sun, 1.495978707e11)", 3.1558e7),
                                 ("p::wave_speed(440, 0.78)", 343.2),
                                 ("p::string_wave_speed(100, 0.01)", 100.0),
                                 ("p::doppler_shift(100, 340, 34, 0)", 111.1111),
                                 ("p::doppler_shift(100, 340, 0, 34)", 110.0)]
        {
            close(code, expected, 1e-4);
        }
    }

    #[test]
    fn works_on_lists_and_symbols() {
        close_list("p::kinetic_energy(2, [1, 2, 3])", &[1.0, 4.0, 9.0]);
        close_list("p::momentum([1, 2], [3, 4])", &[3.0, 8.0]);
        latex_contains("p::kinetic_energy(sym(\"m\"), sym(\"v\"))", &["m", "v^{2}", "2"]);
        latex_contains("p::escape_speed(sym(\"M\"), sym(\"r\"))", &["\\sqrt", "G", "M", "r"]);
        latex_contains("p::weight(sym(\"m\"))", &["g", "m"]);
        latex_contains("p::pendulum_period(sym(\"L\"))", &["\\pi", "\\sqrt", "L", "g"]);
        same_with_symbols("p::escape_speed", &[("M", 5.97e24), ("r", 6.4e6)]);
        same_with_symbols("p::orbital_period", &[("M", 2e30), ("r", 1.5e11)]);
        same_with_symbols("p::projectile_range", &[("v", 20.0), ("a", 0.6)]);
        same_with_symbols("p::doppler_shift", &[("f", 100.0), ("w", 340.0), ("s", 30.0), ("o", 10.0)]);
    }

    #[test]
    fn refuses_what_cannot_be() {
        refuses("p::kinetic_energy(-1, 3)", "`mass` must be 0 or more, not -1");
        refuses("p::kinetic_energy(1, \"fast\")", "`speed` needs a number, a list of numbers or a symbol");
        refuses("p::kinetic_energy([1, 2], [1, 2, 3])", "same length");
        refuses("p::kinetic_energy([1, 2], sym(\"v\"))", "A list and a symbol");
        refuses("p::kinetic_energy([1, \"two\"], 1)", "needs numbers");
        refuses("p::centripetal_force(1, 1, 0)", "`radius` must be above 0");
        refuses("p::final_speed(1, -2, 4)", "has no answer");
        refuses("p::doppler_shift(100, 340, 340, 0)", "slower than the wave");
        refuses("p::doppler_shift(100, 340, 0, -400)", "slower than the wave");
        refuses("p::momentum(1, 1e999)", "ordinary number");
    }
}
