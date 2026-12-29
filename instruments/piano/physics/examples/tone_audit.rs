//! Private analysis pipe, compatible with the three-path mix in the Play view.
use nocturne_physics::live::Live;
use std::io::{self, BufRead, IsTerminal, Write};
fn main() {
    assert!(!io::stdout().is_terminal());
    let mut piano = Live::new(48000, 2., 1.).unwrap();
    assert!(piano.prepare_profile(std::env::args().nth(1).map_or(1750, |s| s.parse().unwrap())));
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut frames = [[0.; 3]; 128];
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut nums = line
            .split_ascii_whitespace()
            .map(|x| x.parse::<usize>().unwrap());
        let end = nums.next().unwrap();
        assert!((1..=480000).contains(&end));
        piano.control(120, 0);
        let mut t = 0;
        loop {
            let next = nums.next();
            let until = next.unwrap_or(end);
            assert!((t..=end).contains(&until));
            while t < until {
                let n = (until - t).min(128);
                piano.process(&mut frames[..n]);
                for &[a, b, c] in &frames[..n] {
                    let x = 0.84 * (a + b) + 0.86 * c;
                    assert!(x.is_finite());
                    out.write_all(&x.to_le_bytes()).unwrap();
                }
                t += n;
            }
            if next.is_none() {
                break;
            }
            let mut byte = || u8::try_from(nums.next().unwrap()).unwrap();
            let (op, k, v) = (byte(), byte(), byte());
            match op {
                1 => assert!(piano.score_on(k, v)),
                0 => piano.score_release(k, v),
                _ => piano.control(op, v),
            }
        }
        out.flush().unwrap();
    }
}
