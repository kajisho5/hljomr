//! EXP-PNO-19. Render a batch of key-velocity-hundredths_of_a_cent probes.
use nocturne_physics::Piano;
use std::io::{BufWriter, Write};
use std::sync::atomic::{AtomicUsize, Ordering};

fn render((key, velocity, ticks): (u8, u8, u16)) {
    let cents = f64::from(ticks) / 100.;
    let mut piano = Piano::partial_keyboard(48000, 2., 1., &[(key, [cents; 2])]).unwrap();
    assert!(piano.note_on(key, f64::from(f32::from(velocity) / 127.)));
    let path = format!("results/tuning/{key}-{velocity}-{ticks}.f32");
    let temp = format!("{path}.part");
    let mut out = BufWriter::with_capacity(65536, std::fs::File::create(&temp).unwrap());
    let mut frames = [[0.; 8]; 480];
    for _ in 0..800 {
        piano.process(&mut frames);
        for frame in &frames {
            let y = (4. * frame[0]) as f32;
            assert!(y.is_finite() && y.abs() < 1.);
            out.write_all(&y.to_le_bytes()).unwrap();
        }
    }
    out.flush().unwrap();
    drop(out);
    std::fs::rename(temp, &path).unwrap();
    eprintln!("{path}");
}

fn main() {
    let mut jobs: Vec<_> = std::env::args()
        .skip(1)
        .map(|arg| {
            let mut fields = arg.split('-');
            let key: u8 = fields.next().unwrap().parse().unwrap();
            let velocity: u8 = fields.next().unwrap().parse().unwrap();
            let ticks: u16 = fields.next().unwrap().parse().unwrap();
            assert!(
                fields.next().is_none()
                    && (31..=108).contains(&key)
                    && (1..=127).contains(&velocity)
                    && ticks <= 300
            );
            (key, velocity, ticks)
        })
        .collect();
    assert!(
        !jobs.is_empty(),
        "expected key-velocity-hundredths, e.g. 72-87-150"
    );
    jobs.sort_unstable_by_key(|&(k, v, t)| (t, v, k));
    jobs.dedup();
    std::fs::create_dir_all("results/tuning").unwrap();
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..threads.min(4).min(jobs.len()) {
            scope.spawn(|| {
                while let Some(&job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    render(job);
                }
            });
        }
    });
}
