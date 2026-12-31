//! Offline 48 kHz single-key comparison. One scenario per fresh instance.
use nocturne_physics::live::Live;
use std::io::{BufWriter, Write};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).map(|v| v.parse::<u32>().unwrap()).collect();
    let mut p = Live::new(48000, 2., 1.).unwrap();
    p.string_response(true);
    p.debug_mask = args[0];
    assert!(p.prepare_profile(1761));
    p.reset();
    assert!(p.action(0., 0., 0.25));
    p.control(64, args[1] as u8);
    let mut o = BufWriter::new(std::io::stdout().lock());
    for i in 0..3600 {
        if i == 225 {assert!(p.score_on(68, 76));}
        if i == 600 && args[2] == 0 {p.score_release(68, 64);}
        let mut y = [[0.; 3]; 32];
        p.process(&mut y);
        for q in y {
            for v in [(q[0] + 0.68*q[1] + 0.86*q[2])*7.15f32, (q[1]+0.68*q[0]+0.86*q[2])*7.15f32] {
                o.write_all(&v.to_le_bytes()).unwrap();
            }
        }
    }
}
