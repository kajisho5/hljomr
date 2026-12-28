//! Direct-strike control for EXP-PNO-18. Quarter-cent integer ticks.
use nocturne_physics::Piano;
use std::io::{BufWriter, Write};

fn strike(ticks: u8) {
    let cents = f64::from(ticks) / 4.;
    let mut piano = Piano::partial_keyboard(48000, 2., 1., &[(72, [cents; 2])]).unwrap();
    piano.note_on(72, f64::from(87f32 / 127.));
    let path = format!("results/motion/strike-{ticks}.f32");
    let mut out = BufWriter::new(std::fs::File::create(path).unwrap());
    let mut block = [[0.; 8]; 480];
    for _ in 0..600 {
        piano.process(&mut block);
        for frame in &block {
            out.write_all(&((frame[0] * 4.) as f32).to_le_bytes())
                .unwrap();
        }
    }
    out.flush().unwrap();
}

fn main() {
    std::fs::create_dir_all("results/motion").unwrap();
    std::thread::scope(|scope| {
        for pair in [[0, 5], [2, 6], [3, 7], [4, 8]] {
            scope.spawn(move || pair.into_iter().for_each(strike));
        }
    });
}
