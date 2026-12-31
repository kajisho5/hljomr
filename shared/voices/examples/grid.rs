//! Full input grid at maximum touch. Report raw peaks before protection.
use hljomr_voices::BANK;
fn main() {
    println!("name,midi,attack_peak,peak");
    for i in BANK {
        for m in 24..=96 {
            let mut v = i.start(48000, m, 1.).unwrap();
            let mut peak = 0f64;
            let mut attack = 0.;
            for k in 0..96000 {
                if k == 48000 {
                    v.release();
                }
                let x = v.raw_sample();
                assert!(x.is_finite());
                peak = peak.max(x.abs());
                if k == 9599 {
                    attack = peak;
                }
            }
            println!("{},{},{:.8},{:.8}", i.name, m, attack, peak);
        }
    }
}
