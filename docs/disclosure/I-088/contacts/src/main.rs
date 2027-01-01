//! Hammer blows with one value changed at a time. Counts every contact when the hammer bounces.
//! usage: contacts > contacts.csv
//!
//! The model is the published I-086 source, included without changes.
use grand_strike_engine::keys;
#[path = "../../../../../instruments/piano/keisan-grand-strike/engine/src/hammer.rs"]
#[allow(dead_code)]
mod hammer;
use hammer::{Feel, Tune};

const RATE: f64 = 384_000.0;

fn blow(key: usize, speed: f64, tune: &Tune) -> Vec<f32> {
    let feel = Feel::new(&keys::Key::new(key), RATE, tune);
    let mut blow = feel.blow();
    feel.launch(&mut blow, speed, 0.0);
    let mut force = Vec::new();
    while blow.on && force.len() < 20_000 {
        force.push(feel.next(&mut blow, 0.0));
    }
    assert!(!blow.on, "the hammer did not leave the string");
    force
}

fn main() {
    println!("value,factor,key,speed_m_s,peak_n,contact_ms,span_ms,contacts");
    // The program sets the shank mass to 2.6 x hammer mass / compliance.
    // Scaling both by the same factor therefore changes the hammer mass alone.
    let same = |_: f64| 1.0;
    let full = |f: f64| f;
    type Scale = fn(f64) -> f64;
    let rows: [(&str, [f64; 5], [Scale; 4]); 5] = [
        (
            "felt stiffness",
            [0.25, 0.5, 1.0, 2.0, 4.0],
            [full, same, same, same],
        ),
        (
            "felt loss",
            [0.0, 0.5, 1.0, 2.0, 4.0],
            [same, full, same, same],
        ),
        (
            "shank compliance",
            [0.0, 0.5, 1.0, 2.0, 4.0],
            [same, same, full, same],
        ),
        (
            "hammer mass",
            [0.5, 0.7, 1.0, 1.4, 2.0],
            [same, same, full, full],
        ),
        (
            "hammer and shank mass",
            [0.5, 0.7, 1.0, 1.4, 2.0],
            [same, same, same, full],
        ),
    ];
    for (name, factors, [hard, loss, shank, mass]) in rows {
        for f in factors {
            let tune = Tune {
                hard: 0.85 * hard(f),
                loss: loss(f),
                shank: shank(f),
                mass: mass(f),
            };
            for key in [36, 60, 84] {
                for speed in [0.8, 2.0, 5.0] {
                    let force = blow(key, speed, &tune);
                    let peak = force.iter().fold(0.0f32, |a, &x| a.max(x));
                    let on: Vec<bool> = force.iter().map(|&x| x > 0.02 * peak).collect();
                    let ms = |n: usize| n as f64 / RATE * 1e3;
                    let first = on.iter().position(|&x| x).unwrap_or(0);
                    let last = on.iter().rposition(|&x| x).unwrap_or(0);
                    let contacts = 1 + on[first..=last]
                        .windows(2)
                        .filter(|w| !w[0] && w[1])
                        .count();
                    println!(
                        "{name},{f},{key},{speed},{peak:.2},{:.3},{:.3},{contacts}",
                        ms(on.iter().filter(|&&x| x).count()),
                        ms(last + 1 - first)
                    );
                }
            }
        }
    }
}
