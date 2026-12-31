use hljomr_violin::{Bow, Course, Violin};
use std::io::{self, Write};
fn main() {
    let mut w = io::BufWriter::new(io::stdout().lock());
    for (rate, pitch) in [(48000, 440.), (44100, 440.), (96000, 442.)] {
        for string in Course::ALL {
            for stop in 0..=12 {
                for (pos, force, speed) in [
                    (35., 0.65, 0.32),
                    (18., 0.65, 0.32),
                    (50., 0.65, 0.32),
                    (35., 0.4, 0.32),
                    (35., 0.9, 0.32),
                    (35., 0.65, 0.22),
                    (35., 0.65, 0.45),
                ] {
                    if !matches!(stop, 0 | 7 | 12) && (pos, force, speed) != (35., 0.65, 0.32) {
                        continue;
                    }
                    let mm = (pos * 2f64.powf(-(stop as f64) / 12.)).max(12.);
                    let mut v = Violin::new(rate, string, stop, pitch, mm).unwrap();
                    writeln!(
                        w,
                        "{rate} {pitch} {} {stop} {mm:.5} {force} {speed}",
                        string.midi()
                    )
                    .unwrap();
                    for i in 0..(rate * 3 / 2) {
                        let b = if i < rate {
                            Bow {
                                speed,
                                force,
                                cents: 0.,
                            }
                        } else {
                            Bow::UP
                        };
                        w.write_all(&v.sample(b).to_le_bytes()).unwrap();
                    }
                }
            }
        }
    }
}
