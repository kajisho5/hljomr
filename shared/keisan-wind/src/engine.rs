//! 管楽器 1 本。口から出る力と、管の中の空気が、互いに押し合って鳴る
use crate::bore::{self, C, Gate, Mode, Piece, RHO};
use crate::skills::learned;
use grand_engine::conv::Conv;
use grand_engine::design::room;
use std::f32::consts::TAU;
use std::f64::consts::PI;
use std::ops::Range;

pub const LANES: usize = 8;
const SEAL: f32 = 0.12; // リードが閉じぎわに少しずつ閉じる幅。すき間に対する比
/// 内側は 96 kHz に近い細かさで計算する。サンプルレートが違っても、同じ吹き方で同じように鳴る
fn over(rate: f32) -> usize {
    (96_000.0 / rate).round().max(1.0) as usize
}

/// 鳴らす所
#[derive(Clone, Copy, Debug)]
pub enum Mouth {
    /// リード：すき間の広さ（弱く、強く）、高さ Hz、鋭さ、息の強さ（弱く、強く。リードが閉じる圧力に対する比）
    Reed {
        gap: (f32, f32),
        hz: f32,
        q: f32,
        blow: (f32, f32),
    },
    /// 唇：息 Pa（弱く、強く）、開き mm、幅 mm、動きやすさ m²/kg、鋭さ
    Lip {
        blow: (f32, f32),
        open: (f32, f32),
        wide: f32,
        ease: f32,
        q: f32,
        lip: f32, // 唇だけの高さ。鳴る高さに対する比
    },
    /// 空気の流れ：歌口からふちまで mm、流れの厚さ mm、息の速さの目安、ふちのずれ
    Jet {
        far: f32,
        thick: f32,
        speed: (f32, f32),
        skew: f32,
    },
    /// 枠の中で振れる金属の舌：息 Pa（弱く、強く）、休んでいるときのすき間 mm、厚さ mm（真ん中の鍵で）、枠の深さ mm、鋭さ、手前の部屋 cm³、息の入る穴の長さ / 面積 1/m
    Tongue {
        blow: (f32, f32),
        rest: f32,
        thick: f32,
        deep: f32,
        q: f32,
        cell: f32,
        neck: f32,
    },
}
/// 管の形
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    /// 横穴のある管：入口の半径 mm、1 m で広がる半径 mm、横穴より上で音が抜ける Hz、ベルの半径 mm と長さ m
    Holes {
        wide: f64,
        open: f64,
        cut: f64,
        bell: (f64, f64),
        vent: f64, // 音域を切り替える穴の半径 mm
    },
    /// 金管：カップ（半径 mm、長さ mm）、のど（半径 mm、長さ mm）、管の半径 mm、円すいの割合と広がり、ベル（半径 mm、長さ m、開き方）
    Brass {
        cup: (f64, f64),
        throat: (f64, f64),
        wide: f64,
        cone: (f64, f64),
        bell: (f64, f64, f64),
        base: u8,
    },
    /// 1 本で 1 音の管：太さ（長さに対する比、音の低さで細くなる割合）、端が閉じているか
    Pipe { wide: (f64, f64), shut: bool },
    /// 舌の先の部屋や筒：長さ m（決まった分、1 周期の音の長さに対する分）、半径 mm
    Box { long: (f64, f64), wide: f64 },
}
/// 音の始め方。Breath は息だけで始め、Soft と Hard は舌で息をせき止めておいて放す（ドゥ、トゥ）
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Touch {
    #[default]
    Breath,
    Soft,
    Hard,
}
#[derive(Clone, Copy, Debug)]
pub struct Make {
    pub name: &'static str,
    pub keys: (u8, u8),
    pub mouth: Mouth,
    pub shape: Shape,
    /// 鍵ごとの指使い：この鍵から先は、何番目の共鳴で鳴らすか。(先頭の鍵, 番号, 管の基音からの高さ)
    /// 金管では空にし、base（ピストンを押さないときの基音の鍵）から決める
    pub parts: &'static [(u8, usize, u8)],
    pub start: (f32, f32),        // 息が届くまで ms。弱く、強く
    pub stop: f32,                // 息が止まるまで ms
    pub vibrato: (f32, f32, f32), // Hz、高さ セント、息の揺れ
    pub noise: f32,               // 息の雑音
    pub reach: f32,               // 弱い音と強い音の差に足す dB
    pub one_vent: bool,           // 入り口に近すぎる穴は開けず、先にある穴だけを使う
    pub steep: f32,               // 管の中で波が立つ長さ m
    pub edge: f32,                // ベルから出やすくなる Hz
    pub room: f32,
    pub many: bool,                       // 鍵ごとに管があり、同時に鳴らせる
    pub ranks: &'static [(i8, f32, f32)], // 1 つの鍵で鳴る列：半音、セント、強さ
}

/// 鍵 1 つの管。共鳴の数は楽器でそろえる
#[derive(Clone, Default)]
struct Tube {
    w: Vec<f32>,
    fall: Vec<f32>,
    push: Vec<f32>,
    out: [Vec<f32>; 2],
    unit: f32, // 入口の波の抵抗 Pa s/m³
    hz: f32,
    skill: Skill,
    grade: f32, // 練習の点
    size: f32,  // 1 本で 1 音の管では、歌口も管の太さに合わせて変わる。真ん中の鍵の管に対する比
    long: f32,
}

/// 共鳴の今の状態
#[derive(Clone, Default)]
struct Air {
    re: Vec<f32>,
    im: Vec<f32>,
    turn: [Vec<f32>; 2], // 1 刻みで回る量
    feed: [Vec<f32>; 2], // 流れ 1 が足す量
    push: Vec<f32>,
    out: [Vec<f32>; 2],
    now: f32, // その刻みの流れが、すぐに変える圧力
}
impl Air {
    fn new(n: usize) -> Air {
        let v = vec![0.0; n];
        Air {
            re: v.clone(),
            im: v.clone(),
            turn: [v.clone(), v.clone()],
            feed: [v.clone(), v.clone()],
            push: v.clone(),
            out: [v.clone(), v.clone()],
            now: 0.0,
        }
    }
    /// 管 t を、高さ ratio 倍で使う。mix が 1 より小さければ、少しずつ移る
    fn set(&mut self, t: &Tube, ratio: f32, dt: f32, mix: f32) {
        // mix が 1 のとき、前の値が丸め誤差としても残らない書き方にする
        let go = |from: f32, to: f32| from * (1.0 - mix) + to * mix;
        let mut now = 0.0;
        for i in 0..self.re.len() {
            let (w, fall) = (t.w[i] * ratio, t.fall[i].max(1.0));
            let size = (-fall * dt).exp();
            let (s, c) = (w * dt).sin_cos();
            let turn = [size * c, size * s];
            // (e^{sT} - 1) / s
            let d = fall * fall + w * w;
            let (x, y) = (turn[0] - 1.0, turn[1]);
            let feed = [(-fall * x + w * y) / d, (-fall * y - w * x) / d];
            for k in 0..2 {
                self.turn[k][i] = go(self.turn[k][i], turn[k]);
                self.feed[k][i] = go(self.feed[k][i], feed[k]);
                // 外に出る割合は混ぜない。高い共鳴は番号がずれることがあり、混ぜると足し合わせが壊れる
                self.out[k][i] = t.out[k][i];
            }
            self.push[i] = go(self.push[i], t.push[i]);
            now += self.push[i] * self.feed[0][i];
        }
        self.now = now;
    }
    /// 流れを入れる前に、次の刻みまで進めて、圧力を返す
    fn step(&mut self) -> f32 {
        let mut sum = [0.0f32; LANES];
        let [tc, ts] = &self.turn;
        for (((re, im), (c, s)), push) in self
            .re
            .chunks_exact_mut(LANES)
            .zip(self.im.chunks_exact_mut(LANES))
            .zip(tc.chunks_exact(LANES).zip(ts.chunks_exact(LANES)))
            .zip(self.push.chunks_exact(LANES))
        {
            for i in 0..LANES {
                let x = re[i] * c[i] - im[i] * s[i];
                im[i] = re[i] * s[i] + im[i] * c[i];
                re[i] = x;
                sum[i] += push[i] * x;
            }
        }
        sum.iter().sum()
    }
    /// 流れを入れて、外への音を返す
    fn add(&mut self, u: f32) -> f32 {
        let mut sum = [0.0f32; LANES];
        let ([fc, fs], [oc, os]) = (&self.feed, &self.out);
        for (((re, im), (c, s)), (a, b)) in self
            .re
            .chunks_exact_mut(LANES)
            .zip(self.im.chunks_exact_mut(LANES))
            .zip(fc.chunks_exact(LANES).zip(fs.chunks_exact(LANES)))
            .zip(oc.chunks_exact(LANES).zip(os.chunks_exact(LANES)))
        {
            for i in 0..LANES {
                re[i] += c[i] * u;
                im[i] += s[i] * u;
                sum[i] += a[i] * re[i] - b[i] * im[i];
            }
        }
        sum.iter().sum()
    }
    fn copy(&mut self, from: &Air) {
        self.re.copy_from_slice(&from.re);
        self.im.copy_from_slice(&from.im);
        self.push.copy_from_slice(&from.push);
        for k in 0..2 {
            self.turn[k].copy_from_slice(&from.turn[k]);
            self.feed[k].copy_from_slice(&from.feed[k]);
            self.out[k].copy_from_slice(&from.out[k]);
        }
        self.now = from.now;
    }
    /// 管 t に持ち替える。外への出方がまるで違う共鳴は、同じ番号でも別の揺れなので、引き継がない
    fn turn_to(&mut self, t: &Tube) {
        for i in 0..self.re.len() {
            let (a, b) = (self.out[0][i], self.out[1][i]);
            if (t.out[0][i] - a).hypot(t.out[1][i] - b) > a.hypot(b) {
                (self.re[i], self.im[i]) = (0.0, 0.0);
            }
        }
        for k in 0..2 {
            self.out[k].copy_from_slice(&t.out[k]);
        }
    }
    fn clear(&mut self) {
        self.re.fill(0.0);
        self.im.fill(0.0);
    }
}

#[derive(Clone, Copy, Default)]
struct Lag {
    x: [f32; 2],
}
impl Lag {
    fn low(&mut self, x: f32, a: f32) -> f32 {
        self.x[0] += a * (x - self.x[0]);
        self.x[1] += a * (self.x[0] - self.x[1]);
        self.x[1]
    }
}

/// 舌で息をせき止めるのにかかる時間 ms
const TONGUE: f32 = 5.0;
const LINE: usize = 1 << 11; // 48 kHz のときの長さ。速いサンプルレートでは長くする
struct Voice {
    air: Air,
    key: usize,
    by: u8,      // 鳴らした鍵
    rank: usize, // 何番目の列か
    off: f32,    // 列ごとの高さのずれ セント
    part: f32,   // 列の強さ
    flow: [f32; 2],
    room: f32, // 手前の部屋の圧力
    force: f32,
    breath: f32,       // 今の息
    lid: f32,          // 舌の音が出る穴の開き方。鍵を離すとふさがる
    fade: f32,         // つないだ音で、前の管と次の管を入れ替える倍率
    last: bool,        // 前の管。消えていくところ
    loud: Option<f32>, // いまの倍率
    hold: f32,         // 入れ替えを始めるまでの秒数
    up: f32,           // 息が届くまで ms
    stop: f32,         // 息が止まるまで ms
    held: bool,
    on: bool,
    age: f32,
    // リード・唇
    x: f32,
    v: f32,
    // 空気の流れ
    line: Vec<f32>, // ふちまで届く前の揺れ
    at: usize,
    was_jet: Option<f32>,
    end: f32, // 最後に出した値
    // ベルまでの波
    wave: Vec<f32>,
    bell: f32,
    swing: f32,
    shake: f32,
    drift: f32,
    hiss: Lag,
    dice: u32,
    mix: f32,
    ratio: f32,
    quiet: f32,
    // 耳
    ear: Lag,
    was: f32,
    run: f32,
    heard: f32,
    fix: f32,
    calm: f32,
}
impl Voice {
    fn new(n: usize, dice: u32, rate: f32) -> Voice {
        let long = LINE * (rate * over(rate) as f32 / 96_000.0).ceil() as usize;
        Voice {
            air: Air::new(n),
            key: 0,
            by: 0,
            rank: 0,
            off: 0.0,
            part: 1.0,
            flow: [0.0; 2],
            room: 0.0,
            force: 0.0,
            breath: 0.0,
            lid: 1.0,
            fade: 1.0,
            last: false,
            loud: None,
            hold: 0.0,
            up: 1.0,
            stop: 1.0,
            held: false,
            on: false,
            age: 0.0,
            x: 0.0,
            v: 0.0,
            line: vec![0.0; long],
            at: 0,
            was_jet: Some(0.0),
            end: 0.0,
            wave: vec![0.0; long],
            bell: 0.0,
            shake: 1.0,
            swing: 0.0,
            drift: 0.0,
            hiss: Lag::default(),
            dice,
            mix: 1.0,
            ratio: 1.0,
            quiet: 0.0,
            ear: Lag::default(),
            was: 0.0,
            run: 0.0,
            heard: 0.0,
            fix: 0.0,
            calm: 0.0,
        }
    }
    fn start(&mut self, key: usize, force: f32) {
        self.air.clear();
        self.line.fill(0.0);
        self.wave.fill(0.0);
        (self.x, self.v, self.was_jet, self.bell) = (0.0, 0.0, Some(0.0), 0.0);
        (self.breath, self.age, self.heard, self.mix) = (0.0, 0.0, 0.0, 1.0);
        (self.flow, self.room, self.lid) = ([0.0; 2], 0.0, 1.0);
        (self.key, self.force, self.held, self.on) = (key, force, true, true);
        (self.fix, self.run, self.calm, self.was, self.quiet) = (0.0, 0.0, 0.0, 0.0, 1.0);
        (self.fade, self.last, self.hold) = (1.0, false, 0.0);
        self.loud = None;
    }
    /// 息の入り方と止まり方を、舌の使い方で決める
    fn breathe(&mut self, m: &Make, t: &Tube, touch: Touch) {
        let quick = rise(m, t, self.force, touch);
        let cut = m.tongued() && touch == Touch::Hard;
        (self.up, self.stop) = (quick, if cut { TONGUE } else { m.stop });
    }
    /// from の空気と口の動きを、そのまま引き継ぐ
    fn follow(&mut self, from: &Voice) {
        let take = std::mem::take::<Vec<f32>>;
        let (mut line, mut wave) = (take(&mut self.line), take(&mut self.wave));
        let mut air = std::mem::take(&mut self.air);
        line.copy_from_slice(&from.line);
        wave.copy_from_slice(&from.wave);
        air.copy(&from.air);
        *self = Voice {
            air,
            line,
            wave,
            ..*from
        };
    }
    /// wait 刻み前の揺れ
    fn late(&self, wait: f32) -> f32 {
        let (i, f) = (wait as usize, wait.fract());
        let at = |k: usize| self.line[(self.at + 2 * self.line.len() - 1 - k) % self.line.len()];
        at(i) * (1.0 - f) + at(i + 1) * f
    }
    /// 出ていく波は、圧力の高い所ほど速く進み、前が立つ。ベルからは高い音ほど出やすい
    fn ring(&mut self, go: f32, steep: f32, edge: f32, fs: f32) -> f32 {
        let n = self.wave.len();
        let whole = 60.0 * fs / 96_000.0;
        self.wave[self.at % n] = go;
        let early = steep * 1.2 * fs / (RHO * C * C * C) as f32;
        let mut wait = whole;
        let mut see = 0.0;
        for _ in 0..4 {
            let (i, f) = (wait as usize, wait.fract());
            let at = |k: usize| self.wave[(self.at + n - k) % n];
            see = at(i) * (1.0 - f) + at(i + 1) * f;
            wait = (whole - early * see).clamp(1.0, 2.0 * whole);
        }
        self.at += 1;
        self.bell += (1.0 - (-TAU * edge / fs).exp()) * (see - self.bell);
        see - self.bell
    }
    /// 鳴っている途中で別の音に使うとき、急に切れないように引き継ぐ、最後の値
    fn last(&self) -> f32 {
        if self.on { self.end } else { 0.0 }
    }
    fn noise(&mut self) -> f32 {
        self.dice = self
            .dice
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        self.dice as i32 as f32 / 2_147_483_648.0
    }
}

pub struct Player {
    m: Make,
    low: u8, // tubes の先頭の鍵
    rate: f32,
    tubes: Vec<Tube>,
    voices: Vec<Voice>,
    tail: f32,   // 途中で止めた音の、残りの値
    lead: usize, // 1 本で 1 音の楽器で、いま吹いている声
    held: Vec<(u8, f32)>,
    hall: Conv,
    pub bend: f32,
    pub room: f32,
    pub vibrato: f32,
    count: usize,
    pub ear: bool,
    /// これから鳴らす音の始め方
    pub touch: Touch,
}
fn mix(p: (f32, f32), x: f32) -> f32 {
    p.0 + (p.1 - p.0) * x
}

/// 息が届くまでの時間 ms
fn rise(m: &Make, t: &Tube, force: f32, touch: Touch) -> f32 {
    // オルガンの風は送風機が一定に保つので、弾く強さでは変わらない
    let slow = mix(m.start, if m.machine() { 0.5 } else { force });
    // 舌を放しても、息は管の空気の 1 周期より速くは戻さない。低い音では、速すぎると別の高さに落ち着いてしまう
    let period = 1000.0 / t.hz;
    match touch {
        _ if !m.tongued() => slow,
        Touch::Breath => slow,
        Touch::Soft => period.max(8.0).min(slow),
        Touch::Hard => period.max(3.0).min(slow),
    }
}

/// 鍵 1 つの管の切れ。long は、入口から最初に開いた穴までの長さ
fn pieces(m: &Make, key: u8, long: f64) -> Vec<Piece> {
    let mm = 0.001;
    match m.shape {
        Shape::Holes {
            wide,
            open,
            cut,
            bell,
            vent,
        } => {
            let part = m.part(key);
            let down = usize::from(key - part.2 - m.keys.0); // この下に残っている半音の数
            let mut all = Vec::new();
            let at = |x: f64| (wide + open * x) * mm;
            let cone = |all: &mut Vec<Piece>, from: f64, to: f64| {
                let n = if open > 0.0 {
                    ((to - from) / 0.025).ceil().max(1.0) as usize
                } else {
                    1
                };
                let d = (to - from) / n as f64;
                (0..n).for_each(|i| {
                    all.push(Piece {
                        long: d,
                        wide: at(from + d * (i as f64 + 0.5)),
                        hole: None,
                    })
                });
            };
            let mut x = 0.0;
            if open > 0.0 {
                // 歌口の中の空気が、切り取られた円すいの先の代わりになる。そうすると倍音の並びがそろう
                let fat = 1.15;
                let tip = wide / open / 3.0 / (fat * fat);
                all.push(Piece {
                    long: tip,
                    wide: wide * fat * mm,
                    hole: None,
                });
            }
            for j in 0..down.min(9) {
                let to = long * (j as f64 / 12.0).exp2();
                let next = long * ((j + 1) as f64 / 12.0).exp2();
                cone(&mut all, x, to);
                // 穴の太さは、並んだ穴が cut より高い音を通すように決める
                let (a, gap) = (at(to), next - to);
                let mut b = 0.5 * a;
                for _ in 0..30 {
                    let deep = 0.004 + 1.4 * b;
                    b = (cut / 0.11 / C * a * (gap * deep).sqrt()).min(0.9 * a);
                }
                all.last_mut().unwrap().hole = Some((b, 0.004));
                x = to;
            }
            let end = long * (down.min(9) as f64 / 12.0).exp2();
            cone(&mut all, x, if down == 0 { end } else { end.max(x + 0.01) });
            if part.1 > 1 && vent > 0.0 {
                // 小さな穴を、鳴らす共鳴の圧力が 0 になる所に開け、低い共鳴だけを弱める
                let tip = if open > 0.0 { all[0].long } else { 0.0 };
                let apex = if open > 0.0 { wide / open } else { 0.0 }; // 切り取られた円すいの先
                let round = open > 0.0 || matches!(m.mouth, Mouth::Jet { .. });
                let (n, full) = (part.1 as f64, long + apex);
                for k in 1..part.1.min(4) {
                    let share = if round {
                        k as f64 / n
                    } else {
                        (2 * k - 1) as f64 / (2.0 * n - 1.0)
                    };
                    let mut left = share * full - apex + tip;
                    // 理想の位置が歌口の内側なら、管の始まりから 6 mm に開ける。
                    // もっと奥だと、歌口と穴の間だけで高さが決まり、管の長さが合わなくなる
                    let first = tip + 0.006;
                    if left < first {
                        let ahead = (k + 1) as f64 / n * full - apex + tip;
                        if k + 1 < part.1.min(4) && (m.one_vent || ahead < first) {
                            continue;
                        }
                        left = first;
                    }
                    if left > long + tip - 0.02 {
                        continue;
                    }
                    let i = all
                        .iter()
                        .position(|p| {
                            left -= p.long;
                            left <= 0.0
                        })
                        .unwrap();
                    let p = all[i];
                    let back = (-left).clamp(1.0e-4, p.long * 0.999);
                    all[i].long = back;
                    all.insert(
                        i,
                        Piece {
                            long: p.long - back,
                            wide: p.wide,
                            hole: Some((vent * mm, 0.006)),
                        },
                    );
                }
            }
            if bell.1 > 0.0 {
                let from = at(end);
                for i in 0..10 {
                    let t = (i as f64 + 0.5) / 10.0;
                    all.push(Piece {
                        long: bell.1 / 10.0,
                        wide: from + (bell.0 * mm - from) * t * t,
                        hole: None,
                    });
                }
            }
            all
        }
        Shape::Brass {
            cup,
            throat,
            wide,
            cone,
            bell,
            ..
        } => {
            let mut all = vec![
                Piece {
                    long: cup.1 * mm * 0.6,
                    wide: cup.0 * mm,
                    hole: None,
                },
                Piece {
                    long: cup.1 * mm * 0.4,
                    wide: cup.0 * mm * 0.6,
                    hole: None,
                },
                Piece {
                    long: throat.1 * mm * 0.3,
                    wide: throat.0 * mm,
                    hole: None,
                },
            ];
            for i in 0..6 {
                let t = (i as f64 + 0.5) / 6.0;
                all.push(Piece {
                    long: throat.1 * mm * 0.7 / 6.0,
                    wide: (throat.0 + (wide - throat.0) * t) * mm,
                    hole: None,
                });
            }
            // 高い鍵では、管全体がベルより短くなる。そのときはベルを縮める
            let bell = (bell.0, bell.1.min(long - 0.05), bell.2);
            let body = long - bell.1;
            let plain = body * (1.0 - cone.0);
            all.push(Piece {
                long: plain,
                wide: wide * mm,
                hole: None,
            });
            let n = (body * cone.0 / 0.04).ceil() as usize;
            let big = wide * cone.1;
            for i in 0..n {
                let t = (i as f64 + 0.5) / n as f64;
                all.push(Piece {
                    long: body * cone.0 / n as f64,
                    wide: (wide + (big - wide) * t) * mm,
                    hole: None,
                });
            }
            // ベル：端からの距離の -開き方 乗
            let near = bell.1 / ((bell.0 / big).powf(1.0 / bell.2) - 1.0);
            let mut x = 0.0;
            while x < bell.1 {
                let d = (0.06 * (bell.1 - x + near))
                    .clamp(0.002, 0.03)
                    .min(bell.1 - x);
                let y = bell.1 - x - 0.5 * d + near;
                all.push(Piece {
                    long: d,
                    wide: bell.0 * (near / y).powf(bell.2) * mm,
                    hole: None,
                });
                x += d.max(1.0e-4);
            }
            all
        }
        Shape::Pipe { wide, .. } => vec![Piece {
            long,
            wide: wide.0 * long.powf(wide.1),
            hole: None,
        }],
        Shape::Box { wide, .. } => vec![Piece {
            long,
            wide: wide * mm,
            hole: None,
        }],
    }
}

impl Player {
    pub fn new(m: Make, rate: f64) -> Player {
        let more = |f: fn(i8, i8) -> i8| m.ranks.iter().map(|r| r.0).fold(0, f);
        let low = m.keys.0.saturating_add_signed(more(i8::min));
        let keys: Vec<u8> = (low..=m.keys.1.saturating_add_signed(more(i8::max))).collect();
        let shut = matches!(m.shape, Shape::Pipe { shut: true, .. });
        let build = |&key: &u8| -> (Vec<Mode>, f64, f64, f64) {
            let hz = 440.0 * ((f64::from(key) - 69.0) / 12.0).exp2();
            let part = m.part(key);
            let make = |long: f64| pieces(&m, key, long);
            let mut whole = m;
            if let Shape::Holes { vent, .. } = &mut whole.shape {
                *vent = 0.0;
            }
            let plain = |long: f64| pieces(&whole, key, long);
            let guess = C / hz * part.1 as f64 * 0.5;
            let gate = |long: f64| match m.mouth {
                Mouth::Jet { far, .. } => {
                    let a = make(long)[0].wide;
                    // 歌口の空気の重さ
                    let far = match m.shape {
                        Shape::Pipe { wide, .. } => {
                            f64::from(far) * a
                                / (wide.0 * (C / m.middle() as f64 / 2.0).powf(wide.1))
                        }
                        _ => f64::from(far),
                    };
                    let hole = far * 0.001 * 1.9 * a;
                    Gate::Open {
                        mass: (0.006 + 0.85 * hole.sqrt()) / hole,
                    }
                }
                _ => Gate::Closed,
            };
            let first = gate(guess);
            // 唇は、共鳴より少し高い所で鳴る
            let long = match m.shape {
                Shape::Box { long, .. } if long.1 > 0.0 => long.0 + long.1 * C / hz,
                // 空洞の共鳴より高い音では舌が振れないので、高い鍵ほど空洞を短くする
                Shape::Box { long, .. } => long.0.min(0.2 * C / hz),
                _ => bore::fit(
                    &plain,
                    first,
                    shut,
                    hz,
                    part.1,
                    guess,
                    matches!(m.shape, Shape::Brass { .. }),
                ),
            };
            // 小さな穴を開けると高さが少し動くので、いちばん近い山を見て長さを直す
            let mut long = long;
            if let (Shape::Holes { .. } | Shape::Brass { .. }, true) = (m.shape, part.1 > 1) {
                // 入り口に近い穴があると、合うまでに回数がかかる
                for i in 0..60 {
                    let off = bore::near(&make(long), first, hz, part.1) / hz;
                    if i >= 4 && (off - 1.0).abs() < 0.005 {
                        break;
                    }
                    long *= off;
                }
            }
            let all = make(long);
            let low = if let Shape::Box { .. } = m.shape {
                C / 4.0 / long
            } else {
                hz / part.1 as f64
            };
            let count = m.count();
            let top = (low * count as f64 * 1.15).min(9_000.0).min(0.45 * rate);
            // 金管では、マウスピースを抜けた先の、いちばん長い管で見る
            let pass = matches!(m.shape, Shape::Brass { .. }).then_some(9);
            let step = (low / 24.0).clamp(1.5, 12.0);
            (
                bore::modes(&all, first, shut, step, top, count, pass),
                all[0].wide,
                hz,
                long,
            )
        };
        let mut tubes: Vec<Tube> = std::thread::scope(|s| {
            let n = keys.len().div_ceil(4);
            let (keys, build) = (&keys, &build);
            let jobs: Vec<_> = keys
                .chunks(n)
                .map(|part| s.spawn(move || part.iter().map(build).collect::<Vec<_>>()))
                .collect();
            jobs.into_iter()
                .flat_map(|j| j.join().unwrap())
                .collect::<Vec<_>>()
        })
        .into_iter()
        .map(|(modes, wide, hz, long)| {
            let n = m.count().next_multiple_of(LANES);
            let get = |f: &dyn Fn(&Mode) -> f64| {
                let mut v: Vec<f32> = modes.iter().map(|m| f(m) as f32).collect();
                v.resize(n, 0.0);
                v
            };
            Tube {
                w: get(&|m| m.w),
                fall: get(&|m| m.fall),
                push: get(&|m| 2.0 * m.push),
                out: [get(&|m| 2.0 * m.out.0), get(&|m| 2.0 * m.out.1)],
                unit: (RHO * C / (PI * wide * wide)) as f32,
                hz: hz as f32,
                skill: Skill::default(), // この下で、覚えた吹き方に替える
                grade: 0.0,
                size: 1.0,
                long: long as f32,
            }
        })
        .collect();
        for t in &mut tubes {
            t.fall
                .iter_mut()
                .filter(|x| **x == 0.0)
                .for_each(|x| *x = 1000.0);
        }
        if let Shape::Pipe { .. } = m.shape {
            let middle = tubes[usize::from((m.keys.0 + m.keys.1) / 2 - low)].unit;
            tubes
                .iter_mut()
                .for_each(|t| t.size = (middle / t.unit).sqrt());
        }
        for (i, t) in tubes.iter_mut().enumerate() {
            t.skill = learned(m.name, low + i as u8);
        }
        let n = tubes[0].w.len();
        let voices = (0..if m.many {
            10 * m.ranks.len().max(1) as u32
        } else {
            2
        })
            .map(|i| Voice::new(n, 77 + i, rate as f32))
            .collect();
        Player {
            m,
            low,
            rate: rate as f32,
            tubes,
            voices,
            tail: 0.0,
            lead: 0,
            held: Vec::with_capacity(16),
            hall: Conv::new(&room(rate)),
            bend: 0.0,
            room: 1.0,
            vibrato: 1.0,
            count: 0,
            ear: true,
            touch: Touch::Breath,
        }
    }
    pub fn keys(&self) -> Vec<u8> {
        (self.m.keys.0..=self.m.keys.1).collect()
    }
    /// 鍵ごとの大きさの倍率
    #[cfg(test)]
    pub fn rise(&self, key: u8, force: f32, touch: Touch) -> f32 {
        let t = &self.tubes[usize::from(key - self.low)];
        rise(&self.m, t, force, touch)
    }
    #[cfg(test)]
    pub fn levels(&self) -> Vec<f32> {
        self.tubes.iter().map(|t| t.skill.level).collect()
    }
    /// 共鳴の山の大きさ
    pub fn peaks(&self, key: u8) -> Vec<f32> {
        let t = &self.tubes[usize::from(key - self.low)];
        (0..t.w.len())
            .map(|i| 0.5 * t.push[i] / t.fall[i])
            .collect()
    }
    /// 共鳴の高さ。鍵の高さに対する比
    pub fn waves(&self, key: u8) -> Vec<f32> {
        let t = &self.tubes[usize::from(key - self.low)];
        t.w.iter()
            .filter(|w| **w > 0.0)
            .map(|w| w / TAU / t.hz)
            .collect()
    }
    /// 計算に使う共鳴を足した、管の入口の響きやすさ（管の太さで割った値）。5 Hz ごと
    pub fn look(&self, key: u8) -> Vec<(f32, f32)> {
        let t = &self.tubes[usize::from(key - self.low)];
        (2..800)
            .map(|i| {
                let (hz, w) = (5.0 * i as f32, TAU * 5.0 * i as f32);
                let sum =
                    (0..t.w.len())
                        .filter(|&i| t.w[i] > 0.0)
                        .fold(bore::Z::default(), |z, i| {
                            let (a, b) = (f64::from(t.fall[i]), f64::from(w - t.w[i]));
                            z + bore::Z(a, -b) * (0.5 * f64::from(t.push[i]) / (a * a + b * b))
                        });
                (hz, sum.size() as f32)
            })
            .collect()
    }
    pub fn show(&self, key: u8) -> String {
        let t = &self.tubes[usize::from(key - self.low)];
        let top: Vec<String> = (0..6.min(t.w.len()))
            .map(|i| {
                format!(
                    "{:.3}/{:.0}/{:.1}",
                    t.w[i] / TAU / t.hz,
                    0.5 * t.w[i] / t.fall[i],
                    0.5 * t.push[i] / t.fall[i]
                )
            })
            .collect();
        format!(
            "{key} {:.3} m {} 高さの比/Q/山 {top:?}",
            t.long,
            t.w.iter().filter(|w| **w > 0.0).count()
        )
    }
    /// 覚えてある吹き方を、息の雑音を noises の番号だけ、息の強さを 6% まで変えて鳴らす。鍵、正しく鳴った回数、1 音ずつの結果を返す
    pub fn hear(&self, noises: Range<u32>, keys: (u8, u8)) -> Vec<(u8, usize, Vec<Heard>)> {
        let all = self.tubes.iter().enumerate();
        let all = all.filter(|(i, _)| (keys.0..=keys.1).contains(&(self.low + *i as u8)));
        all.map(|(i, t)| {
            let each = noises.clone().flat_map(|d| FORCES.map(|f| (d, f)));
            let mut t = t.clone();
            let air = t.skill.air;
            let heard: Vec<Heard> = each
                .map(|(d, f)| {
                    t.skill.air = air * [0.94, 0.97, 1.0, 1.0, 1.03, 1.06][d as usize % 6];
                    let h = try_note(&self.m, &t, self.rate, f, 301 + 41 * d, self.touch);
                    h.near()
                })
                .collect();
            let good = heard.iter().filter(|h| h.good()).count();
            (self.low + i as u8, good, heard)
        })
        .collect()
    }
    /// 全部の鍵（または every 鍵おき）を練習し、吹き方と、強さごとの結果を返す
    /// from より低い鍵は、いまの吹き方のままにする
    pub fn practice(
        &mut self,
        every: usize,
        tries: usize,
        from: u8,
    ) -> Vec<(u8, Skill, [Heard; 4], f32)> {
        let (m, rate, low) = (&self.m, self.rate, self.low);
        // 倍の速さで計算しても同じ音で鳴るかを、いっしょに確かめる
        let mut twin = Player::new(*m, 2.0 * f64::from(rate));
        // 真ん中の鍵から、上と下へ順に覚える
        let mid = self.tubes.len() / 2 / every * every;
        let mut found = Vec::new();
        let mut one = |t: &mut Tube, i: usize, near: Option<Skill>| {
            if low + (i as u8) < from {
                let heard = FORCES.map(|f| try_note(m, t, rate, f, 5, Touch::Breath));
                found.push((low + i as u8, t.skill, heard, 1.0));
                return t.skill;
            }
            let heard = practice(m, t, &mut twin.tubes[i], rate, tries, near);
            found.push((low + i as u8, t.skill, heard, t.grade));
            // うまく鳴らない吹き方を、次の鍵の出発点にしない
            match near {
                Some(last) if heard.iter().filter(|h| h.good()).count() < 3 => last,
                _ => t.skill,
            }
        };
        let first = one(&mut self.tubes[mid], mid, None);
        let mut s = first;
        for i in (mid + every..self.tubes.len()).step_by(every) {
            s = one(&mut self.tubes[i], i, Some(s));
        }
        s = first;
        for i in (0..mid).rev().filter(|i| (mid - i) % every == 0) {
            s = one(&mut self.tubes[i], i, Some(s));
        }
        found.sort_by_key(|f| f.0);
        found
    }
    pub fn on(&mut self, key: u8, force: f32) {
        if key < self.m.keys.0 || key > self.m.keys.1 {
            return;
        }
        self.held.retain(|h| h.0 != key);
        if self.held.len() < 16 {
            self.held.push((key, force));
        }
        if !self.m.many {
            self.slur(key, force, self.touch);
            return;
        }
        for (r, rank) in self.m.ranks.iter().enumerate() {
            let i = usize::from(key.saturating_add_signed(rank.0) - self.low);
            let cost = |v: &Voice| {
                if !v.on {
                    -1.0
                } else {
                    v.breath + f32::from(u8::from(v.held))
                }
            };
            // 同じ鍵の前の音は、離したときと同じように消す
            for v in self
                .voices
                .iter_mut()
                .filter(|v| v.by == key && v.rank == r)
            {
                v.held = false;
            }
            let v = self
                .voices
                .iter_mut()
                .min_by(|a, b| cost(a).total_cmp(&cost(b)))
                .unwrap();
            self.tail += v.last();
            v.start(i, force);
            v.breathe(&self.m, &self.tubes[i], self.touch);
            (v.rank, v.by, v.off, v.part) = (r, key, rank.1, rank.2);
        }
    }
    /// 1 本で 1 音の楽器の音を、key に移す
    fn slur(&mut self, key: u8, force: f32, touch: Touch) {
        let i = usize::from(key - self.low);
        let (a, b) = self.voices.split_at_mut(1);
        let (v, next) = if self.lead == 0 {
            (&mut a[0], &mut b[0])
        } else {
            (&mut b[0], &mut a[0])
        };
        // 舌がまだ当たっていて鳴り始めていない音は、残りの時間をそのままにして、次の音に替える
        if v.on && v.age < 0.0 {
            let left = v.age;
            v.start(i, force);
            v.breathe(&self.m, &self.tubes[i], touch);
            v.age = left;
            return;
        }
        // 音域を切り替えると、前の共鳴が残って鳴り続けることがある。前の音を止めながら吹き直す。唇は、そのままで移れる
        let lips = matches!(self.m.mouth, Mouth::Lip { .. });
        let same = lips || self.m.part(v.key as u8 + self.low).1 == self.m.part(key).1;
        // 舌で切るときは、前の音を舌で止め、次の管を初めから鳴らす。管の空気の計算は足し算なので、前の響きはそのまま重ねられる
        let tongue = touch != Touch::Breath && self.m.tongued();
        if v.held && v.on && same && !tongue {
            // 次の管が、前の管の空気と口の動きを引き継ぐ。出る音は、前の管から次の管へ数ミリ秒で入れ替える
            self.tail += next.last();
            // 引き継いだ揺れが次の管になじむまで、数ミリ秒は前の管だけを聞かせる
            v.hold = 0.004;
            next.follow(v);
            (v.held, v.last) = (false, true);
            self.lead = 1 - self.lead;
            let v = next;
            (v.key, v.force, v.mix, v.fix, v.run, v.heard) = (i, force, 0.0, 0.0, 0.0, 0.0);
            v.breathe(&self.m, &self.tubes[i], touch);
            v.fade = 0.0;
            v.air.turn_to(&self.tubes[i]);
            // 歌口の寸法は鍵ごとに違う。寸法が替わった分を、流れの急な変化として数えない
            v.was_jet = None;
            return;
        }
        // 前の音が鳴っている分だけ、舌を当てておく
        let rest = if v.on && tongue { v.breath } else { 0.0 };
        if v.on {
            v.held = false;
            if tongue {
                v.stop = TONGUE;
            }
            self.lead = 1 - self.lead;
        }
        let v = &mut self.voices[self.lead];
        self.tail += v.last();
        v.start(i, force);
        v.breathe(&self.m, &self.tubes[i], touch);
        if rest > 0.0 {
            let contact = match touch {
                Touch::Hard => 0.025,
                _ => 0.012,
            };
            v.age = -rest * contact;
        }
    }
    /// 音を全部止める。同じ演奏なら、そのあとは同じ音になる
    pub fn reset(&mut self) {
        for (i, v) in self.voices.iter_mut().enumerate() {
            v.start(0, 0.0);
            (v.on, v.held, v.by, v.rank, v.off, v.part) = (false, false, 0, 0, 0.0, 1.0);
            (v.at, v.swing, v.shake, v.drift, v.ratio) = (0, 0.0, 1.0, 0.0, 1.0);
            (v.hiss, v.ear, v.dice) = (Lag::default(), Lag::default(), 77 + i as u32);
        }
        (self.lead, self.count, self.tail) = (0, 0, 0.0);
        self.held.clear();
        self.hall.reset();
    }
    /// いま聞こえている高さの、鍵の高さからのずれ（セント）。1 本で 1 音の楽器だけ
    pub fn drift(&self) -> f32 {
        let v = &self.voices[self.lead];
        if v.heard <= 0.0 {
            9999.0
        } else {
            1200.0 * (v.heard / self.tubes[v.key].hz).log2()
        }
    }
    pub fn off(&mut self, key: u8) {
        self.held.retain(|h| h.0 != key);
        if self.m.many {
            for v in self
                .voices
                .iter_mut()
                .filter(|v| v.on && v.held && v.by == key)
            {
                v.held = false;
            }
        } else if let Some(&(k, f)) = self.held.last() {
            if self.voices[self.lead].key != usize::from(k - self.low) {
                // 押したままの鍵に戻るだけなので、舌は使わない
                self.slur(k, f, Touch::Breath);
            }
        } else {
            self.voices[self.lead].held = false;
        }
    }
    pub fn next(&mut self, n: usize, out: &mut [[f32; 32]; 2]) {
        let mut dry = [0.0f32; 32];
        let mut done = 0;
        while done < n {
            // 変わるものは、32 サンプルごとに決める
            let set = Set {
                bend: self.bend,
                vibrato: self.vibrato,
                ear: self.ear,
            };
            if self.count.is_multiple_of(32) {
                for v in self.voices.iter_mut().filter(|v| v.on) {
                    plan(v, &self.m, &self.tubes[v.key], self.rate, set);
                }
            }
            let n1 = (32 - self.count % 32).min(n - done);
            for v in self.voices.iter_mut().filter(|v| v.on) {
                let t = &self.tubes[v.key];
                run(v, &self.m, t, self.rate, &mut dry[done..done + n1]);
            }
            self.count += n1;
            done += n1;
        }
        let calm = (-1.0 / (0.003 * self.rate)).exp();
        for x in &mut dry[..n] {
            *x += self.tail;
            self.tail *= calm;
        }
        if self.tail.abs() < 1.0e-9 {
            self.tail = 0.0;
        }
        let mut wet = [[0.0; 32]; 2];
        self.hall.next(&[dry; 2], n, &mut wet);
        let gain = 0.085 * self.room * self.m.room;
        for i in 0..n {
            out[0][i] = dry[i] * 0.7 + gain * wet[0][i];
            out[1][i] = dry[i] * 0.7 + gain * wet[1][i];
        }
    }
}

/// 32 サンプルごとに、揺れと高さを決める
fn plan(v: &mut Voice, m: &Make, t: &Tube, rate: f32, set: Set) {
    let dt = 1.0 / (rate * over(rate) as f32);
    let step = 32.0 / rate;
    v.swing += m.vibrato.0 * step * (1.0 + 0.08 * v.drift);
    v.swing -= v.swing.floor();
    let a = 1.0 - (-TAU * 2.5 * step).exp();
    let r = v.noise() * (1.5 / (2.5 * step)).sqrt() * 0.5;
    // 息と高さのゆらぎは人のもの。送風機の風にはない
    if !m.machine() {
        v.drift += a * (r - v.drift);
    }
    let ready = ((v.age - 0.25) / 0.4).clamp(0.0, 1.0);
    let shake = (TAU * v.swing).sin() * set.vibrato * ready;
    // 耳で聞いた高さのずれを、口の締め方でゆっくり直す
    if set.ear && v.heard > 0.0 && v.age > 0.05 {
        let off = 1200.0 * (v.heard / (t.hz * (set.bend / 12.0).exp2())).log2() - v.off;
        if off.abs() < 120.0 {
            // 高さを聞き取るのに 8 周期ほどかかるので、その 4 倍ゆっくり直す。速すぎると行き過ぎて揺れる
            let slow = (0.03 * t.hz * step).min(0.5);
            v.fix = (v.fix - slow * off.clamp(-30.0, 30.0)).clamp(-60.0, 60.0);
        }
    }
    let cents = v.off + v.fix + m.vibrato.1 * shake + 2.0 * v.drift + 100.0 * set.bend;
    v.ratio = t.skill.tune * (cents / 1200.0).exp2();
    v.mix = (v.mix + step / 0.012).min(1.0);
    v.air
        .set(t, v.ratio, dt, if v.mix >= 1.0 { 1.0 } else { 0.25 });
    v.shake = 1.0 + m.vibrato.2 * shake + 0.03 * v.drift;
    if !v.held && v.breath < 1.0e-3 && v.quiet < 1.0e-5 || v.last && v.fade < 1.0e-5 {
        v.on = false;
    }
    v.age += step;
}
/// 鍵ごとの吹き方。練習で決める
#[derive(Clone, Copy, Debug)]
pub struct Skill {
    pub grip: f32,  // 口の締め方の倍率
    pub air: f32,   // 息の倍率
    pub tune: f32,  // 管と口を合わせておく高さの比
    pub level: f32, // 大きさをそろえる倍率
}
impl Default for Skill {
    fn default() -> Skill {
        Skill {
            grip: 1.0,
            air: 1.0,
            tune: 1.0,
            level: 1.0,
        }
    }
}
/// 1 音を鳴らして聞いた結果
#[derive(Clone, Copy, Debug, Default)]
pub struct Heard {
    pub cents: f32,       // 目標の高さからのずれ
    pub sub: f32,         // 倍音の列に入らない、低い共鳴の音 dB（いちばん強い倍音に対して）
    pub first: f32,       // 基音 dB（同上）
    pub even: f32,        // 2 番目の倍音 dB（同上）
    pub wait: f32,        // 大きさが半分に届くまで ms
    pub level: f32,       // 大きさ（実効値）
    pub bright: f32,      // 倍音の重心（番号）
    pub sway: f32,        // 大きさの揺れ
    pub burst: f32,       // 出だしの、いちばん大きい所 dB（のばした所に対して）
    pub same: f32,        // 波の形がどれだけくり返すか。1 なら完全に同じ形、0 なら雑音
    pub parts: [f32; 12], // 倍音 1〜12 の大きさ dB（同上）
    pub above: [f32; 2],  // 4 kHz と 8 kHz より上の大きさ dB（全体に対して）
    pub high: f32,        // 横穴のカットオフの 2 倍より上の大きさ dB（全体に対して）
}
impl Heard {
    /// 正しい高さで、ほかの共鳴に飛ばずに鳴っているか
    pub fn good(&self) -> bool {
        self.cents.abs() < 15.0
            && self.sub < -25.0
            && self.first > -22.0
            && self.sway < 0.15
            && self.same > 0.9
            && self.burst < 10.0
    }
    /// 息の強さを変えて鳴らしたとき用。高さも少し動くので、30 セントまで許す
    fn near(self) -> Self {
        let cents = 0.5 * self.cents;
        Heard { cents, ..self }
    }
    /// 鳴り方のよさ。0〜1
    pub fn score(&self) -> f32 {
        let down = |x: f32, a: f32, b: f32| ((b - x) / (b - a)).clamp(0.0, 1.0);
        down(self.sub, -40.0, -15.0)
            * down(-self.first, 12.0, 30.0)
            * down(self.sway, 0.05, 0.3)
            * down(self.cents.abs(), 10.0, 60.0)
            * down(self.wait, 40.0, 400.0)
            * down(1.0 - self.same, 0.04, 0.3)
            * down(self.burst, 6.0, 15.0)
    }
}
/// 1 音を鳴らして聞く。揺らさず、耳で直さない
fn try_note(m: &Make, t: &Tube, rate: f32, force: f32, dice: u32, touch: Touch) -> Heard {
    let set = Set {
        bend: 0.0,
        vibrato: 0.0,
        ear: false,
    };
    let mut v = Voice::new(t.w.len(), dice, rate);
    v.start(0, force);
    v.breathe(m, t, touch);
    // 低い音ほど長く聞く。短いと、すぐ下の共鳴の音と見分けられない
    let (from, half) = (
        (rate * 0.16) as usize,
        (rate * (9.0 / t.hz).max(0.1)) as usize,
    );
    let mut all = Vec::with_capacity(from + 2 * half + 64);
    for _ in 0..(from + 2 * half).div_ceil(32) {
        let mut y = [0.0; 32];
        plan(&mut v, m, t, rate, set);
        run(&mut v, m, t, rate, &mut y);
        all.extend(y);
    }
    // 高さ hz の強さと向き
    let see = |x: &[f32], hz: f32| -> (f32, f32) {
        let step = TAU * hz / rate;
        let (s, c) = step.sin_cos();
        let (mut a, mut b, mut re, mut im) = (1.0f32, 0.0f32, 0.0, 0.0);
        for (i, x) in x.iter().enumerate() {
            let w = 1.0 - (TAU * i as f32 / half as f32).cos();
            re += w * x * a;
            im += w * x * b;
            (a, b) = (a * c - b * s, a * s + b * c);
        }
        ((re * re + im * im).sqrt() / half as f32, im.atan2(re))
    };
    let (one, two) = (&all[from..from + half], &all[from + half..from + 2 * half]);
    let count = ((12_000.0 / t.hz) as usize).clamp(2, 24);
    let parts: Vec<f32> = (1..=count)
        .map(|n| {
            see(one, t.hz * n as f32)
                .0
                .hypot(see(two, t.hz * n as f32).0)
        })
        .collect();
    let top = parts.iter().fold(1.0e-12f32, |m, x| m.max(*x));
    let sub = [
        0.2, 0.25, 0.3333, 0.4, 0.5, 0.6, 0.6667, 0.75, 1.25, 1.3333, 1.5,
    ]
    .iter()
    .filter(|q| (t.hz * *q) > 25.0)
    .map(|q| see(two, t.hz * q).0)
    .fold(1.0e-12f32, f32::max);
    // いちばん強い倍音の向きの進み方から、高さのずれを細かく出す。リードが閉じきって無音になった音には、倍音がない
    let n = parts.iter().position(|x| *x == top).unwrap_or(0) + 1;
    let hz = t.hz * n as f32;
    let gone = see(one, hz).1 - see(two, hz).1 - TAU * (hz * half as f32 / rate).fract();
    let gone = gone - TAU * (gone / TAU).round();
    let off = gone / TAU / (half as f32 / rate);
    let fine = 1200.0 * (1.0 + off / hz).max(0.5).log2();
    let rough = if v.heard > 0.0 {
        1200.0 * (v.heard / t.hz).log2()
    } else {
        2000.0
    };
    let cents = if rough.abs() > 80.0 { rough } else { fine };
    let power: f32 = parts.iter().map(|x| x * x).sum();
    // 何周期か後の波と重ねて、同じ形がくり返しているかを見る
    let same = {
        let x = &all[from..];
        let period = rate / t.hz;
        let lag = period * (400.0 / period).ceil();
        let like = |lag: usize| {
            let (mut both, mut a, mut b) = (0.0f32, 1.0e-20f32, 1.0e-20f32);
            for (x, y) in x[lag..].iter().zip(x) {
                both += x * y;
                a += x * x;
                b += y * y;
            }
            both / (a * b).sqrt()
        };
        let all: Vec<f32> = ((lag * 0.985) as usize..=(lag * 1.015) as usize + 1)
            .map(like)
            .collect();
        // 高い音では 1 周期が数サンプルしかないので、山の頂上をサンプルの間からも求める
        all.windows(3)
            .filter(|w| w[1] >= w[0] && w[1] >= w[2])
            .map(|w| w[1] + 0.125 * (w[0] - w[2]).powi(2) / (2.0 * w[1] - w[0] - w[2]).max(1.0e-9))
            .fold(0.0, f32::max)
            .min(1.0)
    };
    // 大きさの揺れは、1 周期より短くは区切らない
    let slot = (rate / t.hz * (t.hz / 200.0).ceil()) as usize;
    let size: Vec<f32> = all
        .chunks(slot)
        .map(|x| (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt())
        .collect();
    let late = &size[from / slot..size.len() - 1];
    let mean = late.iter().sum::<f32>() / late.len() as f32;
    let sway = (late.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / late.len() as f32).sqrt();
    Heard {
        parts: std::array::from_fn(|i| parts.get(i).map_or(-90.0, |x| 20.0 * (x / top).log10())),
        cents,
        sub: 20.0 * (sub / top).log10(),
        first: 20.0 * (parts[0] / top).log10(),
        even: 20.0 * (parts[1] / top).log10(),
        wait: size.iter().position(|x| *x > 0.5 * mean).unwrap_or(0) as f32 * slot as f32 / rate
            * 1000.0,
        level: mean,
        bright: parts
            .iter()
            .enumerate()
            .map(|(i, x)| x * x * (i + 1) as f32)
            .sum::<f32>()
            / power.max(1.0e-20),
        sway: sway / mean.max(1.0e-12),
        burst: 20.0 * (size.iter().fold(0.0, |m: f32, x| m.max(*x)) / mean.max(1.0e-12)).log10(),
        same,
        above: [4000.0, 8000.0].map(|cut| above(&all[from..], cut, rate)),
        high: {
            let cut = if let Shape::Holes { cut, .. } = m.shape {
                2.0 * cut as f32
            } else {
                4000.0
            };
            let high: f32 = parts
                .iter()
                .enumerate()
                .filter(|(i, _)| t.hz * (i + 1) as f32 > cut)
                .map(|(_, x)| x * x)
                .sum();
            10.0 * (high / power.max(1.0e-20)).max(1.0e-9).log10()
        },
    }
}
/// cut Hz より上の大きさ dB（全体に対して）。4 次のハイパスで分ける
fn above(x: &[f32], cut: f32, rate: f32) -> f32 {
    let (s, c) = (TAU * cut / rate).sin_cos();
    let mut y: Vec<f32> = x.to_vec();
    for q in [0.5412, 1.3066] {
        let a = s / (2.0 * q);
        let (b, k) = ((1.0 + c) / 2.0 / (1.0 + a), 1.0 / (1.0 + a));
        let (mut p, mut r) = ([0.0f32; 2], [0.0f32; 2]);
        for v in &mut y {
            let z = b * (*v - 2.0 * p[0] + p[1]) + k * (2.0 * c * r[0] - (1.0 - a) * r[1]);
            (p, r) = ([*v, p[0]], [z, r[0]]);
            *v = z;
        }
    }
    // はじめの 5 ミリ秒は、フィルターの立ち上がりなので除く
    let skip = (0.005 * rate) as usize;
    let size = |x: &[f32]| x[skip..].iter().map(|x| x * x).sum::<f32>();
    10.0 * (size(&y) / size(x).max(1.0e-20)).max(1.0e-9).log10()
}
/// 手本の倍音の並び：強さの番号、鍵、倍音 1〜12 の dB、4 kHz と 8 kHz より上の大きさ dB（全体に対して）
pub static LIKE: std::sync::OnceLock<Vec<(usize, f32, [f32; 12], [f32; 2])>> =
    std::sync::OnceLock::new();
pub const FORCES: [f32; 4] = [0.2, 0.45, 0.7, 0.95];
/// 鍵 1 つを、いろいろな吹き方で鳴らし、いちばんよく鳴る吹き方を選ぶ
/// 隣の鍵の吹き方 near から始め、なるべく離れない。うまく鳴らないときだけ、広く探す
fn practice(
    m: &Make,
    t: &mut Tube,
    twin: &mut Tube,
    rate: f32,
    tries: usize,
    near: Option<Skill>,
) -> [Heard; 4] {
    let home = near.map_or(Skill::default(), |s| Skill {
        tune: 1.0,
        level: 1.0,
        ..s
    });
    let listen = |t: &Tube| FORCES.map(|f| try_note(m, t, rate, f, 5, Touch::Breath));
    // 息が少し強くても弱くても、間の強さでも、同じ音で鳴るか。ぎりぎりの吹き方を選ばない
    let near_by = |t: &mut Tube| {
        let air = t.skill.air;
        let all = [
            (0.93, 0.3, 77),
            (1.07, 0.85, 78),
            (1.0, 0.6, 79),
            (1.0, 0.35, 80),
            (1.0, 0.75, 81),
            (1.0, 0.6, 77),
        ]
        .map(|(k, f, dice)| {
            t.skill.air = air * k;
            try_note(m, t, rate, f, dice, Touch::Breath)
        });
        t.skill.air = air;
        all
    };
    let mut best = (f32::MIN, Skill::default(), [Heard::default(); 4], false);
    let mut grade = 0.0;
    let mut sound = 0;
    let mut dice = 12345u32 ^ t.hz.to_bits();
    let mut chance = || {
        dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        dice as i32 as f32 / 2_147_483_648.0
    };
    // 空気の流れは、低い音ほどゆっくり吹く
    let (reach, lean) = match m.mouth {
        Mouth::Jet { .. } => (0.8, 0.4),
        Mouth::Tongue { .. } => (0.9, 0.3),
        _ => (0.35, 0.0),
    };
    for i in 0..4 * tries {
        // はじめは広く、あとはよかった所の近くを試す
        let well = best.3 && sound == 9 && best.2.iter().all(Heard::good);
        // うまく鳴らない鍵だけ、広く探し続ける
        if i >= tries && well {
            break;
        }
        let (wide, from) = if i >= tries {
            if i % 2 == 0 {
                // 隣の鍵の吹き方から離れた所も探す
                (1.3, if i % 4 == 0 { Skill::default() } else { home })
            } else {
                (0.3, best.1)
            }
        } else if i < tries * 2 / 3 {
            (
                if near.is_some() && (i < tries / 3 || well) {
                    0.25
                } else {
                    1.0
                },
                home,
            )
        } else {
            (0.2, best.1)
        };
        t.skill = Skill {
            grip: if i == 0 {
                home.grip
            } else {
                from.grip * (0.5 * wide * chance()).exp2()
            },
            air: if i == 0 {
                home.air
            } else {
                from.air * (reach * wide * chance() - lean * wide).exp2()
            },
            ..from
        };
        // 高さは、2 番目の強さで合わせる
        for _ in 0..2 {
            let h = try_note(m, t, rate, FORCES[1], 5, Touch::Breath);
            if h.cents.abs() < 300.0 {
                t.skill.tune *= (-h.cents / 1200.0).exp2();
            }
        }
        let all = listen(t);
        let side = near_by(t);
        // 息を変えると高さも少し動く。別の音に飛んでいないかだけを見る
        twin.skill = t.skill;
        // 息の雑音しだいで別の鳴り方に落ち着く吹き方があるので、雑音も替えて聞く
        let fast = [79, 77].map(|dice| try_note(m, twin, 2.0 * rate, 0.6, dice, Touch::Breath));
        let same_size = fast
            .iter()
            .chain([&side[5]])
            .all(|h| (h.level / side[2].level.max(1.0e-9)).log2().abs() < 0.4);
        let steady = same_size
            && side.iter().chain(&fast).all(|h| {
                h.cents.abs() < 60.0 && h.sub < -20.0 && h.first > -22.0 && h.burst < 12.0
            });
        let far = ((t.skill.grip / home.grip).log2().abs() + (t.skill.air / home.air).log2().abs())
            * if near.is_some() { 0.2 } else { 0.05 };
        let worst = all
            .iter()
            .map(Heard::score)
            .fold(if steady { 1.0 } else { 0.0 }, f32::min);
        // 金管は、強く吹くほど倍音が増える。低い音ほど多い
        let gleam = |h: &Heard, f: f32| {
            let goal = 1.0 + (0.8 + 2.4 * f) * (m.middle() / t.hz).powf(0.6);
            let down = |x: f32, a: f32, b: f32| ((b - x) / (b - a)).clamp(0.0, 1.0);
            match m.mouth {
                // 弱い音は丸く、強いほど高い倍音が増える。明るすぎても暗すぎても下げる
                Mouth::Lip { .. } => {
                    let near = 1.0 - ((h.bright - 0.5) / (goal - 0.5)).ln().abs() / 0.9;
                    0.2 + 0.4 * near.clamp(0.0, 1.0) + 0.4 * down(h.high, -50.0 + 28.0 * f, -14.0)
                }
                // 弱い音は基音が主で、強いほど倍音が増える。カットオフより上は小さい。数値は設計値
                Mouth::Jet { .. } => {
                    0.1 + 0.3 * down(-h.first, 1.0 + 3.0 * f, 14.0)
                        + 0.3 * down(h.high, -34.0 + 12.0 * f, -6.0)
                        + 0.3 * down(-h.even, 18.0, 36.0)
                }
                Mouth::Reed { .. } => 0.2 + 0.8 * down(h.high, -32.0 + 14.0 * f, -6.0),
                Mouth::Tongue { .. } => 1.0,
            }
        };
        // 手本の倍音の並びがあれば、近いほどよい。-45 dB より小さい倍音は区別しない
        let like = |h: &Heard, i: usize| {
            let key = 69.0 + 12.0 * (t.hz / 440.0).log2();
            let goal = LIKE
                .get()?
                .iter()
                .filter(|g| g.0 == i)
                .min_by(|a, b| (a.1 - key).abs().total_cmp(&(b.1 - key).abs()))?;
            let n = ((9_000.0 / t.hz) as usize).clamp(1, 12);
            let off: f32 = h
                .parts
                .iter()
                .zip(goal.2)
                .take(n)
                .map(|(a, b)| (a.max(-45.0) - b.max(-45.0)).abs())
                .sum();
            // 13 番目より上も含めて、高い音が手本より多すぎないか
            let over: f32 = h
                .above
                .iter()
                .zip(goal.3)
                .map(|(a, b)| (a - b.max(-40.0) - 6.0).max(0.0))
                .sum();
            Some((1.0 - off / n as f32 / 18.0 - over / 40.0).clamp(0.0, 1.0))
        };
        let gleam = all
            .iter()
            .enumerate()
            .map(|(i, h)| {
                h.score() * (0.1 + 0.9 * like(h, i).unwrap_or_else(|| gleam(h, FORCES[i])))
            })
            .sum::<f32>()
            / 4.0;
        // 正しく鳴る強さの数を、音色より先に見る
        let right = all.iter().filter(|h| h.good()).count() + if steady { 1 } else { 0 };
        // 2 つの鳴り方のどちらにも落ち着ける吹き方がある。よさそうなら、息の雑音をさらに替えて確かめる
        let sure = if right == 5 {
            // 曲の中では、息も数パーセント揺れている
            let air = t.skill.air;
            // 舌で始めた音でも、同じ高さで鳴るか
            let each = [
                (101, 0.94, Touch::Soft),
                (138, 1.0, Touch::Breath),
                (175, 1.06, Touch::Hard),
            ];
            let count = each
                .into_iter()
                .flat_map(|(dice, k, touch)| [0.2, 0.7, 0.95].map(|f| (dice, k, touch, f)))
                .filter(|&(dice, k, touch, f)| {
                    t.skill.air = air * k;
                    let h = try_note(m, t, rate, f, dice, touch);
                    h.near().good()
                })
                .count();
            t.skill.air = air;
            count
        } else {
            0
        };
        let score = gleam + 0.5 * worst - far + 0.4 * right as f32 + 0.2 * sure as f32;

        if score > best.0 {
            best = (score, t.skill, all, steady);
            grade = gleam;
            sound = sure;
        }
    }
    (t.skill, t.grade) = (best.1, grade);
    // 強く吹いたときだけ鳴る鍵が、急に大きくならないようにする
    let level = 0.1 / best.2[2].level.max(0.4 * best.2[3].level).max(1.0e-9);
    t.skill.level = match near {
        // すぐに消える音を、大きくして補わない
        Some(last) if best.2[2].sway > 0.5 => last.level,
        // 鳴らない管に残った息の雑音も、補わない。隣の鍵の 8 倍（18 dB）までにする
        Some(last) => level.min(8.0 * last.level),
        None => level,
    };
    best.2
}

#[derive(Clone, Copy)]
struct Set {
    bend: f32,
    vibrato: f32,
    ear: bool,
}

impl Make {
    /// 音域の真ん中の高さ Hz
    fn middle(&self) -> f32 {
        440.0 * ((0.5 * (f32::from(self.keys.0) + f32::from(self.keys.1)) - 69.0) / 12.0).exp2()
    }
    /// 鍵の指使い
    fn part(&self, key: u8) -> (u8, usize, u8) {
        if let Shape::Brass { base, .. } = self.shape {
            // ピストンや管の抜き差しは音を下げるだけなので、その鍵より高い、いちばん近い倍音を使う。7 番目は低すぎるので使わない
            let up = f32::from(key) - f32::from(base);
            let n = (2..30)
                .filter(|n| *n != 7)
                .find(|&n| 12.0 * (n as f32).log2() > up - 0.4)
                .unwrap();
            return (key, n, 0);
        }
        self.parts
            .iter()
            .rev()
            .find(|p| p.0 <= key)
            .copied()
            .unwrap_or((key, 1, 0))
    }
    /// 舌で息を切れる楽器か。自由リードの楽器とオルガンには、舌を使わない
    fn tongued(&self) -> bool {
        !self.machine() && !matches!(self.mouth, Mouth::Tongue { .. })
    }
    /// 人の息ではなく、送風機で鳴らすか
    fn machine(&self) -> bool {
        matches!(self.shape, Shape::Pipe { .. })
    }
    /// 計算に使う共鳴の数
    fn count(&self) -> usize {
        match self.shape {
            Shape::Brass { .. } => 32,
            Shape::Pipe { .. } => 24,
            Shape::Box { .. } => 8,
            Shape::Holes { .. } => 40,
        }
    }
}

/// 1 つの声を進める
fn run(v: &mut Voice, m: &Make, t: &Tube, rate: f32, out: &mut [f32]) {
    let n = over(rate);
    let fs = rate * n as f32;
    let dt = 1.0 / fs;
    // オルガンの風は送風機が一定に保つので、弾く強さでは変わらない
    let e = if m.machine() { 0.5 } else { v.force };
    let up = if v.held { v.up } else { v.stop };
    let slow = 1.0 - (-2.2 / (up * 0.001 * fs)).exp();
    let shut = 1.0 - (-2.2 / (m.stop * 0.001 * rate)).exp();
    let gain = v.part * t.skill.level * 10.0f32.powf(m.reach * (e - 0.6) / 20.0);
    let turn = 1.0 - (-1.0 / (0.003 * rate)).exp();
    // つないだ音は、前の管の空気を引き継いで始まる。前の管の方が強く鳴っていたときは、その揺れが収まるまで、倍率をゆっくり上げる
    let mut loud = v.loud.unwrap_or(gain).min(gain);
    let rise = 1.0 - (-1.0 / (0.03 * rate)).exp();
    let show = if v.last { 0.0 } else { 1.0 };
    let soft = 1.0 - (-TAU * 1800.0 * dt).exp();
    let heard = 1.0 - (-TAU * 1.2 * t.hz * dt).exp();
    let base = 1.0 - (-TAU * 0.05 * t.hz * dt).exp();
    let Skill { grip, air, .. } = t.skill;
    for y in out {
        // 区切りの長さで変わらないように、1 サンプルごとに決める。舌が当たっている間は、息が届かない
        let goal = if (v.held || v.hold > 0.0) && v.age >= 0.0 {
            1.0
        } else {
            0.0
        };
        let mut mean = 0.0;
        for _ in 0..n {
            v.breath += slow * (goal - v.breath);
            let r = v.noise() * (fs / 96_000.0).sqrt(); // 細かく刻んでも、低い音の雑音の大きさが変わらない
            // 雑音は、揺れが育つまでの数周期でゆっくり入れる。はじめから全部入れると、どの共鳴で鳴るかが運で決まる
            let calm = match m.mouth {
                Mouth::Reed { .. } => (v.age * t.hz / 12.0).clamp(0.0, 1.0).powi(2),
                _ => 1.0,
            };
            let rough = 1.0 + calm * m.noise * v.hiss.low(r, soft) * 6.0;
            let p = v.air.step();
            let press;
            match m.mouth {
                Mouth::Reed { gap, hz, q, blow } => {
                    // 圧力は、リードが閉じる圧力を 1 とする
                    let pm = v.breath * mix(blow, e) * v.shake * air;
                    let w = TAU * hz;
                    v.v += dt * (w * w * (1.0 - (pm - p) - v.x) - q * w * v.v);
                    v.x += dt * v.v;
                    if v.x < 0.0 {
                        // 閉じきって、わずかに跳ね返る
                        (v.x, v.v) = (0.0, 0.3 * v.v.abs());
                    }
                    // リードは反った台に沿って先から閉じるので、流れは急には止まらない
                    let slit = 0.5 * (v.x + v.x.hypot(SEAL)) - 0.5 * SEAL * (1.0 - v.x.min(1.0));
                    let u = flow(
                        pm - p,
                        mix(gap, e) * grip * slit.clamp(0.0, 2.0) * rough,
                        v.air.now,
                    );
                    mean += v.air.add(u);
                    press = p + v.air.now * u;
                }
                Mouth::Lip {
                    blow,
                    open,
                    wide,
                    ease,
                    q,
                    lip,
                } => {
                    let pm = v.breath * mix(blow, e) * v.shake * air;
                    let p = p * t.unit;
                    let w = TAU * t.hz * v.ratio * lip * grip.powf(0.25);
                    // 高い音ほど、唇を軽く小さく使い、強い息で吹く
                    let high = t.hz / m.middle();
                    let (pm, ease) = (pm * high.sqrt(), ease * high);
                    let rest = mix(open, e) * 1.0e-3;
                    v.v += dt * (w * w * (rest - v.x) - w / q * v.v + ease * (pm - p));
                    v.x += dt * v.v;
                    let area = v.x.max(0.0) * wide * 1.0e-3 * (2.0 / RHO as f32).sqrt();
                    let u = flow(pm - p, area * rough, v.air.now * t.unit);
                    press = p + v.air.now * t.unit * u;
                    let go = v.air.add(u) * t.unit;
                    mean += v.ring(go, m.steep, m.edge, fs) * 1.0e-3;
                }
                Mouth::Tongue {
                    blow,
                    rest,
                    thick,
                    deep,
                    q,
                    cell,
                    neck,
                } => {
                    let bellows = v.breath * mix(blow, e) * v.shake * air;
                    let w = TAU * t.hz * v.ratio;
                    // 高い音の舌は、短く薄い
                    let small = (m.middle() / t.hz).powf(0.35);
                    // 低い舌は先が重く厚いので、揺れが枠の深さを越えない
                    let (rest, thick) =
                        (rest * small * grip * 1.0e-3, thick * small * small * 1.0e-3);
                    // 手前の部屋の共鳴より高い音でも舌が振れないので、高い鍵の部屋は小さくする
                    let most = (C as f32 / (TAU * 1.25 * t.hz)).powi(2) / neck;
                    let cell = (cell * 1.0e-6).min(most);
                    let (deep, edge) = (deep * small * 1.0e-3, 0.024 * small);
                    let d = v.room - p * t.unit;
                    v.v += dt * (w * w * (rest - v.x) - w / q * v.v - 1.6 / (7800.0 * thick) * d);
                    v.x += dt * v.v;
                    // 枠の外では縁のすき間、枠の中ではわずかな遊びだけが開く
                    let gap = v.x.max(-deep - v.x).max(0.0).hypot(4.0e-5);
                    let area = 0.6 * edge * gap * rough;
                    // すき間の空気の重さがあるので、流れは急に変われない
                    let heavy = RHO as f32 * (thick + 2.0 * gap) / area;
                    let drag = 0.5 * RHO as f32 / (area * area);
                    // 舌が動くと、部屋の空気を引き、その分だけ反対側の管を押す
                    let push = 0.4 * edge * 0.0035 * v.v;
                    // 管の圧力は、この刻みの流れでもすぐに変わる
                    let back = v.air.now * t.unit;
                    let (k, g) = (
                        dt / heavy * drag,
                        v.flow[0] + dt / heavy * (d + back * push),
                    );
                    let l = 1.0 + dt / heavy * back;
                    let u = 2.0 * g / (l + (l * l + 4.0 * k * g.abs()).sqrt());
                    // 舌にも、この刻みの管の圧力をかける。流れだけにかけると、合わせて力が生まれ、音が止まらない
                    v.v += dt * 1.6 / (7800.0 * thick) * back * (u - push);
                    // 手前の部屋には、ふいごからの流れが入る
                    v.flow[1] +=
                        dt / (RHO as f32 * neck) * (bellows - v.room) - dt * 900.0 * v.flow[1];
                    v.room += dt * (RHO * C * C) as f32 / cell * (v.flow[1] - u + push);
                    v.flow[0] = u;
                    mean += v.air.add(u - push) * t.unit;
                    press = v.x;
                }
                Mouth::Jet {
                    far,
                    thick,
                    speed,
                    skew,
                } => {
                    // 流れの速さは、ふちまで届く時間が 1 周期の決まった割合になるように選ぶ
                    let (far, thick) = (far * t.size * 1.0e-3, thick * t.size * 1.0e-3);
                    let real = mix(speed, e) * air * far * t.hz * v.breath.sqrt() * v.shake;
                    let quick = real.max(1.0); // 割り算に使う。息が止まるときに 0 で割らない
                    let hole = far * 1.9 * (RHO as f32 * C as f32 / (t.unit * PI as f32)).sqrt();
                    let past = p / t.unit / hole; // 歌口の空気の速さ
                    let i = v.at % v.line.len();
                    // 流れの根元は、管の空気の速さ / 流れの速さ × 流れの厚さだけ揺れ、ふちまで進む間に育つ（Verge ほか、Auvray ほか）
                    v.line[i] = thick * past / quick;
                    v.at += 1;
                    let wait = (far / (0.4 * quick) * fs).clamp(1.0, v.line.len() as f32 - 2.0);
                    let grow = -(0.38 * far / thick).exp() * grip;
                    let b = 0.4 * thick;
                    let sway = grow * v.late(wait) + b * (rough - 1.0);
                    let now = b * real * ((sway / b) - skew).tanh();
                    let gap = 4.0 / std::f32::consts::PI * (2.0 * thick * far).sqrt();
                    let push = RHO as f32 * gap / far * (now - v.was_jet.unwrap_or(now)) * fs;
                    v.was_jet = Some(now);
                    let drag = -0.5 * RHO as f32 * past * past.abs() / 0.36;
                    mean += v.air.add(push + drag) * 1.0e-3;
                    press = p;
                }
            }
            // 高さを聞く：下から 0 を横切る間隔
            let h = v.ear.low(press, heard);
            v.calm += base * (h - v.calm);
            let x = h - v.calm;
            if v.was <= 0.0 && x > 0.0 && v.run > 0.6 * fs / t.hz {
                let part = x / (x - v.was).max(1.0e-12);
                let now = fs / (v.run - part).max(1.0);
                v.heard = if v.heard > 0.0 && (now / v.heard - 1.0).abs() < 0.2 {
                    v.heard + 0.12 * (now - v.heard)
                } else {
                    now
                };
                v.run = part;
            }
            v.run += 1.0;
            v.was = x;
        }
        // 鍵を離すと穴がふさがるので、舌がまだ揺れていても、外には聞こえない
        if !v.held && matches!(m.mouth, Mouth::Tongue { .. }) {
            v.lid -= shut * v.lid;
        }
        if v.hold > 0.0 {
            v.hold -= 1.0 / rate;
        } else {
            v.fade += turn * (show - v.fade);
        }
        loud += rise * (gain - loud);
        let x = mean / n as f32 * loud * v.lid * v.fade;
        v.quiet = (v.quiet * 0.9995).max(x.abs());
        v.end = x;
        *y += x;
    }
    v.loud = Some(loud);
}
/// すき間を通る流れ。圧力の差 d は流れ自身でも変わるので、合わせて解く（now は流れ 1 が変える圧力）
fn flow(d: f32, area: f32, now: f32) -> f32 {
    let g = now * area;
    area * 0.5 * ((g * g + 4.0 * d.abs()).sqrt() - g) * d.signum()
}
