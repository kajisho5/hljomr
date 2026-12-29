//! Nominal layout before climate, end compliance, tuning and strike adjustments.
use nocturne_physics::live::Scale;
fn main() {
    println!(
        "key,strings,length_mm,core_mm,outer_mm,wrap_layers,linear_g_m,tension_N,B,nominal_strike_mm,width_mm,stretch_cent"
    );
    for key in 21..=108 {
        let g = Scale::model(key);
        let f = 440. * 2f64.powf((f64::from(key) - 69.) / 12.);
        let mu = g.tension / (2. * f * g.length).powi(2);
        println!(
            "{key},{},{:.4},{:.4},{:.4},{},{:.6},{:.3},{:.9},{:.4},{:.4},{:.4}",
            g.strings,
            g.length * 1000.,
            g.core * 1000.,
            g.outer * 1000.,
            g.layers,
            mu * 1000.,
            g.tension,
            g.rigidity,
            g.length * g.location * 1000.,
            g.width * 1000.,
            1200. * Scale::stretch(key).log2()
        );
    }
}
