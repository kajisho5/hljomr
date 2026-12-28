//! Compare the unscaled summed output with the high-rate model in memory.
use nocturne_physics::{Piano, live::Live};
use std::f64::consts::TAU;

const RATE: u32 = 48000;
fn projection(signal: &[f64], frequency: f64) -> f64 {
    let mut a = 0.;
    let mut b = 0.;
    let w = TAU * frequency / f64::from(RATE);
    for (i, &x) in signal.iter().enumerate() {
        let (sin, cos) = (i as f64 * w).sin_cos();
        a += x * sin;
        b += x * cos;
    }
    a.hypot(b)
}
fn describe(signal: &[f64], key: u8) -> (f64, f64, f64) {
    let nominal = 440. * 2_f64.powf((f64::from(key) - 69.) / 12.);
    let x = &signal[2400..];
    let f = (-40..=40)
        .map(|i| nominal + f64::from(i) * 0.025)
        .map(|f| (projection(x, f), f))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap()
        .1;
    let rms = (x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64).sqrt();
    let diff = x.windows(2).map(|v| (v[1] - v[0]).powi(2)).sum::<f64>();
    let brightness = (diff / (x.len() - 1) as f64).sqrt() / rms;
    (f, rms, brightness)
}
fn main() {
    println!("key velocity | reference Hz rms diff/rms | live Hz rms diff/rms | dB");
    for (key, v) in [
        (36, 87),
        (60, 87),
        (69, 40),
        (69, 87),
        (69, 120),
        (84, 87),
        (96, 87),
    ] {
        let mut reference = Piano::keyboard(RATE).unwrap();
        let mut live = Live::new(RATE, 2., 1.).unwrap();
        reference.note_on(key, f64::from(v) / 127.);
        live.note_on(key, v);
        let mut a = vec![[0.; 8]; RATE as usize];
        let mut b = vec![[0.; 3]; RATE as usize];
        reference.process(&mut a);
        live.process(&mut b);
        let (f, r, t) = describe(&a.iter().map(|x| x[0]).collect::<Vec<_>>(), key);
        let (g, s, u) = describe(
            &b.iter()
                .map(|x| x.iter().copied().map(f64::from).sum())
                .collect::<Vec<_>>(),
            key,
        );
        println!(
            "{key} {v} | {f:.3} {r:.6} {t:.4} | {g:.3} {s:.6} {u:.4} | {:+.3}",
            20. * (s / r).log10()
        );
    }
}
