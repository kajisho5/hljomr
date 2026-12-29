//! Linux private offline VST3 test. Read the controller mappings from the
//! loaded instrument. Deliver the same chord as record.rs in 97-frame blocks.
mod transitions;
use std::ffi::{c_char, c_void};
use std::ptr::null_mut;
use transitions::{ACTION, BLOCKS, BYPASS_ID, FRAMES, InputEvent};
use volund::glue::abi::vst3::*;
type Ptr = *mut c_void;
#[link(name = "dl")]
unsafe extern "C" {
    fn dlopen(file: *const c_char, flags: i32) -> Ptr;
    fn dlsym(handle: Ptr, name: *const c_char) -> Ptr;
    fn dlclose(handle: Ptr) -> i32;
}
// Each host object belongs to one synchronous process call. They are not
// retained by this plug-in. The first field always points at the matching ABI.
#[repr(C)]
struct Input<T, D> {
    table: *const T,
    value: D,
}
unsafe extern "system" fn query(_: Ptr, _: *const Id, out: *mut Ptr) -> Answer {
    if !out.is_null() {
        unsafe { *out = null_mut() }
    }
    Answer::NO_INTERFACE
}
unsafe extern "system" fn refs(_: Ptr) -> u32 {
    1
}
const UNK: Unknown = Unknown {
    query,
    add_ref: refs,
    release: refs,
};
unsafe extern "system" fn one(_: Ptr) -> i32 {
    1
}
type E = Input<Events, Event>;
unsafe extern "system" fn event(p: Ptr, i: i32, out: *mut Event) -> Answer {
    if i != 0 || out.is_null() {
        return Answer::INVALID;
    }
    unsafe { *out = (*p.cast::<E>()).value };
    Answer::OK
}
unsafe extern "system" fn no_event(_: Ptr, _: *mut Event) -> Answer {
    Answer::NO
}
const EVENTS_IN: Events = Events {
    unknown: UNK,
    count: one,
    get: event,
    add: no_event,
};
type Q = Input<Queue, (u32, i32, f64)>;
unsafe extern "system" fn param(p: Ptr) -> u32 {
    unsafe { (*p.cast::<Q>()).value.0 }
}
unsafe extern "system" fn point(p: Ptr, i: i32, t: *mut i32, x: *mut f64) -> Answer {
    if i != 0 || t.is_null() || x.is_null() {
        return Answer::INVALID;
    }
    unsafe {
        let (_, at, value) = (*p.cast::<Q>()).value;
        *t = at;
        *x = value
    };
    Answer::OK
}
unsafe extern "system" fn no_point(_: Ptr, _: i32, _: f64, _: *mut i32) -> Answer {
    Answer::NO
}
const PARAM: Queue = Queue {
    unknown: UNK,
    count: one,
    param,
    get: point,
    add: no_point,
};
type C = Input<Changes, Q>;
unsafe extern "system" fn queue(p: Ptr, i: i32) -> *mut Object<Queue> {
    if i != 0 {
        return null_mut();
    }
    unsafe { (&raw mut (*p.cast::<C>()).value).cast() }
}
unsafe extern "system" fn no_queue(_: Ptr, _: *const u32, _: *mut i32) -> *mut Object<Queue> {
    null_mut()
}
const CHANGES_IN: Changes = Changes {
    unknown: UNK,
    count: one,
    get: queue,
    add: no_queue,
};
macro_rules! call{($p:ident,$($m:ident).+($($arg:expr),*))=>{((*(*$p).table).$($m).+)($p.cast(),$($arg),*)}}
macro_rules! ok{($($a:tt)*)=>{assert_eq!(call!($($a)*),Answer::OK)}}
mod concert_probe;
fn main() {
    let mode = std::env::args().nth(1);
    let concert = mode.as_deref() == Some("--concert");
    let (size, voices, rate) = if concert {
        let a = std::env::args()
            .skip(2)
            .map(|v| v.parse::<usize>().unwrap())
            .collect::<Vec<_>>();
        assert!(
            a.len() == 3
                && matches!(a[1], 0..=6 | 88)
                && (1..=8192).contains(&a[0])
                && (8000..=192000).contains(&a[2]),
            "usage: check-vst --concert FRAMES NOTES(0..6 or 88) RATE"
        );
        (a[0], a[1], a[2])
    } else {
        (97, 0, 48000)
    };
    let rss = if concert { concert_probe::rss() } else { 0 };
    let start = std::time::Instant::now();
    // SAFETY: open only our known local binary. The ABI source is the same one
    // used for the build. Release each acquired interface before unloading.
    unsafe {
        let path = if concert {
            c"nocturne-concert/build/Nocturne Concert.vst3/Contents/x86_64-linux/Nocturne Concert.so"
        } else {
            c"nocturne-lab/build/Nocturne Lab.vst3/Contents/x86_64-linux/Nocturne Lab.so"
        };
        let h = dlopen(path.as_ptr(), 2);
        assert!(!h.is_null());
        let symbol = |name: &std::ffi::CStr| {
            let f = dlsym(h, name.as_ptr());
            assert!(!f.is_null());
            f
        };
        let enter: unsafe extern "system" fn(Ptr) -> bool =
            std::mem::transmute(symbol(c"ModuleEntry"));
        let exit: unsafe extern "system" fn() -> bool = std::mem::transmute(symbol(c"ModuleExit"));
        let get: unsafe extern "system" fn() -> *mut Object<Factory> =
            std::mem::transmute(symbol(c"GetPluginFactory"));
        assert!(enter(h));
        let fac = get();
        assert!(!fac.is_null());
        let mut info: ClassInfo = std::mem::zeroed();
        ok!(fac, class_info(0, &mut info));
        let mut ptr = null_mut();
        ok!(fac, create(&info.id, &COMPONENT, &mut ptr));
        assert!(!ptr.is_null());
        let c = ptr.cast::<Object<Component>>();
        ok!(c, base.initialize(null_mut()));
        ok!(c, base.unknown.query(&PROCESSOR, &mut ptr));
        assert!(!ptr.is_null());
        let p = ptr.cast::<Object<Processor>>();
        ok!(c, base.unknown.query(&MAPPING, &mut ptr));
        assert!(!ptr.is_null());
        let m = ptr.cast::<Object<Mapping>>();
        ok!(c, activate_bus(EVENT, INPUT, 0, 1));
        ok!(c, activate_bus(AUDIO, OUTPUT, 0, 1));
        let mut setup = ProcessSetup {
            mode: if concert { REALTIME } else { OFFLINE },
            sample_size: SAMPLE_32,
            max_frames: size as i32,
            rate: rate as f64,
        };
        ok!(p, setup_processing(&mut setup));
        ok!(c, set_active(1));
        if concert {
            println!(
                "load_ms={:.3} base_kib={rss} prepared_kib={} latency={}",
                start.elapsed().as_secs_f64() * 1000.,
                concert_probe::rss(),
                call!(p, latency())
            );
            concert_probe::run(p, size, voices, rate);
        } else if let Some(mode) = mode {
            assert_eq!(call!(p, latency()), 576);
            assert_eq!(mode, "--velocity");
            let mut pedal = 0;
            ok!(m, assignment(0, 0, 64, &mut pedal));
            for key in (36..=84).step_by(12) {
                for velocity in transitions::VELOCITIES {
                    let on = Event::key(true, 0, key, f32::from(velocity) / 127.);
                    let samples = render(
                        p,
                        &[(0, on)],
                        &[(0, pedal, 1.)],
                        97,
                        transitions::PROBE_FRAMES,
                        false,
                    );
                    let data: Vec<_> = samples.iter().flat_map(|x| x.to_le_bytes()).collect();
                    std::fs::write(format!("results/vst-probe-{key}-{velocity}.f32"), data)
                        .unwrap();
                }
            }
        } else {
            assert_eq!(call!(p, latency()), 576);
            let expected = std::fs::read("results/host.f32").unwrap();
            assert_eq!(expected.len(), 3 * 115200 * 4);
            for (trial, depth) in [0u8, 64, 127].into_iter().enumerate() {
                let mut events = vec![];
                for (at, key, velocity) in [
                    (13, 48, 83),
                    (1619, 55, 72),
                    (2917, 64, 75),
                    (18713, 48, 0),
                    (18903, 55, 0),
                    (19113, 64, 0),
                ] {
                    events.push((
                        at,
                        Event::key(velocity != 0, 0, key, velocity as f32 / 127.),
                    ));
                }
                let mut controls = vec![];
                for (at, ch, cc, v) in [
                    (5773, 0, 64, depth),
                    (24589, 1, 64, depth),
                    (26927, 0, 64, 0),
                    (69913, 1, 121, 0),
                ] {
                    let mut id = 0;
                    ok!(m, assignment(0, ch, cc, &mut id));
                    controls.push((at, id, f64::from(v) / 127.));
                }
                assert_eq!(events.len() + controls.len(), 10);
                let samples = render(p, &events, &controls, 97, 115200, false);
                let mut max_diff = 0f32;
                for (i, &x) in samples.iter().enumerate() {
                    let pos = 4 * (trial * 115200 + i);
                    let y = f32::from_le_bytes(expected[pos..pos + 4].try_into().unwrap());
                    assert!(y.is_finite());
                    max_diff = max_diff.max((x - y).abs());
                }
                println!(
                    "48 kHz, CC64={depth}, 115200 frames, max absolute deviation from CLAP {max_diff:.9e}"
                );
                assert!(max_diff < 1e-6);
            }
            for take in transitions::takes() {
                let mut events = Vec::new();
                let mut controls = Vec::new();
                for (time, event) in take.events {
                    match event {
                        InputEvent::Bypass(on) => controls.push((time, BYPASS_ID, f64::from(on))),
                        InputEvent::Midi([status, key, v]) => {
                            let channel = status & 15;
                            match status >> 4 {
                                8 | 9 => events.push((
                                    time,
                                    Event::key(status >> 4 == 9, channel, key, f32::from(v) / 127.),
                                )),
                                11 => {
                                    let mut id = 0;
                                    ok!(m, assignment(0, channel.into(), key.into(), &mut id));
                                    controls.push((time, id, f64::from(v) / 127.));
                                }
                                _ => unreachable!(),
                            }
                        }
                    }
                }
                for size in BLOCKS {
                    let samples = render(p, &events, &controls, size, FRAMES, take.reset);
                    transitions::save("vst", take.name, size, &samples);
                }
            }
        }
        ok!(c, set_active(0));
        ok!(c, base.terminate());
        call!(m, unknown.release());
        call!(p, unknown.release());
        call!(c, base.unknown.release());
        call!(fac, unknown.release());
        assert!(exit());
        assert_eq!(dlclose(h), 0);
    }
}

// SAFETY: p is the active offline processor configured for blocks up to 97 frames.
unsafe fn render(
    p: *mut Object<Processor>,
    events: &[(usize, Event)],
    controls: &[(usize, u32, f64)],
    size: usize,
    end: usize,
    reset: bool,
) -> Vec<f32> {
    let mut samples = Vec::with_capacity(end);
    unsafe {
        ok!(p, set_processing(1));
        let mut at = 0;
        let mut delivered = 0;
        while at < end {
            if reset && at == ACTION {
                ok!(p, set_processing(0));
                ok!(p, set_processing(1));
            }
            let limit = if reset && at < ACTION { ACTION } else { end };
            let n = (limit - at).min(size);
            let mut l = [f32::NAN; 97];
            let mut r = l;
            let mut buf = [l.as_mut_ptr(), r.as_mut_ptr()];
            let mut bus = BusBuffers {
                channels: 2,
                silence: 0,
                buffers: buf.as_mut_ptr(),
            };
            let mut block = ProcessData {
                mode: OFFLINE,
                sample_size: SAMPLE_32,
                frames: n as i32,
                input_count: 0,
                output_count: 1,
                inputs: null_mut(),
                outputs: &mut bus,
                in_changes: null_mut(),
                out_changes: null_mut(),
                in_events: null_mut(),
                out_events: null_mut(),
                context: null_mut(),
            };
            let mut event_in = E {
                table: &EVENTS_IN,
                value: Event::default(),
            };
            let mut changes = C {
                table: &CHANGES_IN,
                value: Q {
                    table: &PARAM,
                    value: (0, 0, 0.),
                },
            };
            for &(time, e) in events {
                if (at..at + n).contains(&time) {
                    assert!(block.in_events.is_null());
                    event_in.value = e;
                    event_in.value.time = (time - at) as i32;
                    block.in_events = (&raw mut event_in).cast();
                    delivered += 1;
                }
            }
            for &(time, id, x) in controls {
                if (at..at + n).contains(&time) {
                    assert!(block.in_changes.is_null());
                    changes.value.value = (id, (time - at) as i32, x);
                    block.in_changes = (&raw mut changes).cast();
                    delivered += 1;
                }
            }
            ok!(p, process(&mut block));
            assert_eq!(l[..n], r[..n]);

            assert!(l[..n].iter().all(|x| x.is_finite()));
            samples.extend_from_slice(&l[..n]);
            at += n;
        }
        ok!(p, set_processing(0));
        assert_eq!(delivered, events.len() + controls.len());
    }
    samples
}
