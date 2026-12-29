//! Linux VST3 measurements. Invoked by check-vst --concert.
use super::*;
use std::time::Instant;
type List = Input<Events, Vec<Event>>;
unsafe extern "system" fn count(p: Ptr) -> i32 {
    unsafe { (*p.cast::<List>()).value.len() as i32 }
}
unsafe extern "system" fn get(p: Ptr, i: i32, out: *mut Event) -> Answer {
    // SAFETY: table and vector belong to the active process call.
    let events = unsafe { &(*p.cast::<List>()).value };
    if out.is_null() || i < 0 || i as usize >= events.len() {
        return Answer::INVALID;
    }
    unsafe { *out = events[i as usize] };
    Answer::OK
}
static TABLE: Events = Events {
    unknown: UNK,
    count,
    get,
    add: no_event,
};
fn cpu() -> f64 {
    unsafe extern "C" {
        fn clock_gettime(clock: i32, t: *mut [i64; 2]) -> i32;
    }
    let mut t = [0; 2];
    // Linux x86_64 CLOCK_THREAD_CPUTIME_ID, timespec = two longs.
    assert_eq!(unsafe { clock_gettime(3, &mut t) }, 0);
    t[0] as f64 * 1000. + t[1] as f64 * 1e-6
}
pub fn rss() -> usize {
    std::fs::read_to_string("/proc/self/status")
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("VmRSS:"))
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap()
}
pub unsafe fn run(p: *mut Object<Processor>, n: usize, voices: usize, rate: usize) {
    let mut list = List {
        table: &TABLE,
        value: Vec::with_capacity(88),
    };
    let mut times = vec![];
    let mut load = 0.;
    let mut peak = 0f32;
    let mut first = None;
    let mut different = false;
    let mut guarded = 0;
    let mut left = vec![0.; n];
    let mut right = left.clone();
    let mut buffers = [left.as_mut_ptr(), right.as_mut_ptr()];
    let mut bus = BusBuffers {
        channels: 2,
        silence: 0,
        buffers: buffers.as_mut_ptr(),
    };
    let cycle = (rate * 133 / 1000 / n).max(4);
    unsafe {
        ok!(p, set_processing(1));
    }
    for i in 0..cycle * 24 {
        list.value.clear();
        let tick = i % cycle;
        if tick == 0 || tick == cycle * 3 / 4 {
            for j in 0..voices {
                let key = if voices == 88 {
                    21 + j
                } else {
                    [48, 55, 60, 64, 67, 72][j]
                };
                list.value.push(Event::key(
                    tick == 0,
                    0,
                    key as u8,
                    if voices == 88 { 120. / 127. } else { 0.63 },
                ))
            }
        }
        left.fill(f32::NAN);
        right.fill(f32::NAN);
        let mut block = ProcessData {
            mode: REALTIME,
            sample_size: SAMPLE_32,
            frames: n as i32,
            input_count: 0,
            output_count: 1,
            inputs: null_mut(),
            outputs: &raw mut bus,
            in_changes: null_mut(),
            out_changes: null_mut(),
            in_events: (&raw mut list).cast(),
            out_events: null_mut(),
            context: null_mut(),
        };
        let c = cpu();
        let start = Instant::now();
        // SAFETY: process buffers and the event list live until the host call returns.
        unsafe {
            ok!(p, process(&mut block));
        }
        let ms = start.elapsed().as_secs_f64() * 1e3;
        let used = cpu() - c;
        if i >= cycle * 4 {
            times.push(ms);
            load += used
        }
        for (j, (&l, &r)) in left.iter().zip(&right).enumerate() {
            assert!(l.is_finite() && r.is_finite());
            if first.is_none() && l.abs() > 1e-8 {
                first = Some(i * n + j)
            }
            peak = peak.max(l.abs().max(r.abs()));
            different |= l != r;
            guarded += usize::from(l.abs() >= 0.94999 || r.abs() >= 0.94999);
        }
    }
    unsafe {
        ok!(p, set_processing(0));
    }
    assert!(if voices == 0 {
        peak == 0.
    } else {
        peak > 0. && different
    });
    times.sort_by(f64::total_cmp);
    let len = times.len();
    let deadline = n as f64 * 1000. / rate as f64;
    let excess = times.iter().filter(|&&x| x > deadline).count();
    println!(
        "rate={rate} frames={n} notes={voices} first={first:?} avg={:.4} cpu={:.4} p50={:.4} p99={:.4} max={:.4} misses={excess}/{len} peak={peak:.5} guarded={guarded} rss_kib={}",
        times.iter().sum::<f64>() / len as f64,
        load / len as f64,
        times[len / 2],
        times[(len * 99).div_ceil(100) - 1],
        times[len - 1],
        rss()
    )
}
