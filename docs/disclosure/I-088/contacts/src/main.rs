//! Hammer blows with one value changed at a time.
//! usage: contacts > contacts.csv
//!
//! The model is the published I-086 source. build.rs adds a reader for the felt compression.
use grand_strike_engine::keys;
#[allow(dead_code)]
mod hammer {
    include!(concat!(env!("OUT_DIR"), "/hammer.rs"));
}
use hammer::{Feel, Tune, compression};

const RATE: f64 = 384_000.0;

/// Force (N) and whether the felt is compressed, at each step
fn blow(feel: &Feel, start: &Feel, speed: f64) -> Vec<(f32, bool)> {
    let mut blow = feel.blow();
    start.launch(&mut blow, speed, 0.0);
    let mut out = Vec::new();
    while blow.on && out.len() < 20_000 {
        let force = feel.next(&mut blow, 0.0);
        out.push((force, compression(&blow) > 0.0));
    }
    assert!(!blow.on, "the hammer did not leave the string");
    out
}

/// How often `on` turns false and then true again
fn gaps(on: impl Iterator<Item = bool>) -> usize {
    let on: Vec<bool> = on.collect();
    on.windows(2).filter(|w| !w[0] && w[1]).count()
}

fn main() {
    println!(
        "value,factor,key,speed_m_s,peak_n,contact_ms,low_force_gaps,zero_force_gaps,separations"
    );
    // The program sets the shank mass to 2.6 x hammer mass / compliance.
    // Scaling both by the same factor therefore keeps the shank mass constant.
    let same = |_: f64| 1.0;
    let full = |f: f64| f;
    type Scale = fn(f64) -> f64;
    // The last value tells whether the shank starts with the deflection of the nominal hammer.
    let felt = [0.25, 0.5, 1.0, 2.0, 4.0];
    let from_zero = [0.0, 0.5, 1.0, 2.0, 4.0];
    let weight = [0.5, 0.7, 1.0, 1.4, 2.0];
    let rows: [(&str, [f64; 5], [Scale; 4], bool); 7] = [
        ("felt stiffness", felt, [full, same, same, same], false),
        ("felt loss", from_zero, [same, full, same, same], false),
        (
            "shank compliance",
            from_zero,
            [same, same, full, same],
            false,
        ),
        ("hammer mass", weight, [same, same, full, full], false),
        (
            "hammer and shank mass",
            weight,
            [same, same, same, full],
            false,
        ),
        (
            "shank compliance at fixed deflection",
            from_zero,
            [same, same, full, same],
            true,
        ),
        (
            "hammer mass at fixed deflection",
            weight,
            [same, same, full, full],
            true,
        ),
    ];
    for (name, factors, [hard, loss, shank, mass], fixed) in rows {
        for f in factors {
            let tune = |f: f64| Tune {
                hard: 0.85 * hard(f),
                loss: loss(f),
                shank: shank(f),
                mass: mass(f),
            };
            for key in [36, 60, 84] {
                let feel = |f: f64| Feel::new(&keys::Key::new(key), RATE, &tune(f));
                let (now, start) = (feel(f), feel(if fixed { 1.0 } else { f }));
                for speed in [0.8, 2.0, 5.0] {
                    let steps = blow(&now, &start, speed);
                    let peak = steps.iter().fold(0.0f32, |a, x| a.max(x.0));
                    let over = |x: &(f32, bool)| x.0 > 0.02 * peak;
                    let first = steps.iter().position(over).unwrap_or(0);
                    let last = steps.iter().rposition(over).unwrap_or(0);
                    let touch = &steps[first..=last];
                    println!(
                        "{name},{f},{key},{speed},{peak:.2},{:.3},{},{},{}",
                        touch.len() as f64 / RATE * 1e3,
                        gaps(touch.iter().map(over)),
                        gaps(touch.iter().map(|x| x.0 > 0.0)),
                        gaps(touch.iter().map(|x| x.1))
                    );
                }
            }
        }
    }
}
