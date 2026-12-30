//! EXP-PNO-1784. Supply the event stream on stdin (frame status key value).
use nocturne_physics::live::Live;
use std::io::{BufRead, BufWriter, Write};
fn main() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    p.string_response(true);
    p.debug_mask = std::env::args().nth(1).unwrap().parse().unwrap();
    assert!(p.prepare_profile(1761));
    p.reset();
    assert!(p.action(0., 0., 0.25));
    let mut o = BufWriter::new(std::io::stdout().lock());
    let mut n = 0;
    for line in std::io::stdin().lock().lines() {
        let row: Vec<usize> = line.unwrap().split_whitespace().map(|s| s.parse().unwrap()).collect();
        while n < row[0] {
            let count = (row[0] - n).min(32);
            let mut frame = [[0.;3];32];
            p.process(&mut frame[..count]);
            for q in &frame[..count] {
                for v in [(q[0]+0.68*q[1]+0.86*q[2])*7.15f32,(q[1]+0.68*q[0]+0.86*q[2])*7.15f32] {
                    o.write_all(&v.clamp(-0.95,0.95).to_le_bytes()).unwrap();
                }
            }
            n+=count;
        }
        let k=row[2] as u8;
        let v=row[3] as u8;
        match row[1] {
            144 if v>0 => assert!(p.score_on(k,v)),
            144 => p.score_release(k,64),
            128 => p.score_release(k,v),
            176 => p.control(k,v),
            0 => (),
            _ => panic!("Expect single channel piano events only"),
        }
    }
}
