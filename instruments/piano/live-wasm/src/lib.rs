//! One browser audio processor owns one instance. Allocate only on init.
use nocturne_physics::live::{Live, Radiation};
use std::cell::RefCell;
mod clock;
const BLOCK: usize = 128;
struct Instrument {
    live: Live,
    clock: clock::Clock,
    output: [Radiation; BLOCK],
}
thread_local! {
    static VOICE: RefCell<Option<Instrument>> = const {RefCell::new(None)};
}
#[no_mangle]
pub extern "C" fn init(rate: u32, spread: f64, coupling: f64) -> *const Radiation {
    let Ok(live) = Live::new(rate, spread, coupling) else {
        return std::ptr::null();
    };
    VOICE.with_borrow_mut(|slot| {
        slot.insert(Instrument {
            live,
            clock: clock::Clock::new(rate),
            output: [[0.; 3]; BLOCK],
        })
        .output
        .as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn environment(temp: f64, rh: f64, hours: f64, pitch: u16) -> bool {
    VOICE.with_borrow_mut(|slot| {
        slot.as_mut()
            .is_some_and(|p| p.live.set_environment(temp, rh, hours, pitch).is_ok())
    })
}

// MIDI note on/off are 1 and 0. CCs use their actual controller number.
#[no_mangle]
pub extern "C" fn event(kind: u8, key: u8, value: u8) {
    VOICE.with_borrow_mut(|slot| {
        if let Some(p) = slot {
            if kind == 120 {
                p.clock.reset();
            }
            dispatch(&mut p.live, kind, key, value);
        }
    });
}

fn dispatch(live: &mut Live, kind: u8, key: u8, value: u8) {
    match kind {
        1 => {
            live.note_on(key, value);
        }
        0 => live.release(key, value),
        _ => live.control(kind, value),
    }
}

// These two calls form one independent hand-input protocol. A full event
// queue is an explicit failure, never an instruction to steal voices.
#[no_mangle]
pub extern "C" fn queue_key(kind: u8, key: u8, value: u8) -> bool {
    VOICE.with_borrow_mut(|slot| {
        slot.as_mut()
            .is_some_and(|p| p.clock.push([kind, key, value]))
    })
}

#[no_mangle]
pub extern "C" fn perform(n: usize) -> usize {
    if n == 0 || n > BLOCK {
        return 0;
    }
    VOICE.with_borrow_mut(|slot| {
        let Some(p) = slot else { return 0 };
        p.clock.render(&mut p.live, &mut p.output[..n]);
        p.clock.minimum
    })
}

#[no_mangle]
pub extern "C" fn render(start: usize, end: usize) {
    if start >= end || end > BLOCK {
        return;
    }
    VOICE.with_borrow_mut(|slot| {
        if let Some(p) = slot {
            p.live.process(&mut p.output[start..end]);
        }
    });
}

#[no_mangle]
pub extern "C" fn action(hardness: f32, wear: f32, mechanical: f32) -> bool {
    VOICE.with_borrow_mut(|slot| {
        slot.as_mut()
            .is_some_and(|v| v.live.action(hardness, wear, mechanical))
    })
}

#[no_mangle]
pub extern "C" fn registers(mask: u8) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|v| v.live.registers(mask)))
}

#[no_mangle]
pub extern "C" fn study(flags: u16) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|v| v.live.study(flags)))
}

#[no_mangle]
pub extern "C" fn horizon(low: u32, high: u32, count: usize, fast: bool) -> bool {
    let bits = u64::from(low) | (u64::from(high) << 32);
    VOICE.with_borrow_mut(|slot| {
        slot.as_mut()
            .is_some_and(|v| v.live.horizon(bits, count, fast))
    })
}
#[no_mangle]
pub extern "C" fn hall(lid: f32, width: f32, people: f32, floor: f32) -> bool {
    VOICE.with_borrow_mut(|slot| {
        slot.as_mut()
            .is_some_and(|v| v.live.hall(lid, width, people, floor))
    })
}

#[no_mangle]
pub extern "C" fn resonance(mask: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|v| v.live.resonance(mask)))
}

#[no_mangle]
pub extern "C" fn treble(mask: u8) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|v| v.live.treble(mask)))
}

#[no_mangle]
pub extern "C" fn grand(mask: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|v| v.live.grand(mask)))
}

/// Select the lower-latency scheduler before the first event.
#[no_mangle]
pub extern "C" fn realtime() -> usize {
    VOICE.with_borrow_mut(|slot| slot.as_mut().map_or(0, |p| p.clock.realtime()))
}
#[no_mangle]
pub extern "C" fn concert(mask: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|p| p.live.concert(mask)))
}

#[no_mangle]
pub extern "C" fn radiation(mask: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|p| p.live.radiation(mask)))
}

#[no_mangle]
pub extern "C" fn voicing(mask: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|p| p.live.voicing(mask)))
}

#[no_mangle]
pub extern "C" fn afterglow(mask: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|p| p.live.afterglow(mask)))
}

#[no_mangle]
pub extern "C" fn projection(mask: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|p| p.live.projection(mask)))
}

#[no_mangle]
pub extern "C" fn reduction(mask: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|p| p.live.reduction(mask)))
}

#[no_mangle]
pub extern "C" fn balance(value: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|p| p.live.balance(value)))
}

#[no_mangle]
pub extern "C" fn paths(mask: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|p| p.live.paths(mask)))
}

#[no_mangle]
pub extern "C" fn prepare_profile(model: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|v| v.live.prepare_profile(model)))
}

#[cfg(feature = "decay-probe")]
#[no_mangle]
pub extern "C" fn decay_probe(loss: f64, spread: f64, gain: f64) -> bool {
    VOICE.with_borrow_mut(|slot| {
        slot.as_mut()
            .is_some_and(|v| v.live.decay_probe(loss, spread, gain))
    })
}

#[no_mangle]
pub extern "C" fn decay(mask: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|v| v.live.decay(mask)))
}

#[cfg(feature = "decay-probe")]
#[no_mangle]
pub extern "C" fn soft_probe(key: u8, mode: u32, a: f64, b: f64) -> bool {
    VOICE.with_borrow_mut(|slot| {
        slot.as_mut()
            .is_some_and(|v| v.live.soft_probe(key, mode, a, b))
    })
}

#[no_mangle]
pub extern "C" fn soft_tone(value: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|v| v.live.soft_tone(value)))
}

#[no_mangle]
pub extern "C" fn frame(mask: u32) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|v| v.live.frame(mask)))
}
#[cfg(feature = "decay-probe")]
#[no_mangle]
pub extern "C" fn frame_probe(a: f64, c: f64, upper: f64, loss: f64) -> bool {
    VOICE.with_borrow_mut(|slot| {
        slot.as_mut()
            .is_some_and(|v| v.live.frame_probe(a, c, upper, loss))
    })
}

#[cfg(feature = "decay-probe")]
#[no_mangle]
pub extern "C" fn hold_receiver(key: u8) -> bool {
    VOICE.with_borrow_mut(|slot| slot.as_mut().is_some_and(|v| v.live.hold_receiver(key)))
}
#[cfg(feature = "decay-probe")]
#[no_mangle]
pub extern "C" fn receiver_motion(key: u8) -> f64 {
    VOICE.with_borrow(|slot| {
        slot.as_ref()
            .map_or(f64::NAN, |v| v.live.receiver_motion(key))
    })
}
