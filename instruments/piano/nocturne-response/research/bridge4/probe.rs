use nocturne_physics::live::Live;
use std::io::{BufWriter, Write};
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let inputs = std::fs::read_to_string(&a[1]).unwrap();
    let mut p = Live::new(48000, 2., 1.).unwrap();
    p.string_response(true);
    for (i, u) in a[3..].iter().enumerate() {
        p.trial4[i] = u.parse().unwrap();
    }
    assert!(p.prepare_profile(1761));
    p.reset();
    assert!(p.action(0., 0., 0.25));
    let mut out = BufWriter::with_capacity(1 << 20, std::fs::File::create(&a[2]).unwrap());
    let mut n = 0;
    for s in inputs.lines() {
        let row: Vec<usize> = s.split_whitespace().map(|u| u.parse().unwrap()).collect();
        while n < row[0] {
            let mut y = [[0.; 3]; 32];
            let l = (row[0] - n).min(32);
            p.process(&mut y[..l]);
            for q in &y[..l] {
                for v in [
                    (q[0] + 0.68 * q[1] + 0.86 * q[2]) * 7.15f32,
                    (q[1] + 0.68 * q[0] + 0.86 * q[2]) * 7.15f32,
                ] {
                    out.write_all(&v.to_le_bytes()).unwrap();
                }
            }
            n += l;
        }
        let k = row[2] as u8;
        let v = row[3] as u8;
        match row[1] {
            144 => {
                assert!(p.score_on(k, v));
            }
            128 => p.score_release(k, v),
            176 => p.control(k, v),
            _ => (),
        }
    }
}
