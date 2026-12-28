//! Two strings sharing one impulse, represented by mean and half-difference.
//! An offline, single-mode experiment. No keyboard or panel feedback yet.
use std::f64::consts::TAU;

#[derive(Clone, Copy, Default)]
struct Motion {
    x: f64,
    v: f64,
}

impl Motion {
    // Same damped, semi-implicit update as the keyboard string modes.
    fn step(&mut self, dt: f64, decay: f64, acceleration: f64) {
        self.v = (self.v + dt * acceleration) / (1. + 2. * dt * decay);
        self.x += dt * self.v;
    }
}

struct Pair {
    mean: Motion,
    difference: Motion,
    stiffness: f64,
    coupling: f64,
}

impl Pair {
    fn new(low: f64, high: f64) -> Self {
        let a = (TAU * low).powi(2);
        let b = (TAU * high).powi(2);
        Self {
            mean: Motion::default(),
            difference: Motion::default(),
            stiffness: (a + b) / 2.,
            coupling: (b - a) / 2.,
        }
    }

    fn step(&mut self, dt: f64, decay: f64, drive: f64) {
        // Evaluate both accelerations before advancing either coordinate.
        // Half the total force on half the mass gives the same acceleration.
        let x = self.mean.x;
        let y = self.difference.x;
        let a = drive - self.stiffness * x - self.coupling * y;
        let b = -self.stiffness * y - self.coupling * x;
        self.mean.step(dt, decay, a);
        self.difference.step(dt, decay, b);
    }
}

fn frequencies(key: u8, cents: f64) -> (f64, f64) {
    let center = 440. * 2f64.powf((f64::from(key) - 69.) / 12.);
    let spread = 2f64.powf(cents / 2400.);
    (center / spread, center * spread)
}

fn first_minimum(key: u8, cents: f64, rate: u32) -> (f64, f64) {
    let (low, high) = frequencies(key, cents);
    let mut pair = Pair::new(low, high);
    let dt = 1. / f64::from(rate);
    let omega = pair.stiffness.sqrt();
    let decay = 0.60 + 0.007 + 0.00005 * omega;
    // Mean oscillator energy suppresses the carrier zeros. Remove the known
    // decay only in this diagnostic, never from the simulated state.
    let mut minimum = f64::INFINITY;
    let mut time = 0.;
    let expected = 0.5 / (high - low);
    for i in 0..(1.8 * expected / dt).ceil() as usize {
        let drive = if i == 0 { 1. / dt } else { 0. };
        pair.step(dt, decay, drive);
        let t = (i + 1) as f64 * dt;
        let energy =
            (pair.mean.v.powi(2) + pair.stiffness * pair.mean.x.powi(2)) * (2. * decay * t).exp();
        if energy < minimum {
            minimum = energy;
            time = t;
        }
    }
    (time, expected)
}

fn main() {
    for key in [60, 69, 72] {
        let (actual, expected) = first_minimum(key, 2., 192000);
        println!(
            "MIDI {key}, 2 cents: first beat minimum {actual:.6} s, predicted {expected:.6} s"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_unison_matches_one_string() {
        let mut pair = Pair::new(440., 440.);
        let mut one = Motion::default();
        let dt = 1. / 192000.;
        for i in 0..192000 {
            let impulse = if i == 0 || i == 50101 { 1. / dt } else { 0. };
            one.step(dt, 0.75, impulse - (TAU * 440.).powi(2) * one.x);
            pair.step(dt, 0.75, impulse);
            assert_eq!(one.x, pair.mean.x);
            assert_eq!(one.v, pair.mean.v);
            assert_eq!(pair.difference.x, 0.);
            assert_eq!(pair.difference.v, 0.);
        }
    }

    #[test]
    fn same_as_two_independent_strings_during_restrike_and_damping() {
        let (lo, hi) = frequencies(69, 2.);
        let mut pair = Pair::new(lo, hi);
        let mut low = Motion::default();
        let mut high = Motion::default();
        let dt = 1. / 192000.;
        for i in 0..384000 {
            let drive = if i == 0 || i == 131072 { 1. / dt } else { 0. };
            let decay = if i < 300000 { 0.75 } else { 50.75 };
            low.step(dt, decay, drive - (TAU * lo).powi(2) * low.x);
            high.step(dt, decay, drive - (TAU * hi).powi(2) * high.x);
            pair.step(dt, decay, drive);
            for (sign, direct) in [(-1., low), (1., high)] {
                assert!((pair.mean.v + sign * pair.difference.v - direct.v).abs() < 1e-9);
                assert!((pair.mean.x + sign * pair.difference.x - direct.x).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn first_beat_follows_the_frequency_difference() {
        for rate in [176400, 192000] {
            for key in [60, 69, 72] {
                for cents in [1., 2., 4.] {
                    let (actual, expected) = first_minimum(key, cents, rate);
                    assert!(
                        (actual - expected).abs() < 0.002,
                        "{key} {cents} {actual} {expected}"
                    );
                }
            }
        }
    }
}
