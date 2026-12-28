//! Synchronous WebAssembly binding. Scratch storage is private per instance,
//! never retained by the JS adapter. No imports, locks or audio buffers.
use super::*;
use std::cell::RefCell;

#[derive(Default)]
struct State {
    body: Option<Body>,
    output: [f64; 30],
}
thread_local! {static STATE:RefCell<State>=RefCell::new(State::default());}

#[no_mangle]
pub extern "C" fn prepare(
    x: f64,
    z: f64,
    h: f64,
    yaw_deg: f64,
    lean_deg: f64,
    height: f64,
    shoulders: f64,
    pose: u32,
    fabric: u32,
) -> bool {
    STATE.with_borrow_mut(|s| {
        s.body = None;
        let posture = match pose {
            0 => Posture::Seated,
            1 => Posture::Standing,
            2 => Posture::Listening,
            _ => return false,
        };
        let clothing = match fabric {
            0 => Clothing::Light,
            1 => Clothing::Regular,
            2 => Clothing::Heavy,
            _ => return false,
        };
        s.body = Person {
            floor: Point { x, z, h },
            yaw_deg,
            lean_deg,
            height,
            shoulders,
            posture,
            clothing,
        }
        .prepare()
        .ok();
        s.body.is_some()
    })
}
#[no_mangle]
pub extern "C" fn path(
    x: f64,
    z: f64,
    h: f64,
    rx: f64,
    rz: f64,
    rh: f64,
    full: bool,
) -> *const f64 {
    STATE.with_borrow_mut(|s| {
        let Some(body) = &s.body else {
            return std::ptr::null();
        };
        let a = Point { x, z, h };
        let b = Point {
            x: rx,
            z: rz,
            h: rh,
        };
        let out = &mut s.output;
        if full {
            let Ok(t) = body.trace(a, b) else {
                return std::ptr::null();
            };
            out[..3].copy_from_slice(&t.transmission);
            out[3..6].copy_from_slice(&body.absorption());
            for (slot, p) in out[6..].as_chunks_mut::<8>().0.iter_mut().zip(t.scatter) {
                slot.copy_from_slice(&[
                    p.centre.x,
                    p.centre.z,
                    p.centre.h,
                    p.metres,
                    p.gain[0],
                    p.gain[1],
                    p.gain[2],
                    p.cutoff_hz,
                ]);
            }
        } else {
            let Ok(t) = body.transmission(a, b) else {
                return std::ptr::null();
            };
            out[..3].copy_from_slice(&t);
        }
        out.as_ptr()
    })
}
