//! EXP802-878. Output eleven incremental three-channel observations.
use nocturne_physics::live::{Live, horizon};
use std::io::{self, Write};

fn piano() -> Live {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    assert!(p.registers(7) && p.study(511) && p.horizon(horizon::ALL, 36, true));
    assert!(p.resonance(1048575) && p.treble(15) && p.grand(1048575));
    assert!(p.concert(2097151) && p.radiation(255) && p.action(0., 0.15, 0.25));
    assert!(p.voicing(63) && p.afterglow(255) && p.projection(255));
    p
}

fn main() {
    let v = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut w = io::BufWriter::new(io::stdout().lock());
    let mut buf = Vec::with_capacity(33 * 4 * 4096);
    for key in 21..=108 {
        let mut p = piano();
        assert!(p.reduction(63) && p.balance(1) && p.note_on(key, v));
        for _ in 0..57600 {
            let mut y = [[0.; 3]];
            p.process(&mut y);
            let mut sum = [0.; 3];
            for point in p.last_paths {
                for (j, x) in point.iter().enumerate() {
                    sum[j] += x;
                    buf.extend_from_slice(&x.to_le_bytes());
                }
            }
            for j in 0..3 {
                assert!((sum[j] - y[0][j]).abs() < 1e-6);
            }
            if buf.len() >= 33 * 4 * 4096 {
                w.write_all(&buf).unwrap();
                buf.clear();
            }
        }
    }
    w.write_all(&buf).unwrap();
}
