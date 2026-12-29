//! EXP151–160. The original contact solver remains available on the same input.
use super::{Bank, K, Key, Live, N, Row, dot, ease};

#[derive(Default)]
#[repr(C, align(16))]
pub(super) struct Contact {
    spring: Row,
    delta: Row,
    link: Row,
    divisor: Row,
    read: Row,
    push: Row,
    accel: f32,
    pub loss: Option<f32>,
    pub batch: bool,
}
impl Contact {
    pub fn configure(&mut self, k: &Key, dt: f64) {
        let sub = 176400u32.div_ceil((1. / dt).round() as u32);

        let h = dt / f64::from(sub);
        self.accel = (h * h / k.string.mass) as f32;
        for j in 0..N {
            let i = j % K;
            let split = k.string.split.get(i).copied().unwrap_or_default();
            self.spring[j] = (h * h * (k.string.w2[i] + if j < K { split } else { -split })) as f32;

            self.link[j] = self.accel * k.string.bridge[i] as f32;
        }
        self.loss = None;
        self.project(k);
    }
    pub fn project(&mut self, k: &Key) {
        for j in 0..N {
            let i = j % K;
            let a = k.string.strike[i] as f32;
            self.read[j] = a * if i >= 2 {
                1.
            } else if k.midi >= 31 {
                0.5
            } else if j < K {
                1.
            } else {
                0.
            };
            self.push[j] = a * self.accel;
        }
    }
}

impl Live {
    pub fn treble(&mut self, mask: u8) -> bool {
        if mask > 15 {
            return false;
        }
        if self.experiment == mask {
            return true;
        }
        // A pending reassignment must not read an earlier contact coordinate.
        if mask & 1 == 0 {
            for b in &mut self.banks {
                if b.hit.batch {
                    b.sync = true;
                    b.hit.batch = false;
                }
            }
        }
        self.experiment = mask;
        self.crown.clear();
        self.burst = None;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

pub(super) fn voice(k: &mut Key, mask: u8) {
    if k.midi <= 76 {
        return;
    }
    let t = ease((f64::from(k.midi) - 76.) / 29.);
    if mask & 2 != 0 {
        // More effective mass at the crown; the compression law also varies with velocity.
        k.hammer_mass *= 1. + 0.12 * t;
    }
    if mask & 4 != 0 {
        // Slow the first partial relative to the upper modes at the short end.
        k.string.damping[0] *= 1. - 0.27 * t;
    }
}

// Local modes of the upper bridge and the wood between ribs. Only the
// integrated contact force excites this short transient. No sampled noise.
pub(super) struct Crown {
    modes: [super::Knock; 3],
}
impl Crown {
    pub fn new(dt: f64) -> Self {
        Self {
            modes: [
                super::Knock::new(dt, 1820., 0.031),
                super::Knock::new(dt, 3650., 0.017),
                super::Knock::new(dt, 6180., 0.010),
            ],
        }
    }
    pub fn clear(&mut self) {
        for m in &mut self.modes {
            m.clear()
        }
    }
    pub fn radiate(&mut self, load: f32, rib: bool) -> f32 {
        let mut sound = 0.;
        for (m, amount) in self.modes.iter_mut().zip(if rib {
            [0.026, -0.044, 0.018]
        } else {
            [0.017, -0.032, 0.024]
        }) {
            m.v += amount * load;
            sound += m.sample();
        }
        sound
    }
}
impl Bank {
    // Keep the internal hammer clock. Unfold paired coordinates into
    // the two physical strings. Delta stores velocity times the substep.
    #[inline(never)]
    pub(super) fn batch_step(
        &mut self,
        k: &mut Key,
        tick: u64,
        sub: u32,
        dt: f64,
        soft: f64,
        bridge: f32,
        loss: f32,
    ) -> bool {
        let Some(s) = k.stroke else { return false };
        let f = self.course.flags;
        let weight = (1. - 0.23 * soft) * if f.on(67) { self.course.angle } else { 1. };
        let h = dt / f64::from(sub);
        let b = &mut self.hit;
        if tick <= s.tick || self.sync {
            self.sync = false;
            let inv = 1. / sub as f32;
            for i in 0..N {
                b.delta[i] = (self.delta[i] - 0.5 * self.spring[i] * self.x[i] * (1. - inv)) * inv;
            }
        }
        if tick <= s.tick {
            k.pos = weight * f64::from(dot(&self.x, &b.read)) - (s.hit * 0.001).min(0.00035);
        }
        if b.loss != Some(loss) {
            b.loss = Some(loss);
            for i in 0..N {
                b.divisor[i] = 1. / (1. + (self.drag[i] + loss * self.pad[i]) / sub as f32);
            }
        }
        let drive = b.link.map(|a| a * bridge);
        // Keep the modal states local across the four hammer ticks. Rounding
        // and force accumulation stay in the same order as in the reference.
        // self.x is already the end position of the preceding sample.
        // Only the substep velocity needs separate persistent storage.
        let mut pos = self.x;
        let mut delta = b.delta;
        for t in tick..tick + u64::from(sub) {
            let b = &self.hit;
            let gap = k.pos - weight * f64::from(dot(&pos, &b.read));
            let force = self.impact_force(
                gap,
                s.stiffness,
                t >= s.tick,
                h,
                soft,
                weight,
                k.hammer_mass,
                &mut k.speed,
                &mut k.pos,
            );
            let b = &mut self.hit;
            let load = (force * weight) as f32;
            // After separation most substeps have no contact. Keep checking
            // the gap at every tick: the hammer can still strike again.
            if load == 0. {
                for i in 0..N {
                    let a = drive[i] - b.spring[i] * pos[i];
                    delta[i] = (delta[i] + a) * b.divisor[i];
                    pos[i] += delta[i];
                }
            } else {
                for i in 0..N {
                    let a = drive[i] + b.push[i] * load - b.spring[i] * pos[i];
                    delta[i] = (delta[i] + a) * b.divisor[i];
                    pos[i] += delta[i];
                }
            }
        }
        let b = &mut self.hit;
        b.delta = delta;
        for i in 0..N {
            self.delta[i] = pos[i] - self.x[i];
        }
        self.x = pos;
        let clear =
            if self.fast && k.midi <= 60 && self.course.left && k.speed < 0. && k.pos < -0.00045 {
                // All terms in the bound are nonnegative. Once clearance
                // fails, adding the remaining modes cannot change that decision.
                let mut bound = 0.;
                for i in 0..K {
                    if self.frequency[i] > 0. {
                        let (x, v) = if i < 2 && k.midi >= 31 {
                            (
                                0.5 * (pos[i] + pos[K + i]),
                                0.5 * (b.delta[i] + b.delta[K + i]),
                            )
                        } else {
                            (pos[i], b.delta[i])
                        };
                        bound += k.string.strike[i].abs()
                            * (x.abs() as f64 + v.abs() as f64 / (h * self.frequency[i]));
                        if i == 1 && -k.pos <= 1.5 * bound + 0.00035 {
                            break;
                        }
                    }
                }
                -k.pos > 1.5 * bound + 0.00035
            } else {
                false
            };
        if (tick + u64::from(sub) - s.tick) as f64 * h >= 0.012 || clear {
            self.rebound = k.speed;
            k.stroke = None;
            b.batch = false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn piano(rate: u32, mask: u8) -> Live {
        let mut p = Live::new(rate, 2., 1.).unwrap();
        assert!(p.registers(7) && p.study(511) && p.horizon(super::super::horizon::ALL, 36, true));
        assert!(p.resonance(1048575) && p.treble(mask) && p.action(0., 0.15, 0.25));
        p
    }
    #[test]
    fn burst_threshold_and_reset() {
        let mut p = piano(48000, 15);
        assert!(!p.treble(16));
        for k in 21..32 {
            p.note_on(k, 120);
        }
        assert!(p.banks.iter().all(|b| !b.hit.batch));
        p.note_on(32, 120);
        assert_eq!(12, p.banks.iter().filter(|b| b.hit.batch).count());
        p.process(&mut [[0.; 3]; 600]);
        p.note_on(108, 115);
        assert!(!p.banks[87].hit.batch);
        assert!(p.treble(0));
        assert!(p.banks.iter().all(|b| !b.hit.batch));
        p.reset();
        assert!(p.burst.is_none());
    }

    #[test]
    fn contact_and_crown_survive_partial_blocks_and_panic() {
        for rate in [44100, 48000, 88200, 96000, 176400, 192000] {
            let mut p = piano(rate, 15);
            p.control(64, 127);
            for k in 21..=108 {
                p.note_on(k, 127);
            }
            let mut buf = vec![[0.; 3]; (rate / 30) as usize];
            for chunk in buf.chunks_mut(97) {
                p.process(chunk);
            }
            assert!(buf.iter().flatten().all(|x| x.is_finite()));
            assert!(buf.iter().flatten().any(|x| x.abs() > 1e-5));
            assert!(p.banks.iter().all(|b| b.course.touches > 0));
            p.control(120, 0);
            p.process(&mut buf[..128]);
            assert!(buf[..128].iter().flatten().all(|x| *x == 0.));
        }
    }
    #[test]
    fn isolated_hammer_uses_original_solver() {
        let mut p = piano(48000, 0);
        let mut q = piano(48000, 1);
        for k in [21, 60, 96, 108] {
            p.note_on(k, 107);
            q.note_on(k, 107);
            let mut a = [[0.; 3]; 1600];
            let mut b = a;
            p.process(&mut a);
            q.process(&mut b);
            assert_eq!(a, b);
        }
    }
}
