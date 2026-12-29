//! Offline score audit. Read a frame count followed by timed events on
//! standard input. Return aggregate measurements only, never samples.
use nocturne_physics::live::Live;
use std::io::{self, Read};

fn main() {
    let legacy = std::env::args().any(|s| s == "--legacy");
    let previous = legacy || std::env::args().any(|s| s == "--previous");
    let mut p = Live::new(48000, 2., 1.).unwrap();
    assert!(p.prepare_profile(1750) && p.action(0., 0., 0.25));
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut numbers = input
        .split_ascii_whitespace()
        .map(|s| s.parse::<u32>().unwrap());
    let end = numbers.next().unwrap();
    assert!((1..=48000 * 3610).contains(&end));
    let mut buf = [[0.; 3]; 128];
    let (mut energy, mut peak, mut tail, mut step) = (0f64, 0f32, 0f64, 0f32);
    let mut last = [0f32; 3];
    let (mut cursor, mut strikes, mut early, mut lost) = (0, 0, 0, 0);
    let mut held = [false; 128];
    let mut last_on = 0;
    let mut peak_time = 0;
    let mut tail_frames = 0;
    loop {
        let next = numbers.next();
        let until = next.unwrap_or(end);
        assert!((cursor..=end).contains(&until));
        while cursor < until {
            let n = (until - cursor).min(128) as usize;
            p.process(&mut buf[..n]);
            for frame in &buf[..n] {
                let at_end = cursor >= end.saturating_sub(4800);
                tail_frames += u32::from(at_end);
                for (y, prev) in frame.iter().zip(&mut last) {
                    assert!(y.is_finite(), "nonfinite at {cursor}");
                    if y.abs() > peak {
                        peak = y.abs();
                        peak_time = cursor;
                    }
                    let square = f64::from(*y).powi(2);
                    energy += square;
                    if at_end {
                        tail += square;
                    }
                    step = step.max((y - *prev).abs());
                    *prev = *y;
                }
                cursor += 1;
            }
        }
        if next.is_none() {
            break;
        }
        let mut byte = || u8::try_from(numbers.next().unwrap()).unwrap();
        let (kind, k, v) = (byte(), byte(), byte());
        match kind {
            1 => {
                assert!(
                    v > 0
                        && if previous {
                            p.note_on(k, v)
                        } else {
                            p.score_on(k, v)
                        }
                );
                held[k as usize] = true;
                strikes += 1;
                last_on = cursor;
            }
            0 | 123 => {
                // CC123 lifts all keys. Only CC120 cancels pending hammers.
                let (keys, speed) = if kind == 123 {
                    (21..=108, 64)
                } else {
                    (k..=k, v)
                };
                for key in keys {
                    // Repeated note-offs for one hammer are one release.
                    let pending = std::mem::take(&mut held[key as usize]) && p.pending(key);
                    early += u32::from(pending);
                    if legacy {
                        p.release(key, speed);
                    } else {
                        p.score_release(key, speed);
                    }
                    lost += u32::from(pending && !p.pending(key));
                }
            }
            _ => {
                if kind == 120 {
                    held.fill(false);
                }
                p.control(kind, v);
            }
        }
    }
    assert!(strikes > 0 && cursor == end && end > last_on + p.latency() as u32);
    if !legacy {
        assert!(peak > 0. && lost == 0);
    }
    p.control(120, 0);
    p.process(&mut buf);
    assert!(buf.iter().flatten().all(|x| *x == 0.));
    let rms = (energy / (3. * f64::from(end))).sqrt();
    let ending = (tail / (3. * f64::from(tail_frames))).sqrt();
    println!(
        "{cursor},{strikes},{early},{lost},{peak:.8},{peak_time},{rms:.9},{ending:.10},{step:.8}"
    );
}
