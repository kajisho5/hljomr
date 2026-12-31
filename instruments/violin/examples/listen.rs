//! Isolated test strokes, mono f32le to stdout. No samples or effects.
use hljomr_violin::{Bow, Course, Violin};
use std::{
    f64::consts::TAU,
    io::{self, Write},
};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    const RATE: u32 = 48_000;
    use Course::*;
    for (string, stop, contact, vibrato) in [
        (G, 0, 35., false),
        (D, 0, 35., false),
        (A, 0, 35., false),
        (E, 0, 35., false),
        (A, 0, 18., false),
        (A, 0, 35., false),
        (A, 0, 50., false),
        (D, 7, 23., false),
        (D, 7, 23., true),
    ] {
        let mut violin = Violin::new(RATE, string, stop, 440., contact).unwrap();
        for i in 0..RATE * 5 / 2 {
            let t = f64::from(i) / f64::from(RATE);
            let bow = if t >= 1.6 {
                Bow::UP
            } else {
                let cents = if vibrato {
                    18. * ((t - 0.18) * 4.).clamp(0., 1.) * (TAU * 5.6 * t).sin()
                } else {
                    0.
                };
                Bow {
                    cents,
                    ..Bow::NORMAL
                }
            };
            out.write_all(&violin.sample(bow).to_le_bytes())?;
        }
    }
    out.flush()
}
