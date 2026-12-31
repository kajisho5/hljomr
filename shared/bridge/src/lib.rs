//! Passive exchange of normalized string-wave energy at a shared bridge.
#![forbid(unsafe_code)]
use std::f64::consts::TAU;

#[derive(Clone, Copy)]
struct Ring {
    x: f64,
    y: f64,
    c: f64,
    s: f64,
    send: f64,
    keep: f64,
}

/// A reduced open string. Each of its first three modes exchanges energy with
/// the bridge wave before reflection. Prepare at the waveguide's internal rate.
#[derive(Clone, Copy)]
pub struct Course([Ring; 3]);

impl Course {
    pub fn new(rate: f64, hz: f64, loading: f64) -> Self {
        assert!(
            rate.is_finite()
                && rate >= 44100.
                && hz > 0.
                && hz * 6. < rate
                && (0.0..=1.).contains(&loading)
        );
        Self(std::array::from_fn(|j| {
            let n = (j + 1) as f64;
            let (s, c) = (TAU * hz * n / rate).sin_cos();
            let d = (-(2.6 + 0.5 * n * n) / rate).exp();
            let send = (loading * 7. / (rate * n)).sqrt();
            Ring {
                x: 0.,
                y: 0.,
                s: s * d,
                c: c * d,
                send,
                keep: (1. - send * send).sqrt(),
            }
        }))
    }
    #[inline]
    pub fn scatter(&mut self, mut wave: f64) -> f64 {
        for r in &mut self.0 {
            let y = r.keep * r.y + r.send * wave;
            wave = r.keep * wave - r.send * r.y;
            (r.x, r.y) = (r.c * r.x + r.s * y, r.c * y - r.s * r.x);
        }
        wave
    }
    pub fn clear(&mut self) {
        for r in &mut self.0 {
            r.x = 0.;
            r.y = 0.;
        }
    }
}

#[test]
fn passive_resonant_exchange_and_reset() {
    let mut c = Course::new(96000., 220., 1.);
    let mut out = c.scatter(1.).powi(2);
    for _ in 0..96000 {
        out += c.scatter(0.).powi(2);
    }
    assert!(out <= 1. && out > 0.999);
    c.clear();
    assert_eq!(c.scatter(0.), 0.);
    let power = |hz: f64| {
        let mut c = Course::new(96000., 220., 1.);
        for i in 0..96000 {
            c.scatter((TAU * hz * i as f64 / 96000.).sin());
        }
        (0..9600).map(|_| c.scatter(0.).powi(2)).sum::<f64>()
    };
    assert!(power(220.) > 100. * power(247.));
}
