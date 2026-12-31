//! Four independent keys per SIMD vector, only between contact events.
//! Preserve the scalar order of every sum into the shared board.
use super::{Bank, J, K, N, Piano, Radiation};
use std::array::from_fn;
use std::ops::{Add, Div, Mul, Sub};

#[derive(Clone, Copy, Default)]
#[repr(align(16))]
struct Q([f32; 4]);
fn q(x: f32) -> Q {
    Q([x; 4])
}
macro_rules! op {
    ($trait:ident,$name:ident,$symbol:tt)=>{
        impl $trait for Q {
            type Output=Self;
            #[inline(always)]
            fn $name(self,rhs:Self)->Self {
                Self(from_fn(|i|self.0[i] $symbol rhs.0[i]))
            }
        }
    }
}
op!(Add,add,+);
op!(Sub,sub,-);
op!(Mul,mul,*);
op!(Div,div,/);

#[derive(Clone, Default)]
pub(super) struct Group {
    x: [Q; N],
    v: [Q; N],
    spring: [Q; N],
    drag: [Q; N],
    pad: [Q; N],
    contact: [Q; N],
    bridge: [Q; N],
    projection: [Q; J],
    project: [[f32; J]; 4],
    previous: Q,
    correction: Q,
    radiation: Q,
    scale: Q,
    second: Q,
    lobe: Q,
    junction: Q,
    aperture: Q,
    slope: Q,
    partner_x: [Q; 3],
    partner_v: [Q; 3],
    partner_g: [Q; 3],
    partner_d: [Q; 3],
    resistance: [Q; 3],
    fx: Q,
    fv: Q,
    fg: Q,
    fd: Q,
    link: Q,
    tx: Q,
    tv: Q,
    tg: Q,
    td: Q,
    segment: Q,
    footprint: [Q; 5],
    winding: Q,
    speed_loss: Q,
    split: Q,
    exchange: Q,
    differential: Q,
    pan: Q,
    sx: [Q; 4],
    sv: [Q; 4],
    sg: [Q; 4],
    sl: [Q; 4],
    load: [Q; 4],
    ret: Q,
    cx: [Q; 4],
    cv: [Q; 4],
    cg: [Q; 4],
    cd: [Q; 4],
    gain: [Q; 4],
    decay: Q,
    detune: Q,
    loss: Q,
    envelope: Q,
    last: Q,
    rest: Q,
    fast: Q,
    slow: Q,
    a: Q,
    b: Q,
    level: Q,
    smooth: Q,
    dt: Q,
}

pub(super) fn pack(
    groups: &mut [Group],
    banks: &[Bank],
    p: &Piano,
    n: usize,
    dt: f32,
    packed: bool,
) -> bool {
    if !(32..=256).contains(&n) || banks.len() != 4 * groups.len() {
        return false;
    }
    let end = p.tick.saturating_add(n as u64 * u64::from(p.sub));
    // No contact or damper transition is allowed inside this call. The
    // envelope bound keeps the per-sample sleep check false for <=256 steps.
    if !banks.iter().zip(&p.keys).all(|(b, k)| {
        k.env == 0.
            && (k.held || (p.pedal == 1. && p.target == 1.) || (k.midi >= 90 && !k.captured))
            && k.cut_until <= p.tick
            && k.stroke.is_none_or(|s| s.tick >= end)
            && b.bottom == 0
            && b.course.envelope > 1e-6
            && !b.course.silent
            && b.course.rebound == 0.
            && b.pickup.left == 0
            && b.side.last == 0.
            && b.side.delayed == 0.
    }) {
        return false;
    }
    // Free blocks store the final state back into both layouts. Reuse the
    // transposed copy only after checking eligibility for this entire block.
    if packed {
        return true;
    }
    for (g, r) in groups.iter_mut().zip(banks.chunks_exact(4)) {
        macro_rules! row {($($f:ident).+)=>{from_fn(|j|Q(from_fn(|i|r[i].$($f).+[j]))) }}
        macro_rules! col {($($f:ident).+)=>{Q(from_fn(|i|r[i].$($f).+)) }}
        g.x = row!(x);
        g.v = row!(delta);
        g.spring = row!(spring);
        g.drag = row!(drag);
        g.pad = row!(pad);
        g.contact = row!(contact);
        g.bridge = row!(bridge);
        g.projection = row!(projection);
        g.project = from_fn(|i| r[i].projection);
        g.previous = col!(previous);
        g.correction = col!(correction);
        g.radiation = col!(radiation);
        g.scale = q(0.00032) * col!(scale);
        g.second = col!(second);
        g.lobe = col!(lobe);
        g.aperture = col!(aperture);
        g.slope = col!(slope);
        g.fx = Q(from_fn(|i| r[i].fourth[0]));
        g.fv = Q(from_fn(|i| r[i].fourth[1]));
        g.fg = col!(fourth_g);
        g.fd = col!(fourth_d);
        g.link = col!(fourth_link);
        g.partner_x = row!(partner_x);
        g.partner_v = row!(partner_v);
        g.partner_g = row!(partner_g);
        g.partner_d = row!(partner_d);
        g.resistance = row!(resistance);

        g.junction = col!(junction);
        g.tx = Q(from_fn(|i| r[i].transverse[0]));
        g.tv = Q(from_fn(|i| r[i].transverse[1]));
        g.tg = col!(transverse_g);
        g.td = col!(transverse_d);
        g.segment = col!(segment);
        g.footprint = row!(footprint);
        g.winding = col!(winding);
        g.speed_loss = col!(speed_loss);
        g.split = q(0.00035) * g.spring[0];
        g.exchange = col!(exchange);
        g.differential = col!(differential);
        g.pan = col!(side.pan);
        g.ret = col!(side.return_gain);
        g.sx = row!(side.x);
        g.sv = row!(side.v);
        g.sg = row!(side.g);
        g.sl = row!(side.loss);
        g.load = row!(side.load);
        g.cx = row!(course.x);
        g.cv = row!(course.v);
        g.cg = row!(course.g);
        g.cd = row!(course.drag);
        g.gain = row!(course.gain);
        g.decay = col!(course.decay);
        g.detune = col!(course.detune);
        g.loss = col!(course.loss);
        g.envelope = col!(course.envelope);
        g.last = col!(course.last);
        g.rest = col!(bloom.rest);
        g.fast = col!(bloom.fast);
        g.slow = col!(bloom.slow);
        g.a = col!(bloom.a);
        g.b = col!(bloom.b);
        g.level = col!(bloom.level);
        g.smooth = col!(bloom.smooth);
        g.dt = q(2. * dt);
    }
    true
}

impl Group {
    pub fn store(&self, banks: &mut [Bank]) {
        for (i, b) in banks.iter_mut().enumerate() {
            b.x = from_fn(|j| self.x[j].0[i]);
            b.delta = from_fn(|j| self.v[j].0[i]);
            b.previous = self.previous.0[i];
            b.transverse = [self.tx.0[i], self.tv.0[i]];
            b.fourth = [self.fx.0[i], self.fv.0[i]];
            b.partner_x = from_fn(|j| self.partner_x[j].0[i]);
            b.partner_v = from_fn(|j| self.partner_v[j].0[i]);
            b.impulse = 0.;
            b.side.x = from_fn(|j| self.sx[j].0[i]);
            b.side.v = from_fn(|j| self.sv[j].0[i]);
            b.course.x = from_fn(|j| self.cx[j].0[i]);
            b.course.v = from_fn(|j| self.cv[j].0[i]);
            b.course.envelope = self.envelope.0[i];
            b.course.last = self.last.0[i];
            b.bloom.a = self.a.0[i];
            b.bloom.b = self.b.0[i];
            b.bloom.level = self.level.0[i];
        }
    }
    #[inline(never)]
    #[allow(clippy::needless_range_loop, clippy::too_many_arguments)]
    // Keep the order of the bridge, unison and wire expressions in Live::step.
    pub fn run(
        &mut self,
        key: usize,
        end: f32,
        load: &mut f32,
        panel: &[f32; J],
        force: &mut [f32; J],
        drive: &mut [f32; 3],
        zones: &mut [f32; 2],
        y: &mut Radiation,
        bloom: bool,
    ) {
        let mut xb = q(0.);
        for j in 0..J {
            xb = xb + self.projection[j] * q(panel[j]);
        }
        xb = xb + q(end);
        let mut s = [q(0.); 4];
        for i in 0..4 {
            let product = |j: usize| self.bridge[j] * self.x[j];
            s[i] = q(0.) + product(i) + product(i + 4) + product(i + 8) + product(i + 12);
        }
        let d = (s[0] + s[1]) + (s[2] + s[3]) + self.sx[0] * self.ret;
        let motion = d - self.previous;
        self.previous = d;
        let reaction = d - self.correction * xb;
        for i in 0..4 {
            *load += reaction.0[i];
            for j in 0..J {
                force[j] += self.project[i][j] * reaction.0[i];
            }
        }
        if self.junction.0.iter().any(|v| *v != 0.) {
            let slip = self.junction * (self.v[2] - self.tv);
            self.v[2] = self.v[2] - slip;
            let a = q(-1.) * self.tg * self.tx;
            let drag = self.td + self.speed_loss * self.pad[2];
            let next = self.tv + slip;
            self.tv = next + (a - drag * (next + q(0.5) * a));
            self.tx = self.tx + self.tv;
        }
        let mut extra = [q(0.); 3];
        if self.resistance[0].0.iter().any(|v| *v > 0.) {
            for (j, out) in extra.iter_mut().enumerate() {
                let x = self.partner_x[j];
                let v = self.partner_v[j];
                let slip = self.resistance[j] * (self.v[j + 3] - v);
                self.v[j + 3] = self.v[j + 3] - slip;
                let next = v + slip / q(2.0);
                let a = q(-1.) * self.partner_g[j] * x;
                let drag = self.partner_d[j] + self.speed_loss * self.pad[j + 3];
                let v = next + (a - drag * (next + q(0.5) * a));
                self.partner_x[j] = x + v;
                self.partner_v[j] = v;
                *out = v * q(-0.1);
            }
        }
        if self.link.0.iter().any(|v| *v != 0.) {
            let slip = self.link * (self.v[3] - self.fv);
            self.v[3] = self.v[3] - slip;
            let a = q(-1.) * self.fg * self.fx;
            let drag = self.fd + self.speed_loss * self.pad[3];
            let next = self.fv + slip;
            self.fv = next + (a - drag * (next + q(0.5) * a));
            self.fx = self.fx + self.fv;
        }
        let base = (self.v[0] + self.v[K]) * q(0.5);
        let mut velocity =
            q(0.5) * (self.v[0] + self.v[K] - self.second * (self.v[1] + self.v[K + 1]));
        if key < 31 {
            let single = self.v[0] - self.second * self.v[1];
            for i in 0..4 {
                if key + i < 31 {
                    velocity.0[i] = single.0[i];
                }
            }
        }
        let bridge = self.scale * motion;
        let mut direct = self.radiation * velocity + bridge;
        // radiation::observe ends this pickup at MIDI 73, exactly on a
        // SIMD boundary. The modes still drive the soundboard.
        if key < 73 {
            direct = direct
                + self.lobe
                    * (self.aperture * self.v[2]
                        - q(0.84) * (self.v[3] + q(0.45) * self.fv + extra[0])
                        + q(0.64) * (self.v[4] + extra[1])
                        - q(0.45) * (self.v[5] + extra[2]));
        } else {
            debug_assert!(self.lobe.0.iter().all(|&a| a == 0.));
        }
        if self.slope.0.iter().any(|v| *v != 0.) {
            direct = direct
                + self.radiation
                    * self.slope
                    * (self.v[0] - self.v[K] - self.second * (self.v[1] - self.v[K + 1]));
        }
        if self.segment.0.iter().any(|x| *x != 0.) {
            let v = &self.v;
            direct = direct
                + self.segment
                    * (self.footprint[0] * (v[4] - v[5])
                        + self.footprint[1] * (v[6] - v[7])
                        + self.footprint[2] * (v[8] - v[9])
                        + self.footprint[3] * (v[10] - v[11])
                        + self.footprint[4] * (v[12] - v[13]));
        }
        if key < 49 && self.winding.0.iter().any(|x| *x != 0.) {
            let v = &self.v;
            direct = direct
                + self.winding
                    * (((v[4] - v[5]) + (v[6] - v[7]))
                        + ((v[8] - v[9]) + (v[10] - v[11]))
                        + (v[12] - v[13]));
        }
        let bend = self.detune * self.envelope;
        for i in [0, K] {
            self.v[i] = self.v[i] - bend * self.spring[i] * self.x[i];
        }
        let mut split = self.split * (self.x[0] - self.x[K]);
        if key < 31 {
            for i in 0..4 {
                if key + i < 31 {
                    split.0[i] = 0.;
                }
            }
        }
        self.v[0] = self.v[0] - split;
        self.v[K] = self.v[K] + split;
        let diff = self.differential * (self.v[0] - self.v[K]);
        self.v[0] = self.v[0] - diff;
        self.v[K] = self.v[K] + diff;
        let slip = self.exchange * (self.v[1] - self.v[K + 1]);
        self.v[1] = self.v[1] - slip;
        self.v[K + 1] = self.v[K + 1] + slip;
        let loss = self.speed_loss + self.loss * self.envelope;
        let pad = self.dt * loss * self.pad[0];
        let mut advance = |i: usize| {
            let a = self.contact[i] * xb - self.spring[i] * self.x[i];
            let drag = self.drag[i] + loss * self.pad[i];
            self.v[i] = self.v[i] + (a - drag * (self.v[i] + q(0.5) * a));
            self.x[i] = self.x[i] + self.v[i];
        };
        // Fixed-size rows. Keep addresses constant so the Wasm compiler
        // can interleave independent oscillators across the four lanes.
        const {
            assert!(N == 16);
        }
        for i in [0, 4, 8, 12] {
            advance(i);
            advance(i + 1);
            advance(i + 2);
            advance(i + 3);
        }
        for i in 0..4 {
            let a = self.load[i] * xb - self.sg[i] * self.sx[i];
            let drag = self.sl[i] + if i < 2 { pad } else { q(0.) };
            self.sv[i] = self.sv[i] + (a - drag * (self.sv[i] + q(0.5) * a));
            self.sx[i] = self.sx[i] + self.sv[i];
        }
        let mut third = (self.sv[0] - base) / q(3.);
        for i in 0..4 {
            if self.ret.0[i] == 0. {
                third.0[i] = 0.;
            }
        }
        direct = direct
            + self.radiation * (third + q(0.28) * self.sv[1] + q(0.32) * (self.sv[2] + self.sv[3]));
        let edge = direct - self.last;
        self.last = direct;
        let input = [
            edge * self.envelope * q(0.04),
            q(0.1) * edge,
            q(0.),
            q(0.035) * direct,
        ];
        let mut ring = q(0.);
        for i in 0..4 {
            let a = self.gain[i] * input[i] - self.cg[i] * self.cx[i];
            let drag = self.cd[i] + if i == 2 { pad } else { q(0.) };
            self.cv[i] = self.cv[i] + (a - drag * (self.cv[i] + q(0.5) * a));
            self.cx[i] = self.cx[i] + self.cv[i];
            ring = ring + self.cv[i];
        }
        self.envelope = self.envelope * self.decay;
        direct = direct + ring;
        if bloom {
            self.level = self.level + (self.rest + self.a + self.b - self.level) * self.smooth;
            self.a = self.a * self.fast;
            self.b = self.b * self.slow;
            direct = direct * self.level;
        }
        let left = direct * (q(1.) - self.pan);
        let right = direct * self.pan;
        // Group starts are 21+4n. Both projection boundaries (49,77)
        // fall exactly between groups. Keep each scalar sum in key order.
        let d = &mut drive[if key < 49 {
            0
        } else if key < 77 {
            1
        } else {
            2
        }];
        let z = &mut zones[usize::from(key >= 49)];
        for i in 0..4 {
            *d += direct.0[i];
            *z += bridge.0[i];
            y[0] += left.0[i];
            y[1] += right.0[i];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::{Live, horizon};
    fn player(rate: u32, profile: u32) -> Live {
        let mut p = Live::new(rate, 2., 1.).unwrap();
        assert!(p.registers(7) && p.study(511) && p.horizon(horizon::ALL, 36, true));
        assert!(p.resonance(1048575) && p.treble(15) && p.grand(1048575) && p.concert(2097151));
        assert!(p.radiation(255) && p.action(0., 0.15, 0.25) && p.voicing(profile));
        p
    }

    fn eligible(p: &mut Live, n: usize) -> bool {
        pack(&mut p.flight, &p.banks, &p.piano, n, p.dt as f32, false)
    }
    fn compare(p: &mut Live, r: &mut Live, n: usize) {
        let mut a = vec![[0.; 3]; n];
        let mut b = a.clone();
        p.process(&mut a);
        // Blocks shorter than 32 use the ordinary, per-key equations.
        for chunk in b.chunks_mut(23) {
            r.process(chunk);
        }
        for (i, (x, y)) in a.iter().flatten().zip(b.iter().flatten()).enumerate() {
            assert!(x.is_finite());
            assert_eq!(
                x.to_bits(),
                y.to_bits(),
                "sample {}, channel {}",
                i / 3,
                i % 3
            );
        }
    }
    #[test]
    fn reuse_across_blocks_and_invalidate_on_changes() {
        let (mut a, mut b) = (player(48000, 63), player(48000, 63));
        for p in [&mut a, &mut b] {
            assert!(p.prepare_profile(1000));
            p.control(64, 127);
            for k in 21..=108 {
                assert!(p.note_on(k, 120));
            }
        }
        compare(&mut a, &mut b, 2400);
        for n in [128, 32, 97, 128, 256] {
            compare(&mut a, &mut b, n);
            assert!(a.packed);
        }
        for p in [&mut a, &mut b] {
            assert!(p.action(0., 0.5, 0.25));
        }
        assert!(!a.packed);
        compare(&mut a, &mut b, 128);
        assert!(a.packed);
        for p in [&mut a, &mut b] {
            p.set_environment(23., 65., 4., 442).unwrap();
        }
        assert!(!a.packed);
        compare(&mut a, &mut b, 128);
        compare(&mut a, &mut b, 23);
        assert!(!a.packed);
        compare(&mut a, &mut b, 128);
        for p in [&mut a, &mut b] {
            p.release(91, 64);
            assert!(p.note_on(91, 38));
        }
        assert!(!a.packed);
        compare(&mut a, &mut b, 2400);
        for p in [&mut a, &mut b] {
            p.control(120, 0);
        }
        compare(&mut a, &mut b, 128);
    }
    #[test]
    fn grouped_motion_matches_contact_release_and_restrike() {
        for (rate, mask) in [(44100, 0), (48000, 63), (96000, 63)] {
            let (mut a, mut b) = (player(rate, mask), player(rate, mask));
            assert!(!a.voicing(64));
            for p in [&mut a, &mut b] {
                p.control(64, 127);
                p.control(67, 61);
                for k in 21..=108 {
                    assert!(p.note_on(k, 42 + k % 76));
                }
            }
            assert!(!eligible(&mut a, 128));
            compare(&mut a, &mut b, rate as usize / 23);
            for n in [32, 97, 128, 136, 256] {
                assert!(eligible(&mut a, n));
                compare(&mut a, &mut b, n);
            }
            for p in [&mut a, &mut b] {
                p.release(67, 88);
                p.note_on(67, 106);
                p.control(64, 24);
                p.release(44, 52);
            }
            assert!(!eligible(&mut a, 128));
            compare(&mut a, &mut b, rate as usize / 32);
            for p in [&mut a, &mut b] {
                p.control(120, 0);
            }
            assert!(!eligible(&mut a, 128));
            compare(&mut a, &mut b, 256);
        }
    }

    #[test]
    fn each_readout_is_audible_and_reversible() {
        for (mask, key) in [(1, 28), (2, 60), (4, 94), (8, 55), (16, 95), (32, 100)] {
            let render = |p: &mut Live| {
                p.note_on(key, 115);
                let mut y = vec![[0.; 3]; 4800];
                p.process(&mut y);
                assert!(y.iter().flatten().all(|x| x.is_finite()));
                y
            };
            let mut a = player(48000, mask);
            let mut control = player(48000, 0);
            assert_ne!(render(&mut a), render(&mut control));
            a.reset();
            control.reset();
            assert!(a.voicing(0));
            assert_eq!(render(&mut a), render(&mut control));
        }
    }
}
