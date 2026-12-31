//! EXP-PNO-1819+. Independent offline research instrument, SI units.
mod action;
mod board;
mod field;
mod return_path;
mod notch;
mod hammer;
mod wire;
use std::{
    f64::consts::TAU,
    fs::File,
    io::{BufWriter, Write},
};
use wire::{Return, Wire, count, pitch};

// First axial mode driven by a local small-slope proxy for dynamic tension.
// No axial reaction on transverse propagation. This is a one-way diagnostic,
// not a conservative integration of the nonlinear string PDE.
struct Axial {
    a: f64,
    b: f64,
    c: f64,
    u: f64,
    v: f64,
    dc: f64,
    alpha: f64,
}
impl Axial {
    fn new(sr: f64, s: &Wire) -> Self {
        let hz = 5050. / (2. * s.length);
        let r = (-32. / sr).exp();
        Self {
            a: 2. * r * (TAU * hz / sr).cos(),
            b: -r * r,
            c: (1. - r) * 2.,
            u: 0.,
            v: 0.,
            dc: 0.,
            alpha: 1. - (-30. / sr).exp(),
        }
    }
    fn step(&mut self, s: &[Wire]) -> f64 {
        let strain = s
            .iter()
            .map(|v| 0.5 * (2. * v.arriving() / v.speed).powi(2))
            .sum::<f64>();
        let tension = 1.4e5 * strain;
        self.dc += self.alpha * (tension - self.dc);
        let t = tension - self.dc;
        let z = self.a * self.u + self.b * self.v + self.c * t;
        self.v = self.u;
        self.u = z;
        0.012 * t + 0.036 * z
    }
}

fn main() {
    let a: Vec<_> = std::env::args().collect();
    if a[5].split('+').any(|x| x == "field") {
        return field::run(&a);
    }
    let sr: u32 = a[2].parse().unwrap();
    let key: u8 = a[3].parse().unwrap();
    assert!([48000, 96000, 192000].contains(&sr) && (33..=84).contains(&key));
    let mode = a[5].as_str();
    let has = |s: &str| mode.split('+').any(|m| m == s);
    let s = sr as f64;
    let mut h = hammer::Hammer::new(s, key, a[6].parse().unwrap());
    let mut w: Vec<_> = (0..count(key))
        .map(|i| Wire::new(s, key, i, has("lock"), has("two")))
        .collect();
    if has("steel") {
        for x in &mut w {
            x.steel();
        }
    }
    h.crown = has("crown");
    let mut other = vec![];
    if !has("solo") {
        for k in 21..=108 {
            if k == key {
                continue;
            }
            for i in 0..count(k) {
                other.push(Return::unison(s, k, i, key));
            }
        }
    }
    if !has("noduplex") && key >= 48 {
        for i in 0..count(key) {
            other.push(Return::duplex(s, key, i));
        }
    }
    let mut board = board::Board::plate(s, key, !has("open"), has("rib"), has("dense"));
    let mut action = action::Action::new(s, key);
    let mut axial = Axial::new(s, &w[0]);
    let z = w.iter().map(|v| v.z).sum::<f64>() + other.iter().map(|v| v.z()).sum::<f64>();
    let mut out = BufWriter::new(File::create(&a[1]).unwrap());
    let (vel, gate, space, pedal, duration) = match a[4].as_str() {
        "Repeat" => (
            vec![76; 9],
            120,
            if a.len() > 7 {
                a[7].parse().unwrap()
            } else {
                251
            },
            127,
            4000,
        ),
        "Tap" => (vec![76], 120, 251, 127, 4000),
        "Touch" => (
            vec![115, 38, 38, 38, 76, 115, 38, 38, 38],
            120,
            330,
            64,
            4000,
        ),
        "Pedal" => (vec![76], 350, 1000, 127, 4000),
        "Short" => (vec![76], 350, 1000, 0, 4000),
        _ => (vec![a[4].parse::<u8>().unwrap()], 5000, 6000, 0, 6000),
    };
    let mut path = vec![0.; (0.85 * s / 343.).round() as usize];
    let mut rest = 0.;
    let mut next = 0;
    let mut key_motion = 0.0_f64;
    let mut key_speed = 0.;
    let mut off = 0;
    let mut down = false;
    let ms = sr / 1000;
    let mut brake = if pedal > 0 || key >= 89 { 0. } else { 1. };
    let mut bank = if pedal > 0 { 0. } else { 1. };
    let mut e = 0.;
    let mut peak = 0.0_f64;
    let mut returned = 0.;
    let mut force2 = 0.;
    let mut power = 0.;
    let mut hit_time = 0;
    let mut sys = 0.;
    let mut radiated = 0.;
    let mut first = 0;
    for t in 0..duration * ms {
        // Offline paired touch experiment, fixed lead before escapement.
        if has("finger") && next < vel.len() && t == (142 + space * next as u32) * ms {
            action.finger(vel[next]);
        }
        if next < vel.len() && t == (150 + space * next as u32) * ms {
            assert!(!h.active);
            h.start(vel[next], has("una"));
            if has("catch") {
                h.y += rest;
            }
            if has("lever") {
                h.y += key_motion.clamp(-0.00065_f64, 0.00065);
                key_motion = 0.;
                key_speed = 0.;
            }
            action.down(vel[next]);
            down = true;
            next += 1;
            off = t + gate * ms;
            hit_time = t;
            first = 0;
        }
        if down && t == off {
            down = false;
            action.up();
            key_speed = -0.065 * h.v;
        }
        if !down {
            // Reduced, damped repetition lever released by the backcheck.
            key_speed -= ((TAU * 6.0).powi(2) * key_motion + 18. * key_speed) / s;
            key_motion += key_speed / s;
        }
        let cc = if t < 3220 * ms {
            pedal as f64 / 127.
        } else {
            0.
        };
        let target = if has("brake") {
            (1. - cc).powf(1.45)
        } else {
            (1. - cc).powi(2)
        };
        let rate = 1. - (-1. / (0.009 * s)).exp();
        bank += (target - bank) * rate;
        if down {
            brake = 0.;
        } else {
            brake += (target - brake) * rate;
        }
        if !down {
            rest *= (-1. / (s * 0.092)).exp();
        }
        let f = h.step(&mut w);
        if f > 0. && first == 0 {
            first = t - hit_time;
        }
        if t == hit_time + 25 * ms && next > 0 {
            println!(
                "hit {next} {first} {:.6} {:.6} {:.9}",
                h.peak, h.duration, h.work
            );
            assert!(first > 0 && h.work.is_finite());
            // Retained lever travel at key release, excited by rebound.
            rest = (-0.0011 * h.v).clamp(0., 0.00125);
        }
        let [bed, direct] = action.step(f, brake);
        let j = t as usize % path.len();
        let direct = std::mem::replace(&mut path[j], direct);
        let bed = if has("nobed") { 0. } else { bed };
        let direct = if has("nokey") { 0. } else { direct };
        let drive = w.iter().map(|v| 2. * v.z * v.arriving()).sum::<f64>();
        let echo = other.iter().map(|v| v.drive()).sum::<f64>();
        let axial_force = if has("noaxial") { 0. } else { axial.step(&w) };
        let input = drive + echo + axial_force;
        let (v, p) = board.step(input, z, bed);
        // Slow RMS proxy for excess loss at large displacement. Gain never exceeds unity.
        let sq = w.iter().map(|x| x.arriving().powi(2)).sum::<f64>() / (w.len() as f64);
        power += (sq - power) * (1. - (-1. / (0.015 * s)).exp());
        let excess = if has("strain") { 0.28 * power } else { 0. };
        let factor = ((-34. * brake - excess) / pitch(key)).exp();
        for string in &mut w {
            if has("brake") {
                string.felt(brake, s, has("steel"));
            }
            string.step(s, v, factor);
        }
        for r in &mut other {
            let held = has("hold") && r.key == key + 12;
            r.step(
                v,
                if held || r.key >= 89 || r.key == 0 {
                    0.
                } else {
                    bank
                },
            );
        }
        sys += v * (input - z * v) / s;
        returned += echo * echo / s;
        force2 += drive * drive / s;
        let stereo = [p[0] + direct, p[1] + direct];
        for val in stereo {
            assert!(val.is_finite() && val.abs() < 1e4);
            peak = peak.max(val.abs());
            e += val * val / s;
            out.write_all(&(val as f32).to_le_bytes()).unwrap();
        }
        radiated += direct * direct / s;
    }
    println!(
        "total {} {peak:.7} {e:.10} {sys:.10} {returned:.10} {force2:.10} {radiated:.12}",
        other.len()
    );
}
