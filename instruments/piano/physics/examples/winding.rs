//! EXP902. Unmodified bridge and damper equations. Only change winding pickup.
use nocturne_physics::live::Live;
use std::io::{self, Write};
fn main() {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for key in 21..=36 {
        for v in [38, 76, 115] {
            let mut expected = None;
            for factor in [1., 0., 0.5] {
                let mut p = Live::new(48000, 2., 1.).unwrap();
                assert!(p.prepare_profile(900) && p.action(0., 0.15, 0.25));
                assert!(p.note_on(key, v));
                p.winding_probe(key, factor);
                let mut motion = 0.;
                for _ in 0..450 {
                    let mut y = [[0.; 3]; 128];
                    p.process(&mut y);
                    motion += p.winding_probe(key, 1.);
                    for x in y.into_iter().flatten() {
                        out.write_all(&x.to_le_bytes()).unwrap();
                    }
                }
                assert!(motion.is_finite() && motion > 0.);
                assert_eq!(*expected.get_or_insert(motion), motion);
            }
        }
    }
    out.flush().unwrap();
}
