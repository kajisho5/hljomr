//! Static, control-rate geometry. Metres, +x right, +z forward, +h up.
//! Pressure ratios in low/mid/high bands. No renderer or instrument dependency.
#![cfg_attr(not(target_arch = "wasm32"), forbid(unsafe_code))]
#[cfg(target_arch = "wasm32")]
mod web;

pub type Bands = [f64; 3];
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub z: f64,
    pub h: f64,
}
impl Point {
    pub fn distance(self, p: Self) -> f64 {
        ((self.x - p.x).powi(2) + (self.z - p.z).powi(2) + (self.h - p.h).powi(2)).sqrt()
    }
    fn valid(self) -> bool {
        [self.x, self.z, self.h].iter().all(|v| v.abs() <= 10000.)
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Posture {
    Seated,
    Standing,
    Listening,
}
#[derive(Clone, Copy, Debug)]
pub enum Clothing {
    Light,
    Regular,
    Heavy,
}
#[derive(Clone, Copy, Debug)]
pub struct Person {
    /// Floor at the centre of the chair or stance.
    pub floor: Point,
    pub yaw_deg: f64,
    pub lean_deg: f64,
    pub height: f64,
    pub shoulders: f64,
    pub posture: Posture,
    pub clothing: Clothing,
}
impl Default for Person {
    fn default() -> Self {
        Self {
            floor: Point::default(),
            yaw_deg: 0.,
            lean_deg: 0.,
            height: 1.70,
            shoulders: 0.44,
            posture: Posture::Seated,
            clothing: Clothing::Regular,
        }
    }
}
#[derive(Clone, Copy, Debug)]
struct Part {
    centre: Point,
    radii: [f64; 3],
}
/// Scattering centres are ordered torso, head, arms. A fourth ellipsoid
/// represents the lower body for occlusion only.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    parts: [Part; 4],
    right: f64,
    forward: f64,
    area: f64,
    cloth: Bands,
    absorption: Bands,
    playing: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Path {
    pub centre: Point,
    pub metres: f64,
    /// Apply receiver directionality separately, retaining its sign.
    pub gain: Bands,
    pub cutoff_hz: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Trace {
    pub transmission: Bands,
    pub scatter: [Path; 3],
}
impl Person {
    pub fn prepare(self) -> Result<Body, &'static str> {
        if !self.floor.valid()
            || !self.yaw_deg.is_finite()
            || !(-25.0..=55.).contains(&self.lean_deg)
            || !(1.2..=2.25).contains(&self.height)
            || !(0.28..=0.7).contains(&self.shoulders)
        {
            return Err("invalid human geometry");
        }
        let (right, forward) = self.yaw_deg.rem_euclid(360.).to_radians().sin_cos();
        let (lean, up) = self.lean_deg.to_radians().sin_cos();
        let seated = matches!(self.posture, Posture::Seated);
        let playing = !matches!(self.posture, Posture::Listening);
        let s = self.height / 1.70;
        let hip = if seated { 0.53 * s } else { 0.91 * s };
        let part = |reach: f64, y: f64, radii| Part {
            centre: Point {
                x: self.floor.x + right * reach * s,
                z: self.floor.z + forward * reach * s,
                h: self.floor.h + y * s,
            },
            radii,
        };
        let w = self.shoulders;
        let arms = if playing {
            part(
                0.33 + 0.36 * lean,
                hip / s + if seated { 0.24 } else { -0.055 },
                [0.68 * w, 0.20 * s, 0.095 * s],
            )
        } else {
            part(0., hip / s + 0.08, [0.66 * w, 0.10 * s, 0.22 * s])
        };
        let parts = [
            part(
                0.275 * lean,
                hip / s + 0.275 * up,
                [w * 0.52, 0.14 * s, 0.33 * s],
            ),
            part(
                0.66 * lean + 0.045,
                hip / s + 0.66 * up,
                [0.098 * s, 0.115 * s, 0.13 * s],
            ),
            arms,
            part(
                if seated { 0.21 } else { 0. },
                0.48 * hip / s,
                [
                    w * 0.48,
                    if seated { 0.26 * s } else { 0.13 * s },
                    0.56 * hip,
                ],
            ),
        ];
        // Provisional diffuse-field areas and directional reflectances.
        // These are independent approximations, not a material measurement.
        let (cloth, absorption) = match self.clothing {
            Clothing::Light => ([0.90, 0.78, 0.64], [0.17, 0.31, 0.43]),
            Clothing::Regular => ([0.84, 0.65, 0.43], [0.22, 0.46, 0.60]),
            Clothing::Heavy => ([0.74, 0.46, 0.21], [0.29, 0.63, 0.83]),
        };
        let area = s * w / 0.44;
        let exposed = if seated { 1. } else { 1.14 };
        Ok(Body {
            parts,
            right,
            forward,
            area,
            cloth,
            absorption: absorption.map(|a| a * area * exposed),
            playing,
        })
    }
}
impl Body {
    /// Equivalent absorption in square metres. Count once per room, not per track.
    pub fn absorption(&self) -> Bands {
        self.absorption
    }
    fn coverage(&self, a: Point, b: Point) -> f64 {
        let mut coverage: f64 = 0.;
        for p in self.parts {
            let local = |q: Point| {
                let dx = q.x - p.centre.x;
                let dz = q.z - p.centre.z;
                [
                    (dx * self.forward - dz * self.right) / p.radii[0],
                    (dx * self.right + dz * self.forward) / p.radii[1],
                    (q.h - p.centre.h) / p.radii[2],
                ]
            };
            let start = local(a);
            let end = local(b);
            let mut length = 0.;
            let mut projection = 0.;
            for i in 0..3 {
                let d = end[i] - start[i];
                length += d * d;
                projection -= start[i] * d;
            }
            if length < 1e-14 {
                continue;
            }
            let t = (projection / length).clamp(0., 1.);
            let mut r2 = 0.;
            for i in 0..3 {
                r2 += (start[i] + t * (end[i] - start[i])).powi(2);
            }
            // The closest part dominates. Avoid counting overlapping parts twice.
            coverage = coverage.max((1. - r2).clamp(0., 1.));
        }
        coverage
    }
    fn shadow(&self, a: Point, b: Point) -> Bands {
        let c = self.coverage(a, b);
        std::array::from_fn(|i| 1. - c * [0.07, 0.31, 0.66][i] * (1.1 - 0.26 * self.cloth[i]))
    }
    pub fn transmission(&self, a: Point, b: Point) -> Result<Bands, &'static str> {
        if !a.valid() || !b.valid() {
            return Err("invalid segment");
        }
        Ok(self.shadow(a, b))
    }
    pub fn trace(&self, source: Point, receiver: Point) -> Result<Trace, &'static str> {
        let transmission = self.transmission(source, receiver)?;
        let scatter = std::array::from_fn(|i| {
            let p = self.parts[i].centre;
            let a = source.distance(p);
            let b = receiver.distance(p);
            let facing = |q: Point, d: f64| {
                let incidence =
                    ((q.x - p.x) * self.right + (q.z - p.z) * self.forward) / d.max(0.001);
                0.57 + 0.43 * incidence.abs().min(1.)
            };
            let direction = (facing(source, a) * facing(receiver, b)).sqrt();
            let strength = match i {
                0 => 0.135 * self.area * direction,
                1 => 0.039 * self.area.sqrt(),
                _ => 0.066 * self.area * direction * if self.playing { 1. } else { 0.46 },
            };
            let gain = std::array::from_fn(|j| {
                let reflect = match i {
                    0 => self.cloth[j],
                    1 => [0.29, 0.78, 0.91][j],
                    _ => [0.42, 0.93, 1.][j] * self.cloth[j],
                };
                strength * reflect / ((0.24 + a) * (0.24 + b))
            });
            Path {
                centre: p,
                metres: a + b,
                gain,
                cutoff_hz: [5700., 11000., 7800.][i],
            }
        });
        Ok(Trace {
            transmission,
            scatter,
        })
    }
}
