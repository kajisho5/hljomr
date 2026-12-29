//! EXP1761. Redistribute energy already present in the two speaking modes.
//! No new oscillator. All coefficients are evaluated at setup or a change
//! of strike velocity. The scalar and packed solvers consume the same data.
use super::{Bank, K, Key, ease};

pub(super) fn attack(b: &mut Bank, key: u8) {
    let top = ease((f64::from(key) - 92.) / 8.) as f32;
    // The top octave's fundamental itself occupies the presence band.
    // Back off the fast and body paths, leaving the resting tail alone.
    b.bloom.prompt *= 1. - 0.48 * top;
    b.bloom.body *= 1. - 0.32 * top;
    b.bloom.clear();
}

pub(super) fn partial(k: &mut Key, b: &mut Bank, dt: f64, wear: f32) {
    let v = f64::from(b.pickup.velocity);
    // pp, mf and ff pickup factors and change in second-mode loss (s^-1).
    // No cents offset. Reshape radiation, not the hammer's contact impulse.
    let (pp, mf, ff, loss) = match k.midi {
        83 => (1.0, 1.18, 1.0, 0.),
        84 => (1.0, 2.0, 1.09, 0.15),
        85 => (0.87, 0.60, 0.71, 0.50),
        86 => (2.25, 6.0, 3.70, -0.50),
        87 => (1.70, 8.4, 2.60, -0.25),
        88 => (1.18, 1.85, 1.30, -0.32),
        89 => (1.12, 1.26, 0.95, -0.12),
        90 => (1., 1.19, 1., 0.),
        91 => (0.97, 0.87, 0.85, 0.),
        _ => return,
    };
    let gain = mf + (pp - mf) * (1. - ease((v - 38.) / 38.)) + (ff - mf) * ease((v - 76.) / 39.);
    b.second *= gain as f32;
    // Reconstruct from baseline on each edit. Never compound on restrikes.
    let base = b.base_loss[1];
    let d = (base + loss).max(0.62 * base) * (1. + f64::from(wear) * (0.25 + 1.5 / 13.));
    k.string.damping[1] = d;
    k.string.loss_key = None;
    b.hit.loss = None;
    b.drag[1] = (2. * d * dt) as f32;
    b.drag[K + 1] = b.drag[1];
}
