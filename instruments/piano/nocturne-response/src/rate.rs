//! Sample-rate bridge for hosts outside the six native simulation rates.
//! Only allocate and design the windowed sinc during prepare().
use nocturne_physics::live::Live;
use std::f64::consts::PI;

const TAPS: usize = 96;
const PHASES: usize = 256;
const DELAY: usize = TAPS / 2;

pub(super) struct Converter {
    kernel: Vec<[f32; TAPS]>,
    history: [[f32; 3]; TAPS],
    cursor: usize,
    position: f64,
    step: f64,
}

impl Converter {
    pub fn new(host: f64, internal: u32) -> Self {
        let step = f64::from(internal) / host;
        let band = 0.89 / step.max(1.);
        let kernel = (0..=PHASES)
            .map(|phase| {
                let mut k = [0.; TAPS];
                let mut dc = 0.;
                for (j, tap) in k.iter_mut().enumerate() {
                    let t = j as f64 - DELAY as f64 + phase as f64 / PHASES as f64;
                    let x = PI * t / DELAY as f64;
                    let window = 0.42 + 0.5 * x.cos() + 0.08 * (2. * x).cos();
                    let h = if t == 0. {
                        band
                    } else {
                        (PI * band * t).sin() / (PI * t)
                    };
                    *tap = (window * h) as f32;
                    dc += *tap;
                }
                k.map(|x| x / dc)
            })
            .collect();
        Self {
            kernel,
            history: [[0.; 3]; TAPS],
            cursor: 0,
            position: 1.,
            step,
        }
    }

    pub fn clear(&mut self) {
        self.history.fill([0.; 3]);
        self.cursor = 0;
        self.position = 1.;
    }

    pub fn latency(&self, samples: usize) -> usize {
        // Instrument latency is the earliest response to the note. The
        // leading half of the causal FIR is already audible before its
        // centre (48 internal samples into the attack).
        (samples as f64 / self.step).floor() as usize
    }

    pub fn render(&mut self, source: &mut Live, output: &mut [[f32; 3]]) {
        for y in output {
            // Advance only to this host sample. Do not pre-render across a MIDI event.
            while self.position >= 1. {
                let count = (self.position.floor() as usize)
                    .min(TAPS - self.cursor)
                    .min(32);
                source.process(&mut self.history[self.cursor..self.cursor + count]);
                self.cursor = (self.cursor + count) % TAPS;
                self.position -= count as f64;
            }
            let h = &self.kernel[(self.position * PHASES as f64).round() as usize];
            *y = [0.; 3];
            let (past, older) = self.history.split_at(self.cursor);
            for (x, c) in past.iter().rev().chain(older.iter().rev()).zip(h) {
                for j in 0..3 {
                    y[j] += x[j] * c;
                }
            }
            self.position += self.step;
        }
    }
}
