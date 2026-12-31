//! Reduced, baffled orthotropic panel. All dimensions and losses are hypotheses,
//! not measurements of an instrument. A common scalar bridge and a separate
//! key-bed terminal excite the same modes. Only normal motion is represented.
//! Radiation is an observation. Acoustic loading is lumped into modal damping.
pub mod ports;
use std::f64::consts::{PI, TAU};

const X: f64 = 1.48;
const Y: f64 = 1.17;
const DENSITY: f64 = 5.65;
const MASS: f64 = X * Y * DENSITY / 4.;
const N: usize = if cfg!(fine) { 25 } else { 9 };
#[cfg(fine)]
const XEDGE: [f64; 6] = [0., 0.18, 0.39, 0.60, 0.82, 1.];
#[cfg(fine)]
const YEDGE: [f64; 6] = [0., 0.195, 0.42, 0.61, 0.81, 1.];
#[cfg(not(fine))]
const XEDGE: [f64; 4] = [0., 0.21, 0.60, 1.];
#[cfg(not(fine))]
const YEDGE: [f64; 4] = [0., 0.29, 0.68, 1.];

struct Mode {
    // Scaled displacement x = omega_warped * displacement, velocity v
    x: f64,
    v: f64,
    t: f64,
    r: f64,
    half: f64,
    g: f64,
    shape: [f64; 4],
    bed: f64,
    area: [f64; N],
    #[cfg(test)]
    loss: f64,
}

struct Ray {
    patch: usize,
    ear: usize,
    delay: usize,
    a: f64,
    b: f64,
}

pub struct Board {
    dt: f64,
    modes: Vec<Mode>,
    admittance: f64,
    previous: [f64; N],
    history: Vec<[f64; N]>,
    write: usize,
    rays: Vec<Ray>,
    #[cfg(test)]
    heat: f64,
    #[cfg(test)]
    bed_velocity: f64,
}

fn centre(i: usize) -> (f64, f64) {
    let (j, k) = (i % (XEDGE.len() - 1), i / (XEDGE.len() - 1));
    (
        X * (XEDGE[j] + XEDGE[j + 1]) * 0.5,
        Y * (YEDGE[k] + YEDGE[k + 1]) * 0.5,
    )
}

// Integrate each signed mode shape across each patch exactly. The distance
// is evaluated at its centre, so the high-frequency directivity is approximate.
fn areas(kx: f64, ky: f64) -> [f64; N] {
    let integral = |k: f64, u: f64, v: f64| ((k * u).cos() - (k * v).cos()) / k;
    std::array::from_fn(|i| {
        let (j, k) = (i % (XEDGE.len() - 1), i / (XEDGE.len() - 1));
        integral(kx, XEDGE[j] * X, XEDGE[j + 1] * X) * integral(ky, YEDGE[k] * Y, YEDGE[k + 1] * Y)
    })
}

impl Board {
    #[cfg(test)]
    pub fn new(sr: f64, key: u8, reflect: bool) -> Self {
        Self::plate(sr, key, reflect, false, false)
    }
    pub fn plate(sr: f64, key: u8, reflect: bool, rib: bool, dense: bool) -> Self {
        assert!(sr >= 44100. && (21..=108).contains(&key));
        let k = key as f64 - 60.;
        let (bx, by) = (0.697 + 0.012 * k, 0.622 - 0.010 * k);
        let mut spectrum = Vec::new();
        for i in 1..54 {
            for j in 1..54 {
                let (a, b) = (PI * i as f64 / X, PI * j as f64 / Y);
                let f = (62_f64.powi(2)
                    + (1680. * a.powi(4) + 1420. * a * a * b * b + 510. * b.powi(4))
                        / (DENSITY * TAU * TAU))
                    .sqrt();
                if f < 9150. {
                    spectrum.push((f, a, b));
                }
            }
        }
        spectrum.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut modes = Vec::new();
        let mut admittance = 0.;
        for (i, (f, a, b)) in spectrum.into_iter().enumerate() {
            // Group upper modes by quadrature. Each representative has both
            // port and observation weights scaled by sqrt(group size).
            let stride = if dense || f < 1500. {
                1
            } else if f < 3700. {
                2
            } else {
                7
            };
            if i % stride != 0 {
                continue;
            }
            let mult = (stride as f64).sqrt();
            let t = (PI * f / sr).tan();
            let loss = (9. + 0.060 * f) / sr;
            let r = 1. / (1. + t * t + loss);
            // Finite bridge footprint and separate edge load.
            let width = if rib { 1.68 } else { 1. };
            let g = (if rib { 0.452 } else { 0.40 })
                * mult
                * (bx * a).sin()
                * (by * b).sin()
                * (-0.5 * width * width * ((0.028 * a).powi(2) + (0.014 * b).powi(2))).exp();
            let bed = mult
                * (bx * a).sin()
                * (0.115 * b).sin()
                * (-0.5 * ((0.055 * a).powi(2) + (0.032 * b).powi(2))).exp();
            admittance += r * g * g / (2. * MASS * sr);
            modes.push(Mode {
                x: 0.,
                v: 0.,
                t,
                r,
                half: 0.,
                g,
                shape: [f, a, b, mult],
                bed,
                area: areas(a, b).map(|x| x * mult),
                #[cfg(test)]
                loss,
            });
        }
        let mut rays = Vec::new();
        let mut max_delay = 0;
        for ear in 0..2 {
            let side = 2. * ear as f64 - 1.;
            let (mx, my, mz) = if cfg!(pair) {
                (0.82 + side * 0.067, 0.38 + side * 0.05, 0.24)
            } else {
                (0.66 + side * 0.185, 0.46 - 0.060 * side, 0.265)
            };
            for patch in 0..N {
                let (cx, cy) = centre(patch);
                let mut ray = |x: f64, z: f64, weight: f64| {
                    let distance = ((x - cx).powi(2) + (my - cy).powi(2) + z * z).sqrt();
                    let time = distance * sr / 343.;
                    let delay = time.floor() as usize;
                    let frac = time - delay as f64;
                    let amp = weight * sr * 1.20 / (TAU * distance);
                    rays.push(Ray {
                        patch,
                        ear,
                        delay,
                        a: amp * (1. - frac),
                        b: amp * frac,
                    });
                    max_delay = max_delay.max(delay);
                };
                ray(mx, mz, 1.);
                if reflect {
                    // First image in a tilted lid and underside image in the floor.
                    // Infinite mirrors. No rim shading, cavity or diffraction.
                    let slope = 0.58;
                    let d = (0.135 + slope * mx - mz) / (1. + slope * slope);
                    ray(mx - 2. * slope * d, mz + 2. * d, 0.49);
                    ray(mx, mz + 1.38, -0.53);
                }
            }
        }
        Self {
            dt: 1. / sr,
            modes,
            admittance,
            previous: [0.; N],
            history: vec![[0.; N]; (max_delay + 2).next_power_of_two()],
            write: 0,
            rays,
            #[cfg(test)]
            heat: 0.,
            #[cfg(test)]
            bed_velocity: 0.,
        }
    }

    /// Simultaneous midpoint termination: F = drive - impedance * V.
    /// Inputs in N, N s/m, N. Output is bridge velocity (m/s) and approximate Pa.
    pub fn step(&mut self, drive: f64, impedance: f64, bed: f64) -> (f64, [f64; 2]) {
        let mut free = 0.;
        let h = self.dt / (2. * MASS);
        for m in &mut self.modes {
            m.half = m.r * (m.v - m.t * m.x + h * m.bed * bed);
            free += m.g * m.half;
        }
        let force = (drive - impedance * free) / (1. + self.admittance * impedance);
        let bridge = free + self.admittance * force;
        let mut flux = [0.; N];
        #[cfg(test)]
        {
            self.bed_velocity = 0.;
        }
        for m in &mut self.modes {
            let v = m.half + m.r * h * m.g * force;
            m.x += 2. * m.t * v;
            m.v = 2. * v - m.v;
            #[cfg(test)]
            {
                self.heat += 2. * MASS * m.loss * v * v;
                self.bed_velocity += v * m.bed;
            }
            for (p, a) in flux.iter_mut().zip(&m.area) {
                *p += v * a;
            }
        }
        (bridge, self.listen(flux))
    }
    fn listen(&mut self, flux: [f64; N]) -> [f64; 2] {
        let mask = self.history.len() - 1;
        self.history[self.write] = std::array::from_fn(|i| flux[i] - self.previous[i]);
        self.previous = flux;
        let mut output = [0.; 2];
        for ray in &self.rays {
            let t = self.write.wrapping_sub(ray.delay);
            output[ray.ear] += ray.a * self.history[t & mask][ray.patch]
                + ray.b * self.history[t.wrapping_sub(1) & mask][ray.patch];
        }
        self.write = (self.write + 1) & mask;
        output
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn work_identity() {
        for sr in [44100., 48000., 96000., 192000.] {
            let mut b = Board::new(sr, 68, true);
            let mut energy = 0.;
            let mut peak = 0.0_f64;
            for i in 0..6000 {
                let drive = if i < 2400 {
                    (TAU * 415.3 * i as f64 / sr).sin()
                } else {
                    0.
                };
                let bed = if i < 30 { 0.4 } else { 0. };
                let z = if i < 1300 { 30. } else { 235. };
                let (v, p) = b.step(drive, z, bed);
                energy += ((drive - z * v) * v + bed * b.bed_velocity) / sr;
                let stored = b
                    .modes
                    .iter()
                    .map(|m| MASS * 0.5 * (m.x * m.x + m.v * m.v))
                    .sum::<f64>();
                assert!((stored + b.heat - energy).abs() < 1e-16 + 1e-9 * energy.abs());
                assert!(p.iter().all(|x| x.is_finite()));
                peak = peak.max(p[0].abs());
            }
            assert!(peak > 0.);
        }
    }

    #[test]
    fn reflection_only_changes_observation() {
        let mut a = Board::new(48000., 60, false);
        let mut b = Board::new(48000., 60, true);
        let mut difference = 0.;
        for i in 0..2000 {
            let drive = if i == 0 { 1. } else { 0. };
            let (v, p) = a.step(drive, 10., 0.);
            let (w, q) = b.step(drive, 10., 0.);
            assert_eq!(v, w);
            difference += (p[1] - q[1]).abs();
        }
        assert!(difference > 0.);
    }
}
