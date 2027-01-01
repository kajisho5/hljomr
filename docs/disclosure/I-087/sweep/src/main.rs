//! Change one value at a time in the three I-086 contact models and measure what happens.
//! usage: sweep OUT   (writes seven CSV files)
//!
//! The model files are the published I-086 sources, included without changes.
use std::f64::consts::TAU;
use std::fmt::Write;
use std::path::Path;

use grand_strike_engine::keys;
#[path = "../../../../../shared/keisan-pluck/src/body.rs"]
#[allow(dead_code)]
mod body;
#[path = "../../../../../shared/keisan-bow/src/string.rs"]
#[allow(dead_code)]
mod bowed;
#[path = "../../../../../shared/keisan-pluck/src/engine.rs"]
#[allow(dead_code)]
mod engine;
#[path = "../../../../../shared/keisan-pluck/src/even.rs"]
#[allow(dead_code)]
mod even;
#[path = "../../../../../instruments/piano/keisan-grand-strike/engine/src/hammer.rs"]
#[allow(dead_code)]
mod hammer;
#[path = "../../../../../shared/keisan-pluck/src/makes.rs"]
#[allow(dead_code)]
mod makes;
#[path = "../../../../../shared/keisan-pluck/src/string.rs"]
#[allow(dead_code)]
mod string;

use bowed::{Hand, Line2};
use hammer::{Feel, Tune};
use string::{Line, Span};

fn pitch(key: f64) -> f64 {
    440.0 * ((key - 69.0) / 12.0).exp2()
}
/// `count` values from `a` to `b`, equally spaced in ratio
fn steps(a: f64, b: f64, count: usize) -> impl Iterator<Item = f64> {
    (0..count).map(move |i| a * (b / a).powf(i as f64 / (count - 1) as f64))
}

// ---------------------------------------------------------------- hammer

/// Contact time (ms), peak force (N), impulse (N s), force curve at 384 kHz
fn blow(key: usize, speed: f64, tune: &Tune) -> (f64, f64, f64, Vec<f32>) {
    let rate = 384_000.0;
    let feel = Feel::new(&keys::Key::new(key), rate, tune);
    let mut blow = feel.blow();
    feel.launch(&mut blow, speed, 0.0);
    let mut force = Vec::new();
    while blow.on && force.len() < 20_000 {
        force.push(feel.next(&mut blow, 0.0));
    }
    let peak = force.iter().fold(0.0f32, |a, &x| a.max(x));
    let over = |x: &&f32| **x > 0.02 * peak;
    let first = force.iter().position(|x| over(&x)).unwrap_or(0);
    let last = force.iter().rposition(|x| over(&x)).unwrap_or(0);
    let impulse = force.iter().map(|&x| f64::from(x)).sum::<f64>() / rate;
    let ms = (last + 1 - first) as f64 / rate * 1e3;
    (ms, f64::from(peak), impulse, force)
}
fn hammer_sweep() -> String {
    let mut out = "value,factor,key,speed_m_s,contact_ms,peak_n,impulse_n_s\n".to_string();
    // The felt factor of I-086 is 0.85. A factor of 1 here means the published setting.
    for (name, factors) in [
        ("felt stiffness", [0.25, 0.5, 1.0, 2.0, 4.0]),
        ("felt loss", [0.0, 0.5, 1.0, 2.0, 4.0]),
        ("shank compliance", [0.0, 0.5, 1.0, 2.0, 4.0]),
        ("hammer mass", [0.5, 0.7, 1.0, 1.4, 2.0]),
    ] {
        for factor in factors {
            let f = |n: &str| if n == name { factor } else { 1.0 };
            let tune = Tune {
                hard: 0.85 * f("felt stiffness"),
                loss: f("felt loss"),
                shank: f("shank compliance"),
                mass: f("hammer mass"),
            };
            for key in [36, 60, 84] {
                for speed in [0.8, 2.0, 5.0] {
                    let (ms, peak, impulse, _) = blow(key, speed, &tune);
                    let _ = writeln!(
                        out,
                        "{name},{factor},{key},{speed},{ms:.3},{peak:.2},{impulse:.5}"
                    );
                }
            }
        }
    }
    out
}
fn hammer_force() -> String {
    let tune = Tune {
        hard: 0.85,
        loss: 1.0,
        shank: 1.0,
        mass: 1.0,
    };
    let curves = [0.8, 2.0, 5.0].map(|v| blow(60, v, &tune).3);
    let mut out = "time_ms,force_0.8_m_s_n,force_2_m_s_n,force_5_m_s_n\n".to_string();
    for i in (0..1152).step_by(4) {
        let f = |c: &Vec<f32>| c.get(i).copied().unwrap_or(0.0);
        let [a, b, c] = curves.each_ref().map(f);
        let _ = writeln!(out, "{:.4},{a:.3},{b:.3},{c:.3}", i as f64 / 384.0);
    }
    out
}

// ---------------------------------------------------------------- bow

struct Bowed {
    name: &'static str,
    key: f64,
    tension: f64,
    length: f64,
    dull: (f64, f64),
    q: f32,
    pace: f32,
}
const BOWED: [Bowed; 3] = [
    Bowed {
        name: "violin D4",
        key: 62.0,
        tension: 45.0,
        length: 0.328,
        dull: (36000.0, 24000.0),
        q: 500.0,
        pace: 360.0,
    },
    Bowed {
        name: "violin E5",
        key: 76.0,
        tension: 76.0,
        length: 0.328,
        dull: (36000.0, 24000.0),
        q: 500.0,
        pace: 360.0,
    },
    Bowed {
        name: "cello C2",
        key: 36.0,
        tension: 132.0,
        length: 0.69,
        dull: (15000.0, 8000.0),
        q: 450.0,
        pace: 400.0,
    },
];
const FINE: f64 = 192_000.0;
/// The greatest bow force in the I-086 program: 2 Z v / (0.8 beta)
fn limit(s: &Bowed, speed: f64, beta: f64) -> f64 {
    let z = s.tension / (2.0 * s.length * pitch(s.key));
    2.0 * z * speed / (0.8 * beta)
}
/// Bow an open string on a rigid bridge. `each` sees the sliding speed of every sample after `rest` s.
fn bow(s: &Bowed, speed: f64, force: f64, beta: f64, rest: f64, mut each: impl FnMut(f32, bool)) {
    let hz = pitch(s.key);
    let z = s.tension / (2.0 * s.length * hz);
    let mut line = Line2::new(z, FINE, s.dull, 7);
    line.hold(s.q);
    line.pace = s.pace;
    let (rest, all) = ((rest * FINE) as usize, ((rest + 0.5) * FINE) as usize);
    for i in 0..all {
        let rise = (i as f64 / (0.03 * FINE)).min(1.0);
        let hand = Hand {
            hz: hz as f32,
            speed: (speed * rise) as f32,
            force: (force * rise) as f32,
            beta: beta as f32,
        };
        line.next(&hand, 0.0, 0.0);
        if i >= rest {
            each(line.slip, line.stuck);
        }
    }
}
/// Mean slips per period, and the share of slips that come one period after the last, within 10%.
/// As in the I-086 test, a release shorter than 5% of the period is not counted.
fn slips(s: &Bowed, speed: f64, force: f64, beta: f64) -> (f64, f64) {
    let period = FINE / pitch(s.key);
    let (mut at, mut run, mut ends) = (0usize, 0usize, Vec::new());
    bow(s, speed, force, beta, 1.0, |_, stuck| {
        if !stuck {
            run += 1;
        } else {
            if run as f64 > 0.05 * period {
                ends.push(at as f64);
            }
            run = 0;
        }
        at += 1;
    });
    let even = ends
        .windows(2)
        .filter(|w| ((w[1] - w[0]) / period - 1.0).abs() < 0.1)
        .count();
    (
        ends.len() as f64 * period / at as f64,
        even as f64 / ends.len().max(2).saturating_sub(1) as f64,
    )
}
fn bow_map() -> String {
    let mut jobs = Vec::new();
    for (i, _) in BOWED.iter().enumerate() {
        for load in steps(0.04, 3.0, 20) {
            for speed in steps(0.02, 0.6, 16) {
                jobs.push((i, "speed", speed, 0.12, load));
            }
            for beta in steps(0.03, 0.25, 16) {
                jobs.push((i, "position", 0.15, beta, load));
            }
        }
    }
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let rows: Vec<String> = std::thread::scope(|scope| {
        let all: Vec<_> = (0..threads)
            .map(|t| {
                let jobs = &jobs;
                scope.spawn(move || {
                    let part = jobs.iter().enumerate().skip(t).step_by(threads);
                    part.map(|(n, &(i, map, speed, beta, load))| {
                        let s = &BOWED[i];
                        let force = load * limit(s, speed, beta);
                        let (mean, one) = slips(s, speed, force, beta);
                        let name = s.name;
                        (n, format!("{name},{map},{speed:.4},{beta:.4},{load:.4},{force:.4},{mean:.3},{one:.3}\n"))
                    })
                    .collect::<Vec<_>>()
                })
            })
            .collect();
        let mut rows: Vec<_> = all.into_iter().flat_map(|t| t.join().unwrap()).collect();
        rows.sort();
        rows.into_iter().map(|r| r.1).collect()
    });
    "string,map,speed_m_s,bow_position,force_over_limit,force_n,slips_per_period,even_slips\n"
        .to_string()
        + &rows.concat()
}
fn bow_motion() -> String {
    let s = &BOWED[0];
    let curve = |speed: f64, load: f64| {
        let mut x = Vec::new();
        bow(s, speed, load * limit(s, speed, 0.12), 0.12, 1.0, |v, _| {
            x.push(v)
        });
        x
    };
    let curves = [curve(0.15, 0.4), curve(0.15, 0.12)];
    let mut out =
        "time_ms,sliding_speed_0.4_of_limit_m_s,sliding_speed_0.12_of_limit_m_s\n".to_string();
    for i in (0..2600).step_by(4) {
        let [a, b] = curves.each_ref().map(|c| c[i]);
        let _ = writeln!(out, "{:.4},{a:.4},{b:.4}", i as f64 / FINE * 1e3);
    }
    out
}

// ---------------------------------------------------------------- pluck

fn guitar_g(rate: f64, point: f64, gap: f32) -> Line {
    // The open G string of the I-086 classical guitar, on a rigid bridge
    let span = Span {
        hz: pitch(55.0),
        length: 0.65,
        tension: 52.8,
        ei: 2.6e-4,
        thick: 1.02e-3,
        eta: [2.0e-3, 0.0, 0.0],
        point: point * 0.65,
        width: 0.003,
        touch: 0.62,
        gap,
        most: 400,
        couple: 0.0,
        drain: &|_| 0.0,
    };
    let mut line = Line::new(&span, rate);
    line.wake();
    line
}
/// Pull for 9 ms, then let go over `release` s with a half cosine, as in I-086. Returns the bridge force.
fn pluck(line: &mut Line, rate: f64, newton: f64, release: f64, seconds: f64) -> Vec<f64> {
    let rise = 0.009;
    (0..(seconds * rate) as usize)
        .map(|i| {
            let t = i as f64 / rate;
            let pull = if t < rise {
                let u = t / rise;
                u * u * (3.0 - 2.0 * u)
            } else if t < rise + release {
                0.5 + 0.5 * ((t - rise) / release * TAU / 2.0).cos()
            } else {
                0.0
            };
            f64::from(line.next((newton * pull) as f32, 0.0, 0.0, 1.0).0)
        })
        .collect()
}
/// Mean frequency of the bridge force, weighted by power, and the share above 2 kHz in dB
fn colour(force: &[f64], rate: f64) -> (f64, f64) {
    let part = &force[(0.05 * rate) as usize..(0.35 * rate) as usize];
    let stiff = (TAU / 2.0).powi(2) * 2.6e-4 / (52.8 * 0.65 * 0.65);
    let (mut sum, mut mean, mut high) = (0.0, 0.0, 0.0);
    for n in 1..60 {
        let n = f64::from(n);
        let hz = pitch(55.0) * n * ((1.0 + stiff * n * n) / (1.0 + stiff)).sqrt();
        let (mut a, mut b) = (0.0, 0.0);
        for (i, x) in part.iter().enumerate() {
            let window = (TAU / 2.0 * i as f64 / part.len() as f64).sin().powi(2);
            let (s, c) = (TAU * hz * i as f64 / rate).sin_cos();
            a += x * window * c;
            b += x * window * s;
        }
        let power = a * a + b * b;
        sum += power;
        mean += power * hz;
        high += if hz > 2000.0 { power } else { 0.0 };
    }
    (mean / sum, 10.0 * (high / sum).log10())
}
fn pluck_release() -> String {
    let rate = 48_000.0;
    let mut out = "release_ms,point,mean_frequency_hz,above_2_khz_db\n".to_string();
    for release in steps(0.02e-3, 2.0e-3, 11) {
        for point in [0.05, 0.1, 0.154, 0.25, 0.5] {
            let force = pluck(&mut guitar_g(rate, point, 0.0), rate, 2.0, release, 0.4);
            let (mean, high) = colour(&force, rate);
            let _ = writeln!(out, "{:.4},{point},{mean:.1},{high:.2}", release * 1e3);
        }
    }
    out
}
/// The buzz must never add energy. Compare the bridge force early and late in the note.
fn buzz_stability() -> String {
    let mut out = "sample_rate_hz,gap_m,pluck_n,peak_n,rms_0.1_s_n,rms_0.9_s_n\n".to_string();
    for rate in [
        16_000.0, 22_050.0, 32_000.0, 44_100.0, 48_000.0, 96_000.0, 192_000.0,
    ] {
        for gap in [4.0e-6f32, 3.0e-5, 3.0e-4] {
            for newton in [0.5, 3.0, 10.0] {
                let force = pluck(&mut guitar_g(rate, 0.15, gap), rate, newton, 0.2e-3, 1.0);
                let peak = force.iter().fold(0.0f64, |a, x| a.max(x.abs()));
                let rms = |from: f64| {
                    let part = &force[(from * rate) as usize..((from + 0.1) * rate) as usize];
                    (part.iter().map(|x| x * x).sum::<f64>() / part.len() as f64).sqrt()
                };
                let _ = writeln!(
                    out,
                    "{rate},{gap:e},{newton},{peak:.3},{:.4},{:.4}",
                    rms(0.1),
                    rms(0.9)
                );
            }
        }
    }
    out
}
/// How easily the body moves at the bridge, below the fourth string (equation S4)
fn body_mobility() -> String {
    let shapes = ["classical-guitar", "banjo"].map(|name| {
        let make = makes::ALL.iter().find(|m| m.name == name).unwrap();
        (
            body::Shape::new(&make.wood, 48_000.0),
            0.02 + 3.0 * make.apart,
        )
    });
    let mut out = "frequency_hz,classical_guitar_s_kg,banjo_s_kg\n".to_string();
    for hz in steps(60.0, 6000.0, 1400) {
        let [a, b] = shapes.each_ref().map(|(shape, x)| shape.drain(*x, hz));
        let _ = writeln!(out, "{hz:.2},{a:.3e},{b:.3e}");
    }
    out
}

fn main() {
    let out = std::env::args().nth(1).expect("usage: sweep OUT");
    let save = |name: &str, text: String| {
        std::fs::write(Path::new(&out).join(name), text).expect("cannot write");
    };
    save("hammer_sweep.csv", hammer_sweep());
    save("hammer_force.csv", hammer_force());
    save("bow_map.csv", bow_map());
    save("bow_motion.csv", bow_motion());
    save("pluck_release.csv", pluck_release());
    save("body_mobility.csv", body_mobility());
    save("buzz_stability.csv", buzz_stability());
}
