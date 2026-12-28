//! Minimal offline Linux host. The instrument is loaded through its exported
//! entry point, not linked to the underlying DSP crate. Run from package root.
#[allow(dead_code)]
#[path = "../private-core/src/formats/clap/abi.rs"]
mod abi;
use abi::*;
mod transitions;
use transitions::{ACTION, BLOCKS, BYPASS_ID, FRAMES, InputEvent};

enum Incoming {
    Midi(MidiEvent),
    Param(ParamValue),
}

use std::ffi::{CStr, CString, c_char, c_void};
use std::io::Write;
use std::ptr::{null, null_mut};
#[link(name = "dl")]
unsafe extern "C" {
    fn dlopen(file: *const c_char, flags: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, sym: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
    fn dlclose(handle: *mut c_void) -> i32;
}
unsafe extern "C" fn count(events: *const InputEvents) -> u32 {
    // SAFETY: ctx points to the vector created for this synchronous call.
    unsafe { (*(*events).ctx.cast::<Vec<Incoming>>()).len() as u32 }
}
unsafe extern "C" fn get(events: *const InputEvents, i: u32) -> *const Header {
    // SAFETY: the vector and its elements live until process returns.
    let list = unsafe { &*(*events).ctx.cast::<Vec<Incoming>>() };
    list.get(i as usize).map_or(null(), |m| match m {
        Incoming::Midi(v) => &v.header,
        Incoming::Param(v) => &v.header,
    })
}
unsafe extern "C" fn push(_: *const OutputEvents, _: *const Header) -> bool {
    true
}
unsafe extern "C" fn ext(_: *const Host, _: *const c_char) -> *const c_void {
    null()
}
unsafe extern "C" fn request(_: *const Host) {}
fn main() {
    let path = CString::new(
        std::fs::canonicalize("nocturne-lab/build/Nocturne Lab.clap")
            .unwrap()
            .as_os_str()
            .as_encoded_bytes(),
    )
    .unwrap();
    let host = Host {
        version: VERSION,
        data: null_mut(),
        name: c"Offline Lab".as_ptr(),
        vendor: c"Example".as_ptr(),
        url: c"https://example.invalid".as_ptr(),
        host_version: c"1".as_ptr(),
        get_extension: Some(ext),
        request_restart: Some(request),
        request_process: Some(request),
        request_callback: Some(request),
    };
    // SAFETY: this known local build uses the ABI declared by the same VOLUND
    // revision. Check pointers before dereferencing. No callback outlives dlclose.
    unsafe {
        let h = dlopen(path.as_ptr(), 2);
        assert!(!h.is_null(), "{:?}", CStr::from_ptr(dlerror()));
        let entry = dlsym(h, c"clap_entry".as_ptr())
            .cast::<Entry>()
            .as_ref()
            .unwrap();
        assert!((entry.init)(path.as_ptr()));
        let factory = (entry.get_factory)(PLUGIN_FACTORY.as_ptr())
            .cast::<PluginFactory>()
            .as_ref()
            .unwrap();
        assert_eq!((factory.count)(factory), 1);
        let desc = (factory.descriptor)(factory, 0).as_ref().unwrap();
        assert_eq!(CStr::from_ptr(desc.id), c"local.nocturne.piano-lab");
        let p = (factory.create)(factory, &host, desc.id).as_ref().unwrap();
        assert!((p.init)(p));
        let mode = std::env::args().nth(1);
        if let Some(mode) = mode {
            assert!((p.activate)(p, 48000., 1, 257));
            assert!((p.start_processing)(p));
            audition(p, &mode);
            (p.stop_processing)(p);
            (p.deactivate)(p);
            (p.destroy)(p);
            (entry.deinit)();
            assert_eq!(dlclose(h), 0);
            return;
        }
        let mut out = std::fs::File::create("results/host.f32").unwrap();
        for rate in [44100usize, 88200, 96000, 176400, 192000, 48000] {
            assert!((p.activate)(p, rate as f64, 1, 257));
            let latency = (p.get_extension)(p, LATENCY.as_ptr())
                .cast::<Samples>()
                .as_ref()
                .expect("clap.latency missing");
            let reported = (latency.get)(p) as usize;
            // The 176.4 kHz clock rounds 2116.8 ticks to 2117. At lower
            // rates the tick belongs to its containing output frame.
            let expected = match rate {
                44100 => 529,
                48000 => 576,
                88200 => 1058,
                96000 => 1152,
                176400 => 2117,
                192000 => 2304,
                _ => unreachable!(),
            };
            assert_eq!(reported, expected, "fixed travel time at {rate} Hz");
            assert!((p.start_processing)(p));
            // Start under a full pedal. A release before hammer motion must cancel
            // the strike. A deferred Note Off would produce a clearly audible hit.
            let trials: &[i16] = if rate == 48000 {
                &[-1, 0, 64, 127]
            } else {
                &[-1, 127]
            };
            for &depth in trials {
                let short = depth < 0;
                let end = if short {
                    rate / 16
                } else if rate == 48000 {
                    115200
                } else {
                    rate / 15
                };
                let sound = if short {
                    vec![
                        (0, [0xbf, 64, 127]),
                        (13, [0x90, 60, 80]),
                        (rate / 250, [0x80, 60, 0]),
                    ]
                } else {
                    vec![
                        (13, [0x90, 48, 83]),
                        (1619, [0x90, 55, 72]),
                        (2917, [0x90, 64, 75]),
                        (5773, [0xb0, 64, depth as u8]),
                        (18713, [0x80, 48, 0]),
                        (18903, [0x80, 55, 0]),
                        (19113, [0x80, 64, 0]),
                        (24589, [0xb1, 64, depth as u8]),
                        (26927, [0xb0, 64, 0]),
                        (69913, [0xb1, 121, 0]),
                    ]
                };
                let sound: Vec<_> = sound
                    .into_iter()
                    .map(|(t, m)| (t, InputEvent::Midi(m)))
                    .collect();
                let samples = render(p, &sound, &[31, 1, 127, 257, 17, 64], end + 512, Some(end));
                if short {
                    assert!(
                        samples.iter().all(|&x| x == 0.),
                        "finger released before strike at {rate}"
                    );
                    println!("{rate} Hz, early finger release under pedal silent");
                    continue;
                }
                let first = samples
                    .iter()
                    .position(|x| x.abs() > 1e-9)
                    .expect("no signal");
                let peak = samples.iter().fold(0f32, |p, x| p.max(x.abs()));
                let reset = samples[end..].iter().all(|&x| x == 0.);
                assert!((13 + reported..=13 + reported + rate / 1000).contains(&first));
                println!(
                    "{rate} Hz, depth {depth}, reported {reported}, first frame {first}, peak {peak:.7}, reset silence {reset}"
                );
                assert!(reset && peak > 1e-5 && peak < 1.);
                assert!(first >= 13 + rate * 11 / 1000 && first < 13 + rate * 16 / 1000);
                if rate == 48000 {
                    for x in &samples[..end] {
                        out.write_all(&x.to_le_bytes()).unwrap();
                    }
                }
            }
            if rate == 48000 {
                for take in transitions::takes() {
                    for size in BLOCKS {
                        (p.reset)(p);
                        let samples = render(
                            p,
                            &take.events,
                            &[size],
                            FRAMES,
                            take.reset.then_some(ACTION),
                        );
                        transitions::save("clap", take.name, size, &samples);
                    }
                }
            }
            (p.stop_processing)(p);
            (p.deactivate)(p);
        }
        (p.destroy)(p);
        (entry.deinit)();
        assert_eq!(dlclose(h), 0);
    }
}

// SAFETY: p must be active and processing, with max_frames >= all requested sizes.
unsafe fn render(
    p: &Plugin,
    sound: &[(usize, InputEvent)],
    sizes: &[usize],
    end: usize,
    reset: Option<usize>,
) -> Vec<f32> {
    let mut samples = Vec::with_capacity(end);
    let mut offset = 0;
    for &size in sizes.iter().cycle() {
        if offset == end {
            break;
        }
        if reset == Some(offset) {
            unsafe { (p.reset)(p) };
        }
        let n = size.min(reset.filter(|&t| t > offset).unwrap_or(end) - offset);
        let mut list: Vec<Incoming> = sound
            .iter()
            .filter(|(t, _)| (offset..offset + n).contains(t))
            .map(|&(t, event)| {
                let header = |kind, size: usize| Header {
                    size: size as u32,
                    time: (t - offset) as u32,
                    space: CORE_SPACE,
                    kind,
                    flags: 0,
                };
                match event {
                    InputEvent::Midi(data) => Incoming::Midi(MidiEvent {
                        header: header(MIDI, size_of::<MidiEvent>()),
                        port: 0,
                        data,
                    }),
                    InputEvent::Bypass(on) => Incoming::Param(ParamValue {
                        header: header(PARAM_VALUE, size_of::<ParamValue>()),
                        param: BYPASS_ID,
                        cookie: null_mut(),
                        note: -1,
                        port: -1,
                        channel: -1,
                        key: -1,
                        value: f64::from(on),
                    }),
                }
            })
            .collect();
        let events = InputEvents {
            ctx: (&raw mut list).cast(),
            size: Some(count),
            get: Some(get),
        };
        let output = OutputEvents {
            ctx: null_mut(),
            try_push: Some(push),
        };
        let mut left = [f32::NAN; 257];
        let mut right = [f32::NAN; 257];
        let mut data = [left.as_mut_ptr(), right.as_mut_ptr()];
        let mut buffer = AudioBuffer {
            data32: data.as_mut_ptr(),
            data64: null_mut(),
            channels: 2,
            latency: 0,
            constant_mask: 0,
        };
        let block = Process {
            steady_time: offset as i64,
            frames: n as u32,
            transport: null(),
            inputs: null(),
            outputs: &mut buffer,
            input_count: 0,
            output_count: 1,
            in_events: &events,
            out_events: &output,
        };
        assert_ne!(unsafe { (p.process)(p, &block) }, PROCESS_ERROR);
        assert!(left[..n].iter().all(|x| x.is_finite()));
        assert_eq!(left[..n], right[..n]);
        samples.extend_from_slice(&left[..n]);
        offset += n;
    }

    samples
}

// SAFETY: the caller activated this offline CLAP instance at 48 kHz.
unsafe fn audition(p: &Plugin, mode: &str) {
    use InputEvent::Midi;
    let save = |name: &str, frames, events: &[(usize, InputEvent)]| {
        unsafe { (p.reset)(p) };
        let samples = unsafe { render(p, events, &[257], frames, None) };
        let pcm: Vec<_> = samples.iter().flat_map(|x| x.to_le_bytes()).collect();
        std::fs::write(format!("results/{name}.f32"), pcm).unwrap();
    };
    match mode {
        "--cut-history" => {
            for (name, start) in [("cancelled", 37500), ("sounding", 11629)] {
                let mut events = [
                    (0, Midi([0xb0, 64, 127])),
                    (257, Midi([0x90, 48, 92])),
                    (start, Midi([0x91, 67, 90])),
                    (24137, Midi([0x80, 48, 0])),
                    (37800, Midi([0x81, 67, 0])),
                    (38400, Midi([0xb0, 120, 0])),
                    (81600, Midi([0xb1, 120, 0])),
                ];
                events.sort_by_key(|e| e.0);
                save(name, 115200, &events);
            }
        }
        "--listen" => {
            for (name, second) in [("solo", false), ("duet", true)] {
                let mut events = vec![(0, Midi([0xb0, 64, 127])), (257, Midi([0x90, 48, 92]))];
                if second {
                    events.push((11629, Midi([0x91, 67, 90])));
                    events.push((21533, Midi([0x81, 67, 0])));
                }
                events.push((24137, Midi([0x80, 48, 0])));
                events.push((38400, Midi([0xb0, 120, 0])));
                if second {
                    events.push((81600, Midi([0xb1, 120, 0])));
                }
                save(name, 115200, &events);
            }
        }
        "--keys" | "--bass" => {
            let range = if mode == "--bass" { 36..=47 } else { 48..=84 };
            for key in range {
                save(
                    &format!("key-{key}"),
                    115200,
                    &[(0, Midi([0xb0, 64, 127])), (0, Midi([0x90, key, 87]))],
                );
            }
        }
        "--register" | "--full-layer" => {
            let (prefix, frames) = if mode == "--register" {
                ("register", transitions::PROBE_FRAMES)
            } else {
                ("full", 115200)
            };
            let v: u8 = std::env::args().nth(2).expect("velocity").parse().unwrap();
            assert!((1..=127).contains(&v));
            for key in 21..=108 {
                save(
                    &format!("{prefix}-{key}-{v}"),
                    frames,
                    &[(0, Midi([0xb0, 64, 127])), (0, Midi([0x90, key, v]))],
                );
            }
        }
        "--velocity" | "--layer" => {
            let probe = mode == "--velocity";
            let velocities = if probe {
                transitions::VELOCITIES.to_vec()
            } else {
                let v: u8 = std::env::args().nth(2).expect("velocity").parse().unwrap();
                assert!((1..=127).contains(&v));
                vec![v]
            };
            for v in velocities {
                for key in 36..=84 {
                    if probe && key % 12 != 0 {
                        continue;
                    }
                    let events = [(0, Midi([0xb0, 64, 127])), (0, Midi([0x90, key, v]))];
                    if probe {
                        save(
                            &format!("probe-{key}-{v}"),
                            transitions::PROBE_FRAMES,
                            &events,
                        );
                    } else {
                        save(&format!("layer-{key}-{v}"), 115200, &events);
                    }
                }
            }
        }
        _ => panic!(
            "expected --cut-history, --listen, --bass, --keys, --velocity, --layer V, --full-layer V or --register V"
        ),
    }
}
