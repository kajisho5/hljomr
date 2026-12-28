//! Single-threaded, instance-local mixer for blocks of the synthesized piano bank.
//! PCM stays in fixed storage. No pointers are passed in from the browser.
use std::cell::RefCell;

const BANK: usize = 57600;
const BLOCK: usize = 96000;

struct Mixer {
    layers: [[i16; BANK]; 2],
    output: [f32; BLOCK],
}

thread_local! {
    static MIXER: RefCell<Mixer> = const { RefCell::new(Mixer {
        layers: [[0; BANK]; 2],
        output: [0.; BLOCK],
    }) };
}

#[no_mangle]
pub extern "C" fn layer(i: usize) -> *mut i16 {
    MIXER.with_borrow_mut(|m| m.layers[i].as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn clear() {
    MIXER.with_borrow_mut(|m| m.output.fill(0.));
}

#[no_mangle]
pub extern "C" fn mix(
    start: i32,
    hold: usize,
    fade: usize,
    size: usize,
    step: f64,
    a: f32,
    b: f32,
    key: u8,
) {
    assert!((21..=108).contains(&key));
    assert!(size > 1 && size <= BANK && (0.25..=4.).contains(&step));
    assert!(fade > 0 && fade <= 24000 && hold <= 24000 * 1203);
    MIXER.with_borrow_mut(|m| {
        let first = start.max(0) as usize;
        let skip = start.saturating_neg().max(0) as usize;
        let count = (hold + fade)
            .saturating_sub(skip)
            .min(BLOCK.saturating_sub(first));
        if count == 0 {
            return;
        }
        let x = &m.layers[0];
        let y = &m.layers[1];
        let sample = |i: usize| x[i] as f32 * a + y[i] as f32 * b;
        let read = |t: usize| {
            if step == 1. {
                return sample(t);
            }
            let p = t as f64 * step;
            let i = p as usize;
            let v = sample(i);
            v + (sample(i + 1) - v) * (p - i as f64) as f32
        };
        let available = ((size - 1) as f64 / step) as usize;
        let window = &mut m.output[first..first + count];
        let envelope = |j: usize| 1. - j.saturating_sub(hold) as f32 / fade as f32;
        // Most strikes end in the original sample, including its release.
        if hold + fade <= available || available < 10000 {
            for (j, out) in (skip..available).zip(window) {
                *out += read(j) * envelope(j);
            }
            return;
        }
        // Sustains only. Crossfade an approximately pitch-synchronous period
        // before the bank fade. The extension is an estimate, not a new strike.
        let period = 24000. / (440. * 2f64.powf((key as f64 - 69.) / 12.));
        let span =
            ((available.min(40000) as f64 * 0.25 / period).round() * period).round() as usize;
        let boundary = available - (available / 6).min(4800);
        let overlap = span / 3;
        for (j, out) in (skip..skip + count).zip(window) {
            let s = if j < boundary {
                read(j)
            } else {
                let elapsed = j - boundary;
                let t = elapsed % span;
                let mut v = read(boundary - span + t);
                if t < overlap {
                    let u = t as f32 / overlap as f32;
                    let old = read(boundary + t);
                    v = old + u * (v - old);
                }
                v * (-1.65 * elapsed as f32 / 24000.).exp()
            };
            *out += s * envelope(j);
        }
    });
}

#[no_mangle]
pub extern "C" fn finish() -> *const f32 {
    MIXER.with_borrow_mut(|m| {
        for sample in &mut m.output {
            let v = *sample * 0.85;
            let extra = (v.abs() - 0.8).max(0.);
            *sample = if extra > 0. {
                (0.8 + 0.15 * extra / (0.15 + extra)).copysign(v)
            } else {
                v
            };
        }
        m.output.as_ptr()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carries_voice_across_block_boundary_and_releases() {
        clear();
        MIXER.with_borrow_mut(|m| {
            m.layers[0].fill(1000);
            m.layers[1].fill(-500);
        });
        mix(BLOCK as i32 - 1, 3, 2, BANK, 1., 0.0005, 0.0002, 60);
        let prev = MIXER.with_borrow(|m| m.output[BLOCK - 1]);
        clear();
        mix(-1, 3, 2, BANK, 1., 0.0005, 0.0002, 60);
        MIXER.with_borrow(|m| {
            assert!((prev - 0.4).abs() < 1e-6);
            assert_eq!(m.output[..5], [prev, prev, prev, prev / 2., 0.]);
        });
    }

    #[test]
    fn long_sustain_is_seekable_and_finite() {
        MIXER.with_borrow_mut(|m| m.layers[0].fill(1200));
        for (step, key) in [(1., 60), (0.42, 21), (4., 108)] {
            clear();
            mix(0, 140000, 72, 57120, step, 0.0005, 0., key);
            let v = MIXER.with_borrow(|m| m.output[93943]);
            if step == 0.42 {
                assert!((v - 0.6).abs() < 1e-6);
            } else {
                assert!(v > 0. && v < 0.6);
            }
            clear();
            mix(-93943, 140000, 72, 57120, step, 0.0005, 0., key);
            MIXER.with_borrow(|m| assert_eq!(m.output[0], v));
        }
    }

    #[test]
    fn dense_chord_is_bounded_and_reset_clears_it() {
        clear();
        MIXER.with_borrow_mut(|m| m.layers[0].fill(-31000));
        for _ in 0..40 {
            mix(0, 200, 72, BANK, 1., 0.0001, 0., 72);
        }
        finish();
        MIXER.with_borrow(|m| assert!((-0.951..-0.8).contains(&m.output[0])));
        clear();
        MIXER.with_borrow(|m| assert!(m.output.iter().all(|x| *x == 0.)));
    }
}
