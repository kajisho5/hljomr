//! 13 本の弦を張った箏。弾いた弦が胴を揺らし、胴がほかの弦と、柱の左側を揺らす。
//! 弦の振動が胴に逃げる分は、弦の減り方に入れてある。胴から弦へは一方向に伝える
use crate::body::{Body, Shape};
use crate::press::{STRETCH, TENSION, WHOLE, length};
use crate::string::{LANES, Line, Span};
use grand_engine::conv::Conv;
use grand_engine::design::room;
use grand_engine::keys::chance;

pub const KEYS: (u8, u8) = (43, 93);
/// 平調子。一を D にとる
pub const STRINGS: [u8; 13] = [50, 55, 57, 58, 62, 63, 67, 69, 70, 74, 75, 79, 81];
const POINT: f64 = 0.028; // m。竜角から爪まで
const HEIGHT: f64 = 0.05; // m。竜角・雲角より柱が高い分
const SLIDE: f64 = 0.6; // 速い張力の変化が、柱を越えて左側に伝わる割合。設計値
const STIFF: f64 = 4.0e-5; // 七の糸の硬さ B。より糸なので、中まで詰まった棒の 1/4 とした
const DIRECT: f32 = 5.0; // 柱のすぐ下の板から、まっすぐ出る音の強さ。設計値
const KNOCK: f32 = 3.0; // 爪が次の弦に当たって止まる音の強さ。設計値
const CHECK: usize = 512;
const BEND: (f32, f32) = (-2.0, 4.0); // 押し手と引き色で動かせる範囲。半音

/// 爪。押して弦をずらし、離す
#[derive(Clone, Copy, Default)]
struct Nail {
    at: f32,
    rise: f32, // 押し込む長さ（サンプル）
    slip: f32, // 離れる長さ
    force: f32,
    on: bool,
    rest: f32, // 次の弦に当たって止まるときの力
    last: f32,
}
impl Nail {
    fn next(&mut self) -> f32 {
        if !self.on {
            return 0.0;
        }
        self.at += 1.0;
        if self.at < self.rise {
            let u = self.at / self.rise;
            self.force * u * u * (3.0 - 2.0 * u)
        } else {
            let u = (self.at - self.rise) / self.slip;
            if u >= 1.0 {
                self.on = false;
                self.rest = self.force;
                return 0.0;
            }
            self.force * (0.5 + 0.5 * (std::f32::consts::PI * u).cos())
        }
    }
}
struct Voice {
    up: Line,   // 板に垂直な揺れ
    side: Line, // 板に平行な揺れ
    left: Line, // 柱の左側
    weights: Vec<[f32; LANES]>,
    nail: Nail,
    hold: f64,    // 1 mm ずらすのに要る力 N
    lean: f32,    // 張力の変化が柱を押し下げる割合
    pull: f32,    // 傾きの 2 乗の和から、張力の変化 N
    tense: f32,   // ならした張力の変化
    moved: f32,   // 1 つ前の柱の速さ
    touch: usize, // 弾き直しで触れている残り
    press: f32,   // いまの押し手。半音
    seed: u32,
    start: u32, // 弾くたびに、ここから少しずつ進める
    on: bool,
}
impl Voice {
    fn new(key: u8, shape: &Shape, rate: f64, open: bool) -> Voice {
        let hz = 440.0 * ((f64::from(key) - 69.0) / 12.0).exp2();
        let right = length(hz);
        let left = (WHOLE - right).max(0.12);
        let stiff = STIFF * (0.472 / right).powi(2);
        let drain = |hz: f64| shape.drain(right, hz);
        // 横の揺れは、柱の 2 本の脚を交互に押す。低い音ほど胴を動かしにくい
        let across = |hz: f64| 0.75 * (hz / 900.0) / (1.0 + (hz / 900.0).powi(2)).sqrt();
        let span = Span {
            length: right,
            tension: TENSION,
            detune: 1.0,
            stiff,
            point: POINT,
            width: 0.0012,
            most: if open { 16 } else { 96 },
            couple: &|_| 1.0,
            drain: &drain,
        };
        let up = Line::new(&span, rate);
        let detune = 1.0 + 3.0e-4 * (0.5 + chance(300 + u64::from(key)));
        let side = Line::new(
            &Span {
                detune,
                couple: &across,
                ..span
            },
            rate,
        );
        let left_line = Line::new(
            &Span {
                length: left,
                stiff: STIFF * (0.472 / left).powi(2),
                detune: 1.0,
                most: if open { 8 } else { 24 },
                couple: &|_| 1.0,
                ..span
            },
            rate,
        );
        let start = u32::from(key) * 7919 + 1;
        Voice {
            up,
            side,
            left: left_line,
            weights: shape.weights(right, f64::MAX),
            nail: Nail::default(),
            hold: TENSION * 1.0e-3 * right / (POINT * (right - POINT)),
            lean: (HEIGHT / right + HEIGHT / left) as f32,
            pull: (STRETCH * right / 4.0 / (right + SLIDE * left)) as f32,
            tense: 0.0,
            moved: 0.0,
            touch: 0,
            press: 0.0,
            seed: start,
            start,
            on: false,
        }
    }
    fn hit(&mut self, force: f32, rate: f32) {
        let v = force.clamp(0.02, 1.0);
        // 強く弾くほど大きくずらし、短い時間で離す
        let far = 0.25 + 3.2 * v.powf(1.5);
        self.nail = Nail {
            at: 0.0,
            rise: (0.011 - 0.006 * v) * rate,
            slip: (1.3e-4 - 0.9e-4 * v.sqrt()) * rate,
            force: self.hold as f32 * far,
            on: true,
            rest: 0.0,
            last: 0.0,
        };
        self.start = self.start.wrapping_mul(69_069).wrapping_add(1);
        self.seed = self.start;
        self.touch = if self.on { (0.004 * rate) as usize } else { 0 };
        self.on = true;
        for line in [&mut self.up, &mut self.side, &mut self.left] {
            line.wake();
        }
    }
    fn stop(&mut self) {
        for line in [&mut self.up, &mut self.side, &mut self.left] {
            line.stop();
        }
        (self.nail.on, self.on) = (false, false);
        (self.tense, self.moved, self.touch) = (0.0, 0.0, 0);
    }
    fn noise(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        self.seed as i32 as f32 / 2_147_483_648.0
    }
}

/// 弾いていない弦。胴の揺れにつられて鳴る
struct Open {
    key: u8,
    right: Line,
    left: Line,
    weights: Vec<[f32; LANES]>,
    moved: f32,
    fade: usize, // 弾かれて、つられた音が消えるまでの残り
}

pub struct Koto {
    rate: f32,
    voices: Vec<Voice>,
    open: Vec<Open>,
    end: Vec<[f32; LANES]>, // 竜角と胴のつながり
    near: Option<Body>,     // 弾いた弦が揺らす胴
    after: Option<Body>,    // つられた弦が揺らす胴
    hall: Option<Conv>,
    slow: f32, // 柱の速さの、ゆっくりした成分
    count: usize,
    awake: usize, // 最後に弦が鳴ってから、つられた音を計算する残りサンプル
    last: usize,  // 最後に弾いた弦
    /// 最後に弾いた弦の高さを動かす。半音。−2〜4 に収める
    pub bend: f32,
    pub room: f32,
    pub gain: f32,
}
impl Default for Koto {
    fn default() -> Koto {
        Koto {
            rate: 48_000.0,
            voices: Vec::new(),
            open: Vec::new(),
            end: Vec::new(),
            near: None,
            after: None,
            hall: None,
            slow: 0.0,
            count: 0,
            awake: 0,
            last: 0,
            bend: 0.0,
            room: 0.6,
            gain: 1.0,
        }
    }
}
impl Koto {
    pub fn prepare(&mut self, rate: f64) {
        let shape = Shape::new(rate);
        self.voices = (KEYS.0..=KEYS.1)
            .map(|key| Voice::new(key, &shape, rate, false))
            .collect();
        self.open = STRINGS
            .iter()
            .map(|&key| {
                let v = Voice::new(key, &shape, rate, true);
                let (mut right, mut left) = (v.up, v.left);
                right.wake();
                left.wake();
                Open {
                    key,
                    right,
                    left,
                    weights: shape.weights(
                        length(440.0 * ((f64::from(key) - 69.0) / 12.0).exp2()),
                        5000.0,
                    ),
                    moved: 0.0,
                    fade: 0,
                }
            })
            .collect();
        self.end = shape.end();
        self.near = Some(Body::new(&shape, rate));
        self.after = Some(Body::new(&shape, rate));
        self.hall = Some(Conv::new(&room(rate)));
        self.rate = rate as f32;
    }
    pub fn on(&mut self, key: u8, force: f32) {
        let Some(i) = key.checked_sub(KEYS.0).map(usize::from) else {
            return;
        };
        if let Some(v) = self.voices.get_mut(i) {
            if !v.on {
                v.press = self.bend.clamp(BEND.0, BEND.1); // 押してから弾く
            }
            v.hit(force, self.rate);
            self.last = i;
        }
    }
    /// 32 サンプルまで
    pub fn next(&mut self, n: usize, out: &mut [[f32; 32]; 2]) {
        let (Some(near), Some(after), Some(hall)) =
            (&mut self.near, &mut self.after, &mut self.hall)
        else {
            return;
        };
        let part = 1.0 - (-std::f32::consts::TAU * 1300.0 / self.rate).exp();
        let calm = (-1.0 / (0.008 * self.rate)).exp();
        let soft = 1.0 - (-std::f32::consts::TAU * 9000.0 / self.rate).exp();
        let glide = 1.0 - (-1.0 / (0.004 * self.rate)).exp();
        let slow = 1.0 - (-1.0 / (0.006 * self.rate)).exp();
        let hush = (-55.0 / self.rate).exp(); // 指で押さえた左側が止まる速さ
        let land = (-520.0 / self.rate).exp(); // 弾き直しで爪が触れる
        let bend = self.bend.clamp(BEND.0, BEND.1);
        let fade = (0.016 * self.rate) as usize;
        let mut dry = [[0.0f32; 32]; 2];
        for t in 0..n {
            if self.voices.iter().any(|v| v.on) {
                self.awake = (12.0 * self.rate) as usize;
            } else if self.awake == 0 {
                continue;
            } else {
                self.awake -= 1;
            }
            let (mut end, mut under) = (0.0, 0.0);
            for (i, v) in self.voices.iter_mut().enumerate().filter(|(_, v)| v.on) {
                // 押し手は 1 本ずつ。次の弦を弾くと、前の弦からは手が離れる
                let want = if i == self.last { bend } else { 0.0 };
                v.press += glide * (want - v.press);
                let ratio = (v.press / 12.0).exp2();
                let quiet = if v.press.abs() > 0.02 { hush } else { 1.0 };
                let f = v.nail.next();
                // 乱数は爪が当たっている間だけ進める。弦が止まる時刻で、次の音が変わらない
                let knock = if v.nail.rest > 1.0e-4 {
                    let noise = v.noise();
                    v.nail.last += soft * (noise - v.nail.last);
                    v.nail.rest *= calm;
                    v.nail.rest * KNOCK * v.nail.last
                } else {
                    0.0
                };
                end += knock;
                let keep = if v.touch > 0 {
                    v.touch -= 1;
                    land
                } else {
                    1.0
                };
                let moved = near.moving(&v.weights);
                let shake = moved - v.moved;
                v.moved = moved;
                under += moved;
                let high = ratio * (1.0 + v.tense / (2.0 * TENSION as f32)) - 1.0;
                let (a, s1, e1) = v.up.next(f * 0.75, 0.0, high, keep);
                let (b, s2, e2) = v.side.next(f * 0.66, 0.0, high, keep);
                end += e1 + e2;
                let extra = (s1 + s2) * v.pull;
                v.tense += slow * (extra - v.tense);
                near.push(&v.weights, a + b + (extra - v.tense) * v.lean + 0.3 * knock);
                if v.left.alive {
                    let (c, ..) = v.left.next(0.0, shake, 0.0, quiet);
                    after.push(&v.weights, c);
                }
            }
            near.push(&self.end, end);
            for o in &mut self.open {
                let moved = near.moving(&o.weights);
                let shake = moved - o.moved;
                o.moved = moved;
                let own = &self.voices[usize::from(o.key - KEYS.0)];
                if own.on {
                    // 弾いている弦は、つられる側には数えない。爪が触れて、短い間に消える
                    if o.fade > 0 {
                        o.fade -= 1;
                        let (a, ..) = o.right.next(0.0, 0.0, 0.0, land);
                        let (b, ..) = o.left.next(0.0, 0.0, 0.0, land);
                        after.push(&o.weights, a + b);
                    } else if o.right.alive {
                        o.right.stop();
                        o.left.stop();
                    }
                    continue;
                }
                if !o.right.alive {
                    o.right.wake();
                    o.left.wake();
                }
                o.fade = fade;
                let (a, ..) = o.right.next(0.0, shake, 0.0, 1.0);
                let (b, ..) = o.left.next(0.0, shake, 0.0, 1.0);
                after.push(&o.weights, a + b);
            }
            let (x, y) = (near.next(), after.next());
            // 小さな面から出る音は、低いほど外に出にくい
            self.slow += part * (under - self.slow);
            let straight = DIRECT * (under - self.slow);
            (dry[0][t], dry[1][t]) = (x[0] + y[0] + straight, x[1] + y[1] + straight);
            self.count += 1;
            if self.count.is_multiple_of(CHECK) {
                for v in self.voices.iter_mut().filter(|v| v.on && !v.nail.on) {
                    v.up.check();
                    v.side.check();
                    if !v.up.alive && !v.side.alive {
                        v.stop();
                    }
                }
            }
        }
        let mut far = [[0.0f32; 32]; 2];
        hall.next(&dry, n, &mut far);
        for c in 0..2 {
            for t in 0..n {
                out[c][t] = (dry[c][t] + self.room * 0.085 * far[c][t]) * self.gain;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn play(koto: &mut Koto, seconds: f64) -> Vec<f32> {
        let mut all = Vec::new();
        for _ in 0..(seconds * 1500.0) as usize {
            let mut y = [[0.0; 32]; 2];
            koto.next(32, &mut y);
            all.extend((0..32).map(|i| (y[0][i] + y[1][i]) / 2.0));
        }
        all
    }
    fn ready() -> Koto {
        let mut koto = Koto::default();
        koto.prepare(48_000.0);
        koto.room = 0.0;
        koto
    }
    fn level(x: &[f32], hz: f64) -> f64 {
        let n = x.len() as f64;
        let (mut c, mut s) = (0.0, 0.0);
        for (i, &x) in x.iter().enumerate() {
            let t = i as f64;
            let w = 0.5 - 0.5 * (std::f64::consts::TAU * t / n).cos();
            let a = std::f64::consts::TAU * hz * t / 48_000.0;
            c += f64::from(x) * w * a.cos();
            s += f64::from(x) * w * a.sin();
        }
        20.0 * c.hypot(s).log10()
    }
    /// 220 Hz を弾いたときの倍音 1〜9 の強さを、実物の図から読んだ値（±2 dB）と比べる
    #[test]
    fn resembles_a_real_koto() {
        let real = [-9.0, 0.0, -4.0, -4.0, -7.0, -1.0, -4.0, -6.0, -7.0];
        let mut koto = ready();
        koto.on(57, 0.7);
        let x = play(&mut koto, 0.125);
        let mut gap: Vec<f64> = (0..9)
            .map(|k| level(&x, 220.0 * (k + 1) as f64) - real[k])
            .collect();
        gap.sort_by(f64::total_cmp);
        let middle = gap[4];
        let mean = gap.iter().map(|g| (g - middle).abs()).sum::<f64>() / 9.0;
        assert!(mean < 3.0, "{mean}");
    }
    /// 強く弾き続けて、いちばん深く押しても、音が大きくなり続けない
    #[test]
    fn dies_away() {
        let mut koto = ready();
        for i in 0..40 {
            koto.bend = if i % 2 == 0 { 2.0 } else { 0.0 };
            koto.on(STRINGS[i % 13], 1.0);
            assert!(play(&mut koto, 0.05).iter().all(|x| x.abs() < 1.0));
        }
        koto.bend = 0.0;
        play(&mut koto, 12.0);
        assert!(play(&mut koto, 0.1).iter().all(|x| x.abs() < 1.0e-5));
    }
    /// 大きく曲げる指示が来ても、音が大きくなり続けない
    #[test]
    fn stays_bounded_when_bent_too_far() {
        for bend in [-40.0, 14.0, 40.0] {
            let mut koto = Koto::default();
            koto.prepare(44_100.0);
            koto.bend = bend;
            koto.on(50, 0.9);
            koto.on(93, 0.9);
            assert!(play(&mut koto, 1.0).iter().all(|x| x.abs() < 1.0), "{bend}");
        }
    }
    /// 押し手で上がるのは、最後に弾いた弦だけ
    #[test]
    fn bends_only_the_last_string() {
        let ring = |bend: f32| {
            let mut koto = ready();
            koto.on(67, 0.7);
            play(&mut koto, 0.2);
            koto.on(69, 0.7);
            koto.bend = bend;
            play(&mut koto, 0.1);
            let x = play(&mut koto, 0.4);
            [level(&x, 392.0), level(&x, 440.0), level(&x, 493.88)]
        };
        let (flat, bent) = (ring(0.0), ring(2.0));
        assert!((flat[0] - bent[0]).abs() < 1.5, "{flat:?} {bent:?}");
        assert!(bent[2] > flat[2] + 20.0 && bent[1] < flat[1] - 10.0);
    }
    /// 鳴っている弦の左側も、ほかの弦に応え続ける
    #[test]
    fn keeps_listening_while_it_rings() {
        let mut koto = ready();
        koto.on(50, 1.0);
        play(&mut koto, 2.0);
        let v = &mut koto.voices[usize::from(50 - KEYS.0)];
        assert!(v.on);
        v.left.next(0.0, 1.0, 0.0, 1.0);
        assert!(v.left.next(0.0, 0.0, 0.0, 1.0).0.abs() > 1.0e-6);
    }
    /// つられて鳴っていた弦を弾いても、その音が 1 サンプルで消えない
    #[test]
    fn hands_over_a_ringing_string() {
        let mut koto = ready();
        koto.on(50, 1.0);
        play(&mut koto, 1.0);
        let slope = |koto: &mut Koto| koto.open[4].right.next(0.0, 0.0, 0.0, 1.0).1;
        let before = slope(&mut koto);
        koto.on(STRINGS[4], 0.3);
        play(&mut koto, 32.0 / 48_000.0);
        assert!(slope(&mut koto) > before * 0.05);
        play(&mut koto, 0.1);
        assert!(slope(&mut koto) < before * 1.0e-4);
    }
}
