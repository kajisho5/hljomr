//! Attack sweep only. No recordings. Include the slowest, weakest strikes.
use nocturne_physics::live::Live;
fn main() {
    let mut piano = Live::new(48000, 2., 1.).unwrap();
    let mask = std::env::args()
        .nth(1)
        .map(|s| s.parse().unwrap())
        .unwrap_or(0);
    assert!(piano.registers(mask));
    if let Some(flags) = std::env::args().nth(2) {
        assert!(piano.study(flags.parse().unwrap()));
    }
    if let Some(n) = std::env::args().nth(3) {
        assert!(piano.horizon(
            nocturne_physics::live::horizon::ALL,
            n.parse().unwrap(),
            true
        ));
    }
    let mut frames = vec![[0.; 3]; 2048];
    let mut peak = 0f32;
    let mut quiet = f32::MAX;
    let mut dips = 0;
    for key in 21..=108 {
        let mut last = 0.;
        for v in 1..=127 {
            piano.reset();
            assert!(piano.note_on(key, v));
            piano.process(&mut frames);
            let mut energy = 0.;
            for sample in &frames {
                let x = sample.iter().sum::<f32>();
                assert!(x.is_finite() && x.abs() < 1., "{key}/{v}: {x}");
                peak = peak.max(x.abs());
                energy += x * x;
            }
            assert!(energy > 1e-12, "{key}/{v} attack below floor");
            quiet = quiet.min(energy);
            if energy < last {
                dips += 1;
            }
            last = energy;
        }
    }
    println!(
        "88 x 127, 2048 frames each, raw peak {peak}, lowest RMS {}, adjacent energy decreases {dips}",
        (quiet / 2048.).sqrt()
    );
}
