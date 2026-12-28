//! Research renderer. File handling stays outside the synthesis engine.
#![forbid(unsafe_code)]
use nocturne_physics::{Fixture, Piano};
use std::{
    env, fs,
    io::{BufWriter, Write},
    time::Instant,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = env::args().collect();
    if a.len() < 3 {
        return Err("fixture.bin|keys|sweep output.f64 [block]".into());
    }
    let mut out = BufWriter::new(fs::File::create(&a[2])?);
    let start = Instant::now();
    if a[1] == "keys" || a[1] == "sweep" {
        let mut p = Piano::keyboard(48000)?;
        let mut play = |p: &mut Piano, mut n: usize| -> Result<(), std::io::Error> {
            let mut b = [[0.; 8]; 32];
            while n > 0 {
                let take = n.min(32);
                p.process(&mut b[..take]);
                for s in &b[..take] {
                    out.write_all(&s[0].to_le_bytes())?;
                }
                n -= take;
            }
            Ok(())
        };
        if a[1] == "keys" {
            for ped in [0., 1.] {
                p.reset();
                p.damper(ped);
                for (i, n) in [43, 48, 55, 60, 64, 67].into_iter().enumerate() {
                    p.note_on(n, 0.60 - i as f64 * 0.025);
                    play(&mut p, 3840)?;
                }
                play(&mut p, 6720)?;
                for k in [43, 48, 55, 60, 64, 67] {
                    p.note_off(k);
                }
                play(&mut p, 62400)?;
                p.damper(0.);
                play(&mut p, 27840)?;
            }
        } else {
            for k in 21..=108 {
                p.reset();
                p.note_on(k, 0.6);
                play(&mut p, 4800)?;
            }
        }
    } else {
        let input = Fixture::parse(&fs::read(&a[1])?)?;
        let mut p = input.engine();
        let block = match a.get(3) {
            Some(n) => n.parse::<usize>()?,
            None => input.frames,
        };
        if block == 0 {
            return Err("zero frames".into());
        }
        let mut b = vec![[0.; 8]; input.frames];
        for s in b.chunks_mut(block) {
            p.process(s);
        }
        for frame in b {
            for v in frame {
                out.write_all(&v.to_le_bytes())?;
            }
        }
    }
    out.flush()?;
    eprintln!("{} {:.3}ms", a[1], start.elapsed().as_secs_f64() * 1000.);
    Ok(())
}
