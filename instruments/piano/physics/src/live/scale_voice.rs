//! EXP1411–1500. Smooth register voicing on the instrument's existing paths.
//! Coefficients are applied at setup or at changes in strike velocity only.
use super::{Bank, K, Key, Live, ease};

impl Live {
    pub fn scale_voice(&mut self, enabled: u32) -> bool {
        if enabled > 1 {
            return false;
        }
        if self.scale_voice == (enabled == 1) {
            return true;
        }
        self.scale_voice = enabled == 1;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

// Interpolate adjacent anchors with flat end slopes. Gains are in dB,
// spectral weights are linear. Leave the coupled bridge forces unchanged.
fn curve(k: f64, nodes: &[(f64, f64)]) -> f64 {
    for pair in nodes.windows(2) {
        let [(l, a), (h, b)] = pair else {
            unreachable!()
        };
        if k <= *h {
            return a + (b - a) * ease((k - l) / (h - l));
        }
    }
    nodes.last().unwrap().1
}

pub(super) fn configure(b: &mut Bank, key: u8) {
    let k = f64::from(key);
    let db = curve(
        k,
        &[
            (21., -1.),
            (25., -2.0),
            (28., 0.),
            (35., -1.2),
            (43., -0.6),
            (48., 0.4),
            (54., 1.4),
            (63., 5.4),
            (68., 5.0),
            (74., 1.6),
            (79., 1.0),
            (86., 0.15),
            (91., -0.5),
            (96., -3.2),
            (101., -4.1),
            (108., -4.8),
        ],
    );
    let gain = 10f64.powf(db / 20.) as f32;
    let tip = ease((k - 93.) / 9.) as f32;
    b.bloom.prompt = (b.bloom.prompt - 0.48 * tip) * gain;
    b.bloom.body *= gain;
    b.bloom.rest *= gain;
    b.bloom.clear();

    if key < 45 {
        // The copper winding and the lobe overlap. Spread the correction
        // across the neighbouring wound strings to avoid an isolated notch.
        b.winding_depth = curve(
            k,
            &[
                (21., 0.05),
                (25., 0.0),
                (27., 0.5),
                (28., 0.4),
                (29., 0.33),
                (30., 0.),
                (34., 0.),
                (36., 0.16),
                (38., 0.),
                (42., 0.14),
                (45., 0.),
            ],
        ) as f32;
        b.refresh_winding();
    } else if key < 77 {
        let upper = curve(
            k,
            &[
                (45., 0.79),
                (48., 1.28),
                (55., 1.51),
                (60., 1.),
                (64., 0.73),
                (69., 1.),
                (74., 0.87),
                (77., 1.),
            ],
        ) as f32;
        b.lobe *= upper;
        b.second *= upper;
    }
}

pub(super) fn damp(k: &mut Key) {
    let factor = curve(
        f64::from(k.midi),
        &[
            (21., 0.93),
            (30., 1.0),
            (38., 0.98),
            (47., 0.96),
            (54., 1.04),
            (61., 1.),
            (68., 1.09),
            (73., 0.91),
            (77., 1.),
        ],
    );
    for d in &mut k.string.damping {
        *d *= factor;
    }
}

// Called after soft::voice has restored the current fundamental and pickup.
pub(super) fn treble(k: &mut Key, b: &mut Bank, even: bool) {
    if k.midi < 77 {
        return;
    }
    let m = f64::from(k.midi);
    if even {
        b.second *= super::continuity::pickup(k.midi, b.pickup.velocity);
    }
    let v = f64::from(b.pickup.velocity);
    let pp = 1. - ease((v - 38.) / 38.);
    let ff = ease((v - 76.) / 39.);
    let top = ease((m - 88.) / 10.);
    let factor = (1. - 0.33 * pp * top) * (1. - (0.10 - 0.04 * ff) * ease((m - 99.) / 7.));
    k.string.damping[0] *= factor;
    b.drag[0] *= factor as f32;
    b.drag[K] = b.drag[0];
    b.side.loss[0] *= factor as f32;
    // No boost of masked high harmonics on the last octave.
    let middle = 1. - pp - ff;
    // Local second-partial corrections are bounded and blended with
    // velocity. Preserve the existing choice in noisy soft windows.
    let (p, mid, f) = match k.midi {
        80 | 81 => (1., 1.22, 1.32),
        82 => (0.80, 0.74, 1.12),
        83 | 84 => (1.30, 0.75, 1.),
        85 => (1.48, 1.45, 1.32),
        86 => (1., 0.72, 0.70),
        87 => (1., 0.74, 1.30),
        88 => (1., 1.05, 1.22),
        89 => (1., 0.91, 1.43),
        90 | 92 | 94 => (1., 0.69, 1.),
        93 => (1., 1., 0.81),
        99 => (1., 1., 1.32),
        104 => (1., 1., 0.80),
        _ => return,
    };
    b.second *= (p * pp + mid * middle + f * ff) as f32;
}
