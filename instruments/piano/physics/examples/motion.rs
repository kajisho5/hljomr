//! EXP-PNO-18. Offline data only. Run from instruments/piano.
use nocturne_physics::Piano;
use std::io::{BufWriter, Write};

fn record(first: u8, second: u8, scale: u8) {
    let mut piano = Piano::partial_keyboard(
        48000,
        2.,
        f64::from(scale) / 100.,
        &[(72, [first.into(), second.into()])],
    )
    .unwrap();
    for state in ["damped", "open"] {
        piano.reset();
        if state == "open" {
            piano.note_on(72, 0.);
        }
        piano.note_on(60, f64::from(112f32 / 127.));
        let path = format!("results/motion/{first}-{second}-{scale}-{state}.f32");
        let mut out = BufWriter::with_capacity(65536, std::fs::File::create(&path).unwrap());
        let mut frame = [[0.; 8]; 1];
        for n in 0..168000 {
            if n == 9600 {
                piano.note_off(60);
            }
            piano.process(&mut frame);
            let m = piano.motion(72).unwrap();
            // Interleaved: EXP17 output, mean, half-difference, bridge, 9 panel modes.
            for v in [4. * frame[0][0], m.mean, m.half_diff, m.contact]
                .into_iter()
                .chain(m.panel)
            {
                out.write_all(&(v as f32).to_le_bytes()).unwrap();
            }
        }
        out.flush().unwrap();
        eprintln!("{path}");
    }
}

fn main() {
    std::fs::create_dir_all("results/motion").unwrap();
    std::thread::scope(|scope| {
        for (a, b) in [(0, 0), (2, 0), (0, 2), (2, 2)] {
            scope.spawn(move || {
                record(a, b, 100);
                if (a, b) == (2, 0) {
                    record(a, b, 0);
                }
            });
        }
    });
}
