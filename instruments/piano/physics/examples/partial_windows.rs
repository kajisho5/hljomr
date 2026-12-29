//! EXP1761. Fresh state per isolated strike. Three interleaved little-endian f32 buses.
use nocturne_physics::live::Live;
use std::io::{self, BufRead, IsTerminal, Write};
fn main() -> io::Result<()> {
    assert!(!io::stdout().is_terminal());
    let profile = std::env::args().nth(1).unwrap().parse().unwrap();
    assert!(matches!(profile, 1759 | 1761));
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let line = line?;
        let (note, v) = line.split_once(' ').unwrap();
        let mut p = Live::new(48000, 2., 1.).unwrap();
        assert!(p.prepare_profile(profile));
        p.control(120, 0);
        assert!(p.score_on(note.parse().unwrap(), v.parse().unwrap()));
        let mut data = vec![[0.; 3]; 50400];
        for block in data.chunks_mut(128) {
            p.process(block);
        }
        for sample in data.iter().flatten() {
            out.write_all(&sample.to_le_bytes())?;
        }
    }
    out.flush()
}
