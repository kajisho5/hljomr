//! Finite contact impulse. Sampling a parabola at cell centres avoids
//! losing the shortest cymbal strikes. Sum over N samples is exactly one
//! in real arithmetic. No waveform table or transcendental per sample.
#[derive(Default)]
pub(super) struct Pulse {
    count: u32,
    scale: f64,
}

impl Pulse {
    pub fn new(rate: f64, seconds: f64) -> Self {
        let count = (rate * seconds).round().max(1.) as u32;
        let n = f64::from(count);
        Self {
            count,
            scale: 12. / (n * (2. * n * n + 1.)),
        }
    }

    pub fn at(&self, index: u64) -> f64 {
        if index >= u64::from(self.count) {
            return 0.;
        }
        let t = index as f64 + 0.5;
        t * (f64::from(self.count) - t) * self.scale
    }
}

#[test]
fn contact_has_finite_support_and_unit_impulse() {
    for n in 1..=1024 {
        let p = Pulse::new(48000., n as f64 / 48000.);
        assert_eq!(p.at(n), 0.);
        assert!(((0..n).map(|i| p.at(i)).sum::<f64>() - 1.).abs() < 1e-12);
    }
}
