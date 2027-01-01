//! 13 本の弦を張った箏。弾いた弦が胴を揺らし、胴がほかの弦と、柱の左側を揺らす。
//! 弦の振動が胴に逃げる分は、弦の減り方に入れてある。胴から弦へは一方向に伝える
use crate::body::{Body, Shape};
use crate::press::{Press, STRETCH, TENSION, WHOLE, length};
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
const MIDDLE: f64 = 0.55; // m。正面に来る柱。平調子の 13 本の中ほど
const SPREAD: f64 = 0.6; // 端の柱の片寄り。設計値
const PAST: usize = 1024;
const AROUND: f64 = 0.5; // 直接音に対する、離れた所から出る音の大きさ。設計値
const LONG: f64 = 0.004; // s。それが続く長さ。設計値
const PATHS: usize = 12; // 板の離れた所から遅れて出る音の数
const CHECK: usize = 512;
const DEEP: f64 = 0.08; // m。押し手の深さの表の終わり
const DEPTHS: usize = 65;
const PULL: f32 = 50.0; // 半音/m。柱のほうへ糸を引いて下げるときの割合。設計値
const BEND: (f32, f32) = (-2.0, 4.0); // 押し手と引き色で動かせる範囲。半音

/// 爪。押して弦をずらし、離す
#[derive(Clone, Copy, Default)]
struct Nail {
    at: f32,
    rise: f32, // 押し込む長さ（サンプル）
    slip: f32, // 離れる長さ
    force: f32,
    from: f32, // 弾き始めの力。弾き直しでは、前の爪の力から続ける
    now: f32,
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
        self.now = if self.at < self.rise {
            let u = self.at / self.rise;
            self.from + (self.force - self.from) * u * u * (3.0 - 2.0 * u)
        } else {
            let u = (self.at - self.rise) / self.slip;
            if u >= 1.0 {
                self.on = false;
                self.rest = self.force;
                self.now = 0.0;
                return 0.0;
            }
            self.force * (0.5 + 0.5 * (std::f32::consts::PI * u).cos())
        };
        self.now
    }
}
struct Voice {
    up: Line,   // 板に垂直な揺れ
    side: Line, // 板に平行な揺れ
    left: Line, // 柱の左側
    weights: Vec<[f32; LANES]>,
    sides: [f32; 2], // 直接音の左右の大きさ。柱の位置で決まる
    nail: Nail,
    hold: f64,            // 1 mm ずらすのに要る力 N
    lean: f32,            // 張力の変化が柱を押し下げる割合
    pull: f32,            // 傾きの 2 乗の和から、張力の変化 N
    tense: f32,           // ならした張力の変化
    moved: f32,           // 1 つ前の柱の速さ
    touch: usize,         // 弾き直しで触れている残り
    press: f32,           // いまの押し手。半音
    curve: [f32; DEPTHS], // 押した深さごとの、上がる高さ。半音
    hand: [f32; 2],       // 押した深さ m。2 段でなめらかに動かす
    open: f32,            // 直接音の開き具合。0〜1
    fresh: bool,          // 弾き始めて、まだ柱の速さを読んでいない
    leaving: bool,        // 弦が止まり、残りを消している
    cut: bool,            // 強制的に止める知らせを受けた
    seed: u32,
    start: u32, // 弾くたびに、ここから少しずつ進める
    on: bool,
}
/// 奏者の右端の竜角から x m の柱が、弾く人の正面から左右どちらにあるか。低い弦ほど左
fn sides(x: f64) -> [f32; 2] {
    let turn = SPREAD * ((x - MIDDLE) / 0.6).clamp(-1.0, 1.0);
    [1.0 + turn, 1.0 - turn].map(|p| p.sqrt() as f32)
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
        let start = seed(key);
        let curve = std::array::from_fn(|i| {
            let mut press = Press::new(right.min(WHOLE - 0.12), 0.0);
            press.to(DEEP * i as f64 / (DEPTHS - 1) as f64);
            (press.cents() / 100.0) as f32
        });
        Voice {
            up,
            side,
            left: left_line,
            weights: shape.weights(right, f64::MAX),
            sides: sides(right),
            nail: Nail::default(),
            hold: TENSION * 1.0e-3 * right / (POINT * (right - POINT)),
            lean: (HEIGHT / right + HEIGHT / left) as f32,
            pull: (STRETCH * right / 4.0 / (right + SLIDE * left)) as f32,
            tense: 0.0,
            moved: 0.0,
            touch: 0,
            press: 0.0,
            curve,
            hand: [0.0; 2],
            open: 0.0,
            fresh: false,
            leaving: false,
            cut: false,
            seed: start,
            start,
            on: false,
        }
    }
    /// 半音 want だけ動かすのに要る、手の深さ
    fn reach(&self, want: f32) -> f32 {
        if want <= 0.0 {
            return want / PULL;
        }
        let i = self
            .curve
            .partition_point(|&c| c < want)
            .clamp(1, DEPTHS - 1);
        let (a, b) = (self.curve[i - 1], self.curve[i]);
        (i as f32 - 1.0 + ((want - a) / (b - a)).min(1.0)) * DEEP as f32 / (DEPTHS - 1) as f32
    }
    /// 深さ depth で上がる高さ。半音
    fn raised(&self, depth: f32) -> f32 {
        if depth <= 0.0 {
            return depth * PULL;
        }
        let x = (depth / DEEP as f32 * (DEPTHS - 1) as f32).min(DEPTHS as f32 - 1.001);
        let i = x as usize;
        self.curve[i] + (x - i as f32) * (self.curve[i + 1] - self.curve[i])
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
            from: self.nail.now,
            now: self.nail.now,
            on: true,
            rest: self.nail.rest,
            last: self.nail.last,
        };
        self.start = self.start.wrapping_mul(69_069).wrapping_add(1);
        self.seed = self.start;
        self.touch = if self.on { (0.004 * rate) as usize } else { 0 };
        self.fresh |= !self.on;
        (self.leaving, self.cut) = (false, false);
        self.on = true;
        for line in [&mut self.up, &mut self.side, &mut self.left] {
            line.wake();
        }
    }
    fn stop(&mut self) {
        for line in [&mut self.up, &mut self.side, &mut self.left] {
            line.stop();
        }
        self.nail = Nail::default();
        (self.on, self.leaving, self.cut, self.open) = (false, false, false, 0.0);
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

/// 弦ごとの、最初の乱数の種
fn seed(key: u8) -> u32 {
    u32::from(key) * 7919 + 1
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
    slow: [f32; 2],    // 柱の速さの、ゆっくりした成分
    past: [f32; PAST], // 直接音の、少し前の値
    paths: [(usize, f32); PATHS],
    count: usize,
    awake: usize, // 最後に弦が鳴ってから、つられた音を計算する残りサンプル
    last: usize,  // 最後に弾いた弦
    quiet: usize, // 全部を止める途中の残りサンプル。次の音を弾くと、途中でやめる
    damp: usize,  // つられた弦を手で押さえている残りサンプル。次の音を弾いても続ける
    more: f32,    // いまの余韻の量で、減り方を標準から増やす割合
    /// 最後に弾いた弦の高さを動かす。半音。−2〜4 に収める
    pub bend: f32,
    pub room: f32,
    pub gain: f32,
    /// 余韻の長さ。1 が標準。0.05〜2 に収める
    pub extra: f32,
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
            slow: [0.0; 2],
            past: [0.0; PAST],
            paths: [(1, 0.0); PATHS],
            count: 0,
            awake: 0,
            last: 0,
            quiet: 0,
            damp: 0,
            more: 0.0,
            bend: 0.0,
            room: 0.6,
            gain: 1.0,
            extra: 1.0,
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
        let r = |k: usize, j: u64| chance(9000 + k as u64 * 2 + j);
        let raw: [(f64, f64); PATHS] = std::array::from_fn(|k| {
            let late = LONG * (k as f64 + 0.2 + 0.8 * r(k, 0)) / PATHS as f64;
            let sign = if r(k, 1) < 0.5 { -1.0 } else { 1.0 };
            (late, sign * (-2.0 * late / LONG).exp())
        });
        let all: f64 = raw.iter().map(|p| p.1 * p.1).sum();
        self.paths = raw.map(|(late, size)| {
            let late = ((late * rate) as usize).clamp(1, PAST - 1);
            (late, (size * AROUND / all.sqrt()) as f32)
        });
        self.end = shape.end();
        self.near = Some(Body::new(&shape, rate));
        self.after = Some(Body::new(&shape, rate));
        self.hall = Some(Conv::new(&room(rate)));
        self.rate = rate as f32;
        self.more = 0.0;
        self.reset();
    }
    /// 準備した直後の状態に戻す
    pub fn reset(&mut self) {
        self.still();
        for (key, v) in (KEYS.0..).zip(&mut self.voices) {
            v.start = seed(key);
        }
        self.hall.iter_mut().for_each(Conv::reset);
        (self.count, self.last, self.bend) = (0, 0, 0.0);
    }
    /// 部屋の響きのほかを、すべて止める
    fn still(&mut self) {
        self.voices.iter_mut().for_each(Voice::stop);
        for o in &mut self.open {
            o.right.stop();
            o.left.stop();
            (o.moved, o.fade) = (0.0, 0);
        }
        self.near
            .iter_mut()
            .chain(&mut self.after)
            .for_each(Body::reset);
        self.past.fill(0.0);
        self.slow = [0.0; 2];
        (self.awake, self.quiet, self.damp) = (0, 0, 0);
    }
    /// 止める知らせを受けていない弦が、まだ鳴っているか
    pub fn busy(&self) -> bool {
        self.voices.iter().any(|v| v.on && !v.cut)
    }
    /// 弾いた弦を 1 本、手で押さえるように短い間に止める
    pub fn cut(&mut self, key: u8) {
        let at = key.checked_sub(KEYS.0).map(usize::from);
        if let Some(v) = at.and_then(|i| self.voices.get_mut(i)).filter(|v| v.on) {
            (v.cut, v.leaving) = (true, true);
        }
    }
    /// 全部の弦と胴を、短い間に止める
    pub fn hush(&mut self) {
        (KEYS.0..=KEYS.1).for_each(|key| self.cut(key));
        self.quiet = (0.3 * self.rate) as usize;
        self.damp = (0.1 * self.rate) as usize;
    }
    /// いちばん長く残る揺れの減り方 1/s
    pub fn slowest(&self) -> f64 {
        self.voices
            .iter()
            .flat_map(|v| [&v.up, &v.side, &v.left])
            .map(|line| line.slowest)
            .fold(f64::MAX, f64::min)
    }
    pub fn on(&mut self, key: u8, force: f32) {
        let Some(i) = key.checked_sub(KEYS.0).map(usize::from) else {
            return;
        };
        if let Some(v) = self.voices.get_mut(i) {
            if !v.on {
                v.press = self.bend.clamp(BEND.0, BEND.1); // 押してから弾く
                v.hand = [v.reach(v.press); 2];
            }
            v.hit(force, self.rate);
            (self.last, self.quiet) = (i, 0);
        }
    }
    /// 32 サンプルまで
    pub fn next(&mut self, n: usize, out: &mut [[f32; 32]; 2]) {
        let more = 1.0 / self.extra.clamp(0.05, 2.0) - 1.0;
        if more != self.more {
            self.more = more;
            let voices = self.voices.iter_mut();
            let open = self.open.iter_mut();
            voices
                .flat_map(|v| [&mut v.up, &mut v.side, &mut v.left])
                .chain(open.flat_map(|o| [&mut o.right, &mut o.left]))
                .for_each(|line| line.ring(more));
        }
        let (Some(near), Some(after), Some(hall)) =
            (&mut self.near, &mut self.after, &mut self.hall)
        else {
            return;
        };
        let part = 1.0 - (-std::f32::consts::TAU * 1300.0 / self.rate).exp();
        let calm = (-1.0 / (0.008 * self.rate)).exp();
        let soft = 1.0 - (-std::f32::consts::TAU * 9000.0 / self.rate).exp();
        let glide = 1.0 - (-1.0 / (0.006 * self.rate)).exp(); // 押す手の動き
        let slow = 1.0 - (-1.0 / (0.006 * self.rate)).exp();
        let hush = (-55.0 / self.rate).exp(); // 指で押さえた左側が止まる速さ
        let land = (-520.0 / self.rate).exp(); // 弾き直しで爪が触れる
        let bend = self.bend.clamp(BEND.0, BEND.1);
        let reach = self.voices.get(self.last).map_or(0.0, |v| v.reach(bend));
        let fade = (0.016 * self.rate) as usize;
        let calmer = (-35.0 / self.rate).exp(); // 全部を止めるときの、胴の減り方
        let (ajar, shut) = (1.0 / (0.004 * self.rate), 1.0 / (0.02 * self.rate));
        let mut dry = [[0.0f32; 32]; 2];
        let mut done = false;
        for t in 0..n {
            if self.voices.iter().any(|v| v.on) {
                self.awake = (12.0 * self.rate) as usize;
            } else if self.awake == 0 {
                continue;
            } else {
                self.awake -= 1;
            }
            if self.quiet > 0 {
                near.fade(calmer);
                after.fade(calmer);
            }
            let rest = if self.quiet > 0 || self.damp > 0 {
                self.damp = self.damp.saturating_sub(1);
                land
            } else {
                1.0
            };
            let (mut end, mut under) = (0.0, [0.0f32; 2]);
            for (i, v) in self.voices.iter_mut().enumerate().filter(|(_, v)| v.on) {
                // 押し手は 1 本ずつ。次の弦を弾くと、前の弦からは手が離れる
                let want = if i == self.last { reach } else { 0.0 };
                if v.hand != [want; 2] {
                    v.hand[0] += glide * (want - v.hand[0]);
                    v.hand[1] += glide * (v.hand[0] - v.hand[1]);
                    if (v.hand[1] - want).abs() + (v.hand[0] - want).abs() < 1.0e-7 {
                        v.hand = [want; 2];
                    }
                    v.press = v.raised(v.hand[1]);
                }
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
                } else if v.cut {
                    land
                } else {
                    1.0
                };
                let moved = near.moving(&v.weights);
                if v.fresh {
                    (v.moved, v.fresh) = (moved, false);
                }
                let shake = moved - v.moved;
                v.moved = moved;
                // ほかの弦で揺れている板の音が、急に出入りしないように開け閉めする
                v.open = if v.leaving {
                    v.open - shut
                } else {
                    (v.open + ajar).min(1.0)
                };
                if v.open <= 0.0 {
                    v.stop();
                    continue;
                }
                let heard = moved * v.open * v.open * (3.0 - 2.0 * v.open);
                under[0] += heard * v.sides[0];
                under[1] += heard * v.sides[1];
                let high = ratio * (1.0 + v.tense / (2.0 * TENSION as f32)) - 1.0;
                let (a, s1, e1) = v.up.next(f * 0.75, 0.0, high, keep);
                let (b, s2, e2) = v.side.next(f * 0.66, 0.0, high, keep);
                end += e1 + e2;
                let extra = (s1 + s2) * v.pull;
                v.tense += slow * (extra - v.tense);
                near.push(&v.weights, a + b + (extra - v.tense) * v.lean + 0.3 * knock);
                if v.left.alive {
                    let quiet = if v.leaving { quiet.min(land) } else { quiet };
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
                let (a, ..) = o.right.next(0.0, shake, 0.0, rest);
                let (b, ..) = o.left.next(0.0, shake, 0.0, rest);
                after.push(&o.weights, a + b);
            }
            let (x, y) = (near.next(), after.next());
            // 小さな面から出る音は、低いほど外に出にくい
            let mut straight = [0.0; 2];
            for c in 0..2 {
                self.slow[c] += part * (under[c] - self.slow[c]);
                straight[c] = DIRECT * (under[c] - self.slow[c]);
            }
            // 板を伝わり、離れた所から遅れて出る音。左右に逆向きで足すので、中央の音は変わらない
            self.past[self.count % PAST] = (straight[0] + straight[1]) / 2.0;
            let around: f32 = self
                .paths
                .iter()
                .map(|&(late, size)| size * self.past[(self.count + PAST - late) % PAST])
                .sum();
            dry[0][t] = x[0] + y[0] + straight[0] + around;
            dry[1][t] = x[1] + y[1] + straight[1] - around;
            self.count += 1;
            if self.quiet > 0 {
                self.quiet -= 1;
                if self.quiet == 0 {
                    (self.awake, done) = (0, true);
                }
            }
            if self.count.is_multiple_of(CHECK) {
                for v in self.voices.iter_mut().filter(|v| v.on && !v.nail.on) {
                    v.up.check();
                    v.side.check();
                    v.leaving = v.cut || (!v.up.alive && !v.side.alive);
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
        if done {
            self.still();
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
    /// 鳴っている間に次の弦を弾いても、弦が動く前に音が跳ばない
    #[test]
    fn starts_without_a_step() {
        let ring = |second: bool| {
            let mut koto = ready();
            koto.on(50, 0.9);
            play(&mut koto, 0.2);
            if second {
                koto.on(74, 0.02);
            }
            play(&mut koto, 8.0 * 32.0 / 48_000.0)
        };
        let (one, two) = (ring(false), ring(true));
        let step = (0..16).map(|i| (one[i] - two[i]).abs()).fold(0.0, f32::max);
        assert!(step < 1.0e-3, "{step}");
    }
    /// 弦が止まるときに、音が跳ばない
    #[test]
    fn stops_without_a_step() {
        let mut koto = ready();
        koto.on(93, 0.05);
        for _ in 0..5 {
            koto.on(50, 0.9);
            let x = play(&mut koto, 1.0);
            let jump = x[9_600..]
                .windows(3)
                .map(|w| (w[2] - 2.0 * w[1] + w[0]).abs())
                .fold(0.0, f32::max);
            assert!(jump < 1.5e-3, "{jump}");
        }
        assert!(!koto.voices[usize::from(93 - KEYS.0)].on);
    }
    /// 鳴り始めた弦の左側が、胴の動きを急な衝撃として受けない
    #[test]
    fn starts_the_left_side_at_rest() {
        let mut koto = ready();
        koto.on(50, 1.0);
        play(&mut koto, 0.2);
        koto.on(74, 0.02);
        koto.next(1, &mut [[0.0; 32]; 2]);
        // 柱は、つられる側の左の弦も同じように揺らす。急な衝撃がなければ、それより強くはならない
        let i = usize::from(74 - KEYS.0);
        let most = |line: &mut Line| {
            (0..200)
                .map(|_| line.next(0.0, 0.0, 0.0, 1.0).1)
                .fold(0.0, f32::max)
        };
        let new = most(&mut koto.voices[i].left);
        let old = most(&mut koto.open[9].left);
        assert!(new < old * 1.0e-6, "{new} {old}");
    }
    /// 弾いた音が消えても、つられて揺れている左側を急に止めない
    #[test]
    fn lets_the_left_side_fade() {
        let mut koto = ready();
        koto.on(81, 0.05);
        let i = usize::from(81 - KEYS.0);
        let (mut most, mut last) = (0.0f32, 0.0);
        for t in 0..12_000 {
            if t % 750 == 0 {
                koto.on(50, 1.0);
            }
            play(&mut koto, 32.0 / 48_000.0);
            if !koto.voices[i].on {
                assert!(last < most * 1.0e-3, "{last} {most}");
                return;
            }
            last = koto.voices[i].left.next(0.0, 0.0, 0.0, 1.0).1;
            most = most.max(last);
        }
        panic!("止まらない");
    }
    /// 爪が押している途中で弾き直しても、力が 0 に戻らない
    #[test]
    fn plucks_again_from_the_same_force() {
        let mut koto = ready();
        koto.on(62, 0.3);
        let v = &mut koto.voices[usize::from(62 - KEYS.0)];
        let mut before = 0.0;
        for _ in 0..240 {
            before = v.nail.next();
        }
        v.hit(0.3, 48_000.0);
        let after = v.nail.next();
        assert!((after - before).abs() < before * 0.05, "{before} {after}");
    }
    /// 押し手は、計算した深さまで手を動かして、求めた高さになる。深さが半分では、高さは半分に届かない
    #[test]
    fn presses_to_the_calculated_depth() {
        for key in [50, 67, 81] {
            let mut koto = ready();
            koto.on(key, 0.7);
            play(&mut koto, 0.1);
            koto.bend = 2.0;
            play(&mut koto, 0.2);
            let v = &koto.voices[usize::from(key - KEYS.0)];
            let right = length(440.0 * ((f64::from(key) - 69.0) / 12.0).exp2());
            let (deep, _) = crate::press::depth(Press::new(right, 0.0), 200.0);
            assert!((v.press - 2.0).abs() < 0.01, "{key} {}", v.press);
            assert!((f64::from(v.hand[1]) / deep - 1.0).abs() < 0.01);
            assert!(v.raised(v.hand[1] / 2.0) < 0.7);
            koto.bend = -1.0;
            play(&mut koto, 0.2);
            assert!((koto.voices[usize::from(key - KEYS.0)].press + 1.0).abs() < 0.01);
        }
    }
    /// 余韻の量を変えると、減る速さが変わる。標準に戻すと、元の音になる
    #[test]
    fn rings_longer_or_shorter() {
        let left = |extra: f32| {
            let mut koto = ready();
            koto.extra = 0.3;
            koto.next(32, &mut [[0.0; 32]; 2]);
            koto.extra = extra;
            koto.on(62, 0.7);
            play(&mut koto, 1.0);
            level(&play(&mut koto, 0.4), 293.66)
        };
        let (short, usual, long) = (left(0.3), left(1.0), left(2.0));
        assert!(
            short < usual - 6.0 && long > usual + 1.0,
            "{short} {usual} {long}"
        );
        let mut koto = ready();
        koto.on(62, 0.7);
        play(&mut koto, 1.0);
        assert_eq!(level(&play(&mut koto, 0.4), 293.66), usual);
    }
    /// 止める知らせで、音が跳ばずに短い間に消え、その間に弾いた音は鳴り続ける
    #[test]
    fn hushes_without_a_step() {
        let ring = |cut: bool| {
            let mut koto = ready();
            koto.on(62, 0.9);
            play(&mut koto, 0.2);
            if cut {
                koto.hush();
                assert!(!koto.busy());
            }
            (play(&mut koto, 32.0 / 48_000.0), koto)
        };
        let ((a, _), (b, mut koto)) = (ring(false), ring(true));
        let step = (0..4).map(|i| (a[i] - b[i]).abs()).fold(0.0, f32::max);
        assert!(step < 1.0e-3, "{step}");
        koto.on(69, 0.7);
        play(&mut koto, 0.5);
        assert!(koto.busy() && play(&mut koto, 0.1).iter().any(|x| x.abs() > 1.0e-3));
        koto.hush();
        play(&mut koto, 0.31);
        assert!(play(&mut koto, 0.1).iter().all(|x| *x == 0.0));
    }
    /// 止める知らせのすぐ後に弾いても、前の曲でつられた弦の響きは残らない
    #[test]
    fn hushes_the_open_strings_under_a_new_note() {
        // つられた弦の揺れの大きさ。before があれば、前の曲を鳴らして止めてから弾く
        let steep = |before: bool, hush: bool| {
            let mut koto = ready();
            if before {
                koto.on(50, 1.0);
                play(&mut koto, 1.0);
            }
            if hush {
                koto.hush();
            }
            koto.on(93, 0.02);
            play(&mut koto, 0.2);
            (0..48)
                .map(|_| koto.open[4].right.next(0.0, 0.0, 0.0, 1.0).1)
                .sum::<f32>()
        };
        let (fresh, kept, cut) = (steep(false, false), steep(true, false), steep(true, true));
        assert!(cut < fresh + kept * 1.0e-3, "{fresh} {kept} {cut}");
    }
}
