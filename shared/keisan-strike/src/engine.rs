//! 打楽器。叩く物が触れている間の力を、揺れる物の動きと合わせて計算する
use crate::build::{Forms, build};
use crate::levels::level;
use crate::modes::{Mode, SLOPES};
use grand_engine::conv::Conv;
use grand_engine::design::room;
use std::f32::consts::TAU;

pub const LANES: usize = 8;
pub const LOOSE: usize = 8;
const SMALL: f32 = 1.0e-7; // これより小さい音の計算は休む（−140 dB）

/// 叩く物：ばちの頭、棒、指
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub mass: f32,         // kg
    pub hard: f32,         // N/m^power
    pub power: f32,        // 押し込みに対する力の増え方
    pub loss: f32,         // 押し込みと戻りの差 s/m
    pub speed: (f32, f32), // 弱く、強く m/s
    pub size: f64,         // 当たる所の半径 m
}
/// 触れたり離れたりする小さな物
#[derive(Clone, Copy, Debug, Default)]
pub struct Loose {
    pub mass: f32,   // 0 なら、2 枚の板どうしが直接当たる
    pub gap: f32,    // 止まっているときのすき間 m。負なら押し付けられている
    pub pull: f32,   // 戻す力 N/m
    pub hard: f32,   // 当たりの硬さ N/m
    pub drag: f32,   // 当たったときの失い方 s/m
    pub walls: bool, // 反対側にも壁がある（鈴）
    pub sound: f32,  // 当たった音が直接出る強さ
}
/// 組み立てた 1 つ
#[derive(Clone, Default)]
pub struct Object {
    pub modes: Vec<Mode>,
    pub loose: Vec<Loose>,
    pub tight: f64,                    // 伸びで上がる張りの割合
    pub warp: f64,                     // 板のゆがみの強さ。0 なら無し
    pub twin: (f64, f64), // へこんだ面の、1 番目と 2 番目の揺れのつながり：硬さ、面の丸み
    pub tube: Option<(f64, f64, f64)>, // 共鳴管：高さ Hz、減り方 1/s、強さ
    pub pickup: Option<(f32, f32)>, // 電気の拾い方：中心からのずれ、距離 m
}
/// 鳴らし方
#[derive(Clone, Copy)]
pub struct Make {
    pub name: &'static str,
    pub keys: (u8, u8),
    pub kind: crate::build::Kind,
    pub hit: Hit,
    pub stop: f32,           // 鍵を離したときに止める速さ ms。0 なら鳴らしたまま
    pub tremolo: (f32, f32), // 管のふたが回る速さ Hz、深さ
    pub room: f32,
    pub twice: bool, // 当たりを 2 倍の細かさで計算する
    pub lean: f32,   // 1 オクターブ上の鍵で、ばちの硬さを何倍にするか
    pub most: u8,    // 同時に響く数。超えたら、いちばん前に打った音から止める
}

type Lane = [f32; LANES];
struct Body {
    turn: Vec<[Lane; 2]>,
    base: Vec<[Lane; 2]>, // 余韻の長さを変える前の turn
    loss: Vec<Lane>,      // 1 刻みの減り方
    extra: f32,           // いま使っている余韻の長さ
    push: Vec<Lane>,
    sink: Vec<Lane>, // 高さ（変位）へ直す 1/w
    lift: Vec<Lane>, // 加速度へ直す w
    out: Vec<[Lane; 2]>,
    stretch: Vec<Lane>,
    feed: Vec<Lane>,
    touch: Vec<[Lane; LOOSE]>,
    slope: Vec<[Lane; SLOPES]>,
    angle: Vec<Lane>,
    now: Vec<[Lane; 2]>, // 速さ、w・変位
    awake: usize,        // 先頭から何組を計算するか。早く消える揺れを後ろに並べ、消えたら休ませる
    fix: Vec<Lane>,      // この刻みで加える力
    object: Object,
    tube: [f32; 2],
    spin: [f32; 3],
    near: Vec<(f32, f32)>,             // ゆるい物の位置と速さ
    hit: Option<(Hit, f32, f32, f32)>, // 頭の位置、速さ、触れてからの時間
    grip: [[f32; SLOPES]; SLOPES],     // 板の傾きを見る所どうしのつながり 1/(kg m²)
    bend: f32,
    high: f32, // ピッチベンドで、揺れの速さを何倍にするか
    fade: f32,
    held: bool,
    on: bool,
    left: u32, // 同時に響く数を超えた音を、消し終わるまでの残りのサンプル数。0 なら消していない
    still: [f32; 2], // 動かない圧力。鳴り終わりを決めるときに引く
    size: f32, // 前に確かめてからの、音の大きさの合計
    quiet: f32,
    power: f32,
    flux: f32,
    give: [f32; LOOSE], // ゆるい物の当たる所の動きやすさ 1/kg。ほかの所から伝わる分も足す
    soft: f32,          // 叩く所の動きやすさの合計 1/kg
    age: f32,
    tick: u32,
    gain: f32,
    force: f32, // いま叩く物が押している力 N
}
fn lanes(modes: &[Mode], f: impl Fn(&Mode) -> f64) -> Vec<Lane> {
    modes
        .chunks(LANES)
        .map(|part| std::array::from_fn(|i| part.get(i).map_or(0.0, &f) as f32))
        .collect()
}
/// 板の伸びが、見ている所の傾きを戻す力。エネルギーは ½k Σ|傾き|⁴。
/// 力 f で dt² だけ戻った後の傾き s での力を使う：s + dt²·grip·f(s) = lean。
/// これは少し柔らかくしたエネルギーの勾配そのものなので、長く鳴らしてもエネルギーが増えず、硬すぎて発散することもない
fn stretch(k: f32, dt: f32, grip: &[[f32; SLOPES]; SLOPES], lean: &[f32; SLOPES]) -> [f32; SLOPES] {
    let force = |s: &[f32; SLOPES]| -> [f32; SLOPES] {
        std::array::from_fn(|i| {
            let (a, b) = (s[i & !1], s[i | 1]);
            2.0 * k * (a * a + b * b) * s[i]
        })
    };
    let mut s = *lean;
    for _ in 0..4 {
        let f = force(&s);
        // (I + dt²·grip·H) 直し = 残り を、掃き出し法で解く
        let mut a = [[0.0f32; SLOPES + 1]; SLOPES];
        for (r, row) in a.iter_mut().enumerate() {
            for p in 0..SLOPES / 2 {
                let (x, y) = (s[2 * p], s[2 * p + 1]);
                let (gx, gy) = (dt * dt * grip[r][2 * p], dt * dt * grip[r][2 * p + 1]);
                let (xx, xy, yy) = (
                    2.0 * k * (3.0 * x * x + y * y),
                    4.0 * k * x * y,
                    2.0 * k * (x * x + 3.0 * y * y),
                );
                row[2 * p] = gx * xx + gy * xy;
                row[2 * p + 1] = gx * xy + gy * yy;
            }
            row[r] += 1.0;
            let moved: f32 = grip[r].iter().zip(&f).map(|(g, f)| g * f).sum();
            row[SLOPES] = lean[r] - s[r] - dt * dt * moved;
        }
        for c in 0..SLOPES {
            let top = (c..SLOPES)
                .max_by(|x, y| a[*x][c].abs().total_cmp(&a[*y][c].abs()))
                .unwrap();
            a.swap(c, top);
            let row = a[c];
            for below in a.iter_mut().skip(c + 1) {
                let g = below[c] / row[c];
                (c..=SLOPES).for_each(|i| below[i] -= g * row[i]);
            }
        }
        let mut fix = [0.0f32; SLOPES];
        for r in (0..SLOPES).rev() {
            let known: f32 = (r + 1..SLOPES).map(|i| a[r][i] * fix[i]).sum();
            fix[r] = (a[r][SLOPES] - known) / a[r][r];
        }
        let most = fix.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        s.iter_mut().zip(&fix).for_each(|(s, f)| *s += f);
        if most < 1.0e-7 {
            break;
        }
    }
    force(&s)
}
fn dot(a: &Lane, b: &Lane) -> f32 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}
impl Object {
    /// 打ったあと、揺れどうしが影響し合わずに消えていく物か。
    /// 響き線・板のゆがみ・面のくぼみ・磁石は、小さな揺れも使うか、大きくする
    fn free(&self) -> bool {
        self.loose.is_empty() && self.warp == 0.0 && self.twin.0 == 0.0 && self.pickup.is_none()
    }
}
impl Body {
    fn new(mut object: Object, fs: f64) -> Body {
        if object.free() {
            object.modes.sort_by(|a, b| a.fall.total_cmp(&b.fall));
        }
        let m = &object.modes;
        let (c, s) = (
            lanes(m, |m| (-m.fall / fs).exp() * (m.w / fs).cos()),
            lanes(m, |m| (-m.fall / fs).exp() * (m.w / fs).sin()),
        );
        let n = c.len();
        let turn: Vec<_> = c.into_iter().zip(s).map(|(c, s)| [c, s]).collect();
        let touch: Vec<Vec<Lane>> = (0..LOOSE).map(|j| lanes(m, |m| m.touch[j])).collect();
        let slope: Vec<Vec<Lane>> = (0..SLOPES).map(|j| lanes(m, |m| m.slope[j])).collect();
        let spin = object.tube.map_or([0.0; 3], |(hz, fall, gain)| {
            let fade = (-fall / fs).exp();
            let (s, c) = (std::f64::consts::TAU * hz / fs).sin_cos();
            [
                (c * fade) as f32,
                (s * fade) as f32,
                (gain * 2.0 * fall / fs) as f32,
            ]
        });
        Body {
            base: turn.clone(),
            turn,
            loss: lanes(m, |m| m.fall / fs),
            extra: 1.0,
            push: lanes(m, |m| m.push),
            sink: lanes(m, |m| 1.0 / m.w.max(1.0)),
            lift: lanes(m, |m| m.w),
            out: lanes(m, |m| m.out[0])
                .into_iter()
                .zip(lanes(m, |m| m.out[1]))
                .map(|(a, b)| [a, b])
                .collect(),
            stretch: lanes(m, |m| m.stretch),
            feed: lanes(m, |m| m.feed),
            touch: (0..n)
                .map(|k| std::array::from_fn(|j| touch[j][k]))
                .collect(),
            slope: (0..n)
                .map(|k| std::array::from_fn(|j| slope[j][k]))
                .collect(),
            angle: lanes(m, |m| m.w / fs),
            now: vec![[[0.0; LANES]; 2]; n],
            awake: n,
            fix: vec![[0.0; LANES]; n],
            tube: [0.0; 2],
            spin,
            near: vec![(0.0, 0.0); object.loose.len()],
            hit: None,
            grip: std::array::from_fn(|a| {
                std::array::from_fn(|b| {
                    m.iter().map(|m| m.slope[a] * m.slope[b]).sum::<f64>() as f32
                })
            }),
            bend: 0.0,
            high: 1.0,
            fade: 1.0,
            held: false,
            on: false,
            left: 0,
            still: [0.0; 2],
            size: 0.0,
            quiet: 0.0,
            power: 0.0,
            flux: 0.0,
            give: std::array::from_fn(|j| {
                let own = object.loose.get(j).map_or(0.0, |l| {
                    if l.mass > 0.0 {
                        1.0 / f64::from(l.mass)
                    } else {
                        0.0
                    }
                });
                let near = (0..object.loose.len())
                    .map(|k| m.iter().map(|m| m.touch[j] * m.touch[k]).sum::<f64>().abs())
                    .sum::<f64>();
                (own + near) as f32
            }),
            soft: m.iter().map(|m| m.push * m.push).sum::<f64>() as f32,
            age: 0.0,
            tick: 0,
            gain: 1.0,
            force: 0.0,
            object,
        }
    }
    /// 余韻の長さを変える。1 が標準
    fn ring(&mut self, extra: f32) {
        self.extra = extra;
        let more = 1.0 / extra - 1.0;
        for ((turn, base), loss) in self.turn.iter_mut().zip(&self.base).zip(&self.loss) {
            for i in 0..LANES {
                let fade = (-loss[i] * more).exp();
                (turn[0][i], turn[1][i]) = (base[0][i] * fade, base[1][i] * fade);
            }
        }
    }
    /// 聞こえないほど小さくなった組を、早く消える方から休ませる。
    fn rest(&mut self, over: f32) {
        if self.hit.is_some() || !self.object.free() {
            return;
        }
        while let Some(k) = self.awake.checked_sub(1) {
            let (now, lift, out) = (&mut self.now[k], &self.lift[k], &self.out[k]);
            let size: f32 = (0..LANES)
                .map(|i| {
                    (now[0][i].abs() + now[1][i].abs())
                        * lift[i]
                        * (out[0][i].abs() + out[1][i].abs())
                })
                .sum();
            if size * self.gain / over > SMALL {
                break;
            }
            (*now, self.fix[k]) = Default::default();
            self.awake = k;
        }
    }
    fn clear(&mut self) {
        self.now.iter_mut().for_each(|n| *n = Default::default());
        self.awake = self.now.len();
        (self.tube, self.hit, self.bend, self.fade) = ([0.0; 2], None, 0.0, 1.0);
        (
            self.on, self.held, self.quiet, self.power, self.tick, self.force,
        ) = (false, false, 0.0, 0.0, 0, 0.0);
        (self.left, self.size) = (0, 0.0);
        self.still = [0.0; 2];
        self.near.iter_mut().for_each(|n| *n = (0.0, 0.0));
        self.flux = self
            .object
            .pickup
            .map_or(0.0, |(off, far)| 1.0 / (1.0 + (off / far).powi(2)));
    }
    /// 1 刻み進め、左右の圧力と、管へ送る動きを返す
    fn step(&mut self, dt: f32, tremolo: f32) -> [f32; 2] {
        // 揺れる物だけを進める
        let (bend, fade) = ((1.0 + self.bend) * self.high - 1.0, self.fade);
        let awake = self.awake;
        for ((now, turn), angle) in self.now[..awake]
            .iter_mut()
            .zip(&self.turn)
            .zip(&self.angle)
        {
            let [v, q] = now;
            let [c, s] = turn;
            for i in 0..LANES {
                // 大きさを変えずに、bend のぶんだけ余計に回す
                let a = 0.5 * angle[i] * bend;
                let g = fade / (1.0 + a * a);
                let (p, z) = (g * (1.0 - a * a), g * 2.0 * a);
                let (x, y) = (v[i] * c[i] - q[i] * s[i], v[i] * s[i] + q[i] * c[i]);
                (v[i], q[i]) = (p * x - z * y, p * y + z * x);
            }
        }
        self.fix[..awake].iter_mut().for_each(|f| *f = [0.0; LANES]);
        let mut direct = 0.0;
        self.force = 0.0;
        // 叩く物
        if let Some((hit, x, v, time)) = &mut self.hit {
            let (mut y, mut u) = (0.0, 0.0);
            for ((now, push), sink) in self.now.iter().zip(&self.push).zip(&self.sink) {
                for i in 0..LANES {
                    y += push[i] * now[1][i] * sink[i];
                    u += push[i] * now[0][i];
                }
            }
            let deep = *x - y;
            // 1 刻みの真ん中での重なりで、力を決める。力がかからないときの重なりから、力が両方を押し戻すぶんを引いて
            // 釣り合う所を解く。軽い膜に硬い棒が当たっても発散せず、エネルギーも減りすぎない
            let free = deep + 0.5 * dt * (*v - u);
            let give = 0.5 * dt * dt * (1.0 / hit.mass + self.soft);
            let mut force = 0.0;
            if free > 1.0e-9 {
                let mut d = free;
                for _ in 0..5 {
                    let f = hit.hard * d.powf(hit.power);
                    let slope = 1.0 + give * hit.power * f / d.max(1.0e-9);
                    d = (d - (d + give * f - free) / slope).clamp(1.0e-9, free);
                }
                // 近づく速さで増える分も、力で遅くなった後の速さで決める
                let plain = hit.hard * d.powf(hit.power);
                force = plain
                    * ((1.0 + hit.loss * (*v - u)) / (1.0 + hit.loss * plain * give / (0.5 * dt)))
                        .clamp(0.0, 1.8);
            }
            self.force = force;
            *v -= dt * force / hit.mass;
            *x += dt * *v;
            *time += dt;
            for (fix, push) in self.fix.iter_mut().zip(&self.push) {
                (0..LANES).for_each(|i| fix[i] += push[i] * force);
            }
            if (*v < 0.0 && deep < -0.001) || *time > 0.08 {
                self.hit = None;
            }
        }
        // 響き線・鈴・合わせた板
        if !self.object.loose.is_empty() {
            let (mut y, mut u) = ([0.0f32; LOOSE], [0.0f32; LOOSE]);
            for ((now, touch), sink) in self.now.iter().zip(&self.touch).zip(&self.sink) {
                let q: Lane = std::array::from_fn(|i| now[1][i] * sink[i]);
                for j in 0..LOOSE {
                    y[j] += dot(&touch[j], &q);
                    u[j] += dot(&touch[j], &now[0]);
                }
            }
            let mut back = [0.0f32; LOOSE];
            for (j, (l, (x, v))) in self.object.loose.iter().zip(&mut self.near).enumerate() {
                // 面から見た、ゆるい物の近さ
                let (near, going) = (*x - y[j], *v - u[j]);
                // 叩く物と同じように、1 刻みの真ん中で釣り合わせる
                let give = 1.0 / (1.0 + 0.5 * dt * dt * l.hard * self.give[j]);
                let deep = -(l.gap + near + 0.5 * dt * going);
                let over = near + 0.5 * dt * going - l.gap;
                let mut force = 0.0;
                if deep > 0.0 {
                    let plain = l.hard * deep * give;
                    force = plain
                        * ((1.0 - l.drag * going) / (1.0 + l.drag * plain * dt * self.give[j]))
                            .clamp(0.0, 1.8);
                } else if l.walls && over > 0.0 {
                    let plain = l.hard * over * give;
                    force = -plain
                        * ((1.0 + l.drag * going) / (1.0 + l.drag * plain * dt * self.give[j]))
                            .clamp(0.0, 1.8);
                }
                let rest = if l.gap < 0.0 { l.hard * -l.gap } else { 0.0 }; // はじめから押している分
                if l.mass > 0.0 {
                    *v = (*v + dt * ((force - rest - l.pull * *x) / l.mass - 12.0 * *v))
                        .clamp(-30.0, 30.0);
                    *x += dt * *v;
                }
                back[j] = force - rest;
                direct += l.sound * back[j];
            }
            if back != [0.0; LOOSE] {
                for (fix, touch) in self.fix.iter_mut().zip(&self.touch) {
                    for (touch, back) in touch.iter().zip(back) {
                        (0..LANES).for_each(|i| fix[i] -= touch[i] * back);
                    }
                }
            }
        }
        // へこんだ面は、曲がると必ず伸びる。1 番目の揺れの 2 乗が、2 倍の高さの 2 番目を押し、後から鳴らす
        if self.object.twin.0 > 0.0 {
            let (k, h) = (self.object.twin.0 as f32, self.object.twin.1 as f32);
            let (a, b) = (
                self.now[0][1][0] * self.sink[0][0],
                self.now[0][1][1] * self.sink[0][1],
            );
            // ½k(a² + 2hb)² から、もう数えてある ½k(2hb)² を引いたもの
            self.fix[0][0] -= 2.0 * k * a * (a * a + 2.0 * h * b);
            self.fix[0][1] -= 2.0 * k * h * a * a;
        }
        // 板が大きく曲がると面が伸び、揺れどうしが混ざる
        if self.object.warp > 0.0 {
            let mut lean = [0.0f32; SLOPES];
            for ((now, slope), sink) in self.now.iter().zip(&self.slope).zip(&self.sink) {
                let q: Lane = std::array::from_fn(|i| now[1][i] * sink[i]);
                for (l, s) in lean.iter_mut().zip(slope) {
                    *l += dot(s, &q);
                }
            }
            let pull = stretch(self.object.warp as f32, dt, &self.grip, &lean);
            for (fix, slope) in self.fix.iter_mut().zip(&self.slope) {
                for (f, s) in pull.iter().zip(slope) {
                    (0..LANES).for_each(|i| fix[i] -= f * s[i]);
                }
            }
        }
        // 力を速さに足し、耳と管へ
        let (mut left, mut right, mut feed, mut long) = (0.0, 0.0, 0.0, 0.0);
        for (k, now) in self.now[..awake].iter_mut().enumerate() {
            let (fix, lift, out) = (&self.fix[k], &self.lift[k], &self.out[k]);
            let (flow, stretch) = (&self.feed[k], &self.stretch[k]);
            for i in 0..LANES {
                let a = fix[i] - lift[i] * now[1][i];
                now[0][i] += dt * fix[i];
                left += out[0][i] * a;
                right += out[1][i] * a;
                feed += flow[i] * a;
                long += stretch[i] * now[1][i] * now[1][i];
            }
        }
        self.bend +=
            0.02 * (((1.0 + self.object.tight as f32 * long).sqrt() - 1.0).min(0.25) - self.bend);
        let [c, s, g] = self.spin;
        let (a, b) = (
            self.tube[0] * c - self.tube[1] * s + g * feed,
            self.tube[0] * s + self.tube[1] * c,
        );
        self.tube = [a, b];
        if let Some((off, far)) = self.object.pickup {
            // 磁石の前を横切る速さではなく、磁束の変わり方を拾う
            let y: f32 = self
                .now
                .iter()
                .zip(&self.out)
                .zip(&self.sink)
                .map(|((n, o), s)| (0..LANES).map(|i| o[0][i] * n[1][i] * s[i]).sum::<f32>())
                .sum();
            let see = |y: f32| 1.0 / (1.0 + ((y - off) / far).powi(2));
            let now = see(y);
            let e = (now - self.flux) / dt;
            self.flux = now;
            return [e * 2.0e-4, e * 2.0e-4];
        }
        let wet = a * tremolo;
        [left + wet + direct, right + wet + direct]
    }
}

pub struct Player {
    m: Make,
    low: u8,
    rate: f32,
    bodies: Vec<Body>,
    hall: Conv,
    still: [f32; 2], // 動かない圧力。耳には聞こえないので引く
    spin: f64,
    turn: u64,
    slowest: f64,
    pub bend: f32,  // 半音
    pub extra: f32, // 余韻の長さ。1 が標準
    pub room: f32,
    pub level: bool,
    pub range: Option<f32>, // 最も強い速さが、最も弱い速さの何倍か。表を作るときに使う
}
/// 鍵ごとの準備を、4 つのスレッドに分ける。ブラウザにはスレッドがないので、順に行う
fn spread<T: Send>(keys: &[u8], make: impl Fn(&u8) -> T + Sync) -> Vec<T> {
    if cfg!(target_family = "wasm") {
        return keys.iter().map(make).collect();
    }
    std::thread::scope(|s| {
        let make = &make;
        let jobs: Vec<_> = keys
            .chunks(keys.len().div_ceil(4))
            .map(|part| s.spawn(move || part.iter().map(make).collect::<Vec<_>>()))
            .collect();
        let done = jobs.into_iter().flat_map(|j| j.join().unwrap());
        done.collect()
    })
}
impl Player {
    pub fn new(m: Make, rate: f64) -> Player {
        let keys: Vec<u8> = (m.keys.0..=m.keys.1).collect();
        let over = if m.twice { 2.0 } else { 1.0 };
        let fs = rate * over;
        let forms = Forms::new(&m);
        let bodies = spread(&keys, |&k| Body::new(build(&m, &forms, k, 0.45 * rate), fs));
        let falls = bodies.iter().flat_map(|b| &b.object.modes).map(|m| m.fall);
        let slowest = falls.fold(f64::MAX, f64::min);
        let mut p = Player {
            slowest,
            bend: 0.0,
            low: m.keys.0,
            m,
            rate: rate as f32,
            bodies,
            hall: Conv::new(&room(rate)),
            still: [0.0; 2],
            spin: 0.0,
            turn: 0,
            extra: 1.0,
            room: 1.0,
            level: true,
            range: None,
        };
        p.reset();
        p
    }
    #[cfg(test)]
    pub fn keys(&self) -> Vec<u8> {
        (self.m.keys.0..=self.m.keys.1).collect()
    }
    pub fn reset(&mut self) {
        self.bodies.iter_mut().for_each(Body::clear);
        self.hall.reset();
        (self.spin, self.turn, self.still) = (0.0, 0, [0.0; 2]);
    }
    pub fn on(&mut self, key: u8, force: f32) {
        if key < self.m.keys.0 || key > self.m.keys.1 {
            return;
        }
        self.turn = self.turn.wrapping_add(1);
        let own = usize::from(key - self.low);
        let others = || {
            let on = |(i, b): &(usize, &Body)| *i != own && b.on && b.left == 0;
            self.bodies.iter().enumerate().filter(on)
        };
        if others().count() >= usize::from(self.m.most) {
            let oldest = others().max_by(|a, b| a.1.age.total_cmp(&b.1.age));
            if let Some(i) = oldest.map(|b| b.0) {
                self.bodies[i].left = (0.05 * self.rate) as u32;
            }
        }
        let u = force.clamp(0.02, 1.0);
        let b = &mut self.bodies[usize::from(key - self.low)];
        let octave =
            (f32::from(key) - 0.5 * (f32::from(self.m.keys.0) + f32::from(self.m.keys.1))) / 12.0;
        let mut hit = self.m.hit;
        hit.hard *= self.m.lean.powf(octave);
        hit.mass *= self.m.lean.powf(-0.3 * octave);
        // 面のすぐ手前から、決まった速さで当てる
        let y: f32 = b
            .now
            .iter()
            .zip(&b.push)
            .zip(&b.sink)
            .map(|((n, p), s)| (0..LANES).map(|i| p[i] * n[1][i] * s[i]).sum::<f32>())
            .sum();
        // 強さは、叩く速さだけで変える。音の方を大きくすると、まだ鳴っている前の音まで変わってしまう
        let (even, range) = if self.level {
            level(self.m.name, key)
        } else {
            (0.0, 0.0)
        };
        let range = self.range.unwrap_or(range);
        let range = if range > 0.0 {
            range
        } else {
            hit.speed.1 / hit.speed.0
        };
        let speed = hit.speed.0 * (hit.speed.1 / hit.speed.0).powf(0.6) * range.powf(u - 0.6);
        b.hit = Some((hit, y, speed, 0.0));
        b.awake = b.now.len();
        b.gain = 10.0f32.powf(even / 20.0);
        (b.on, b.held, b.fade, b.age) = (true, true, 1.0, 0.0);
        b.left = 0;
        b.power = b.power.max(1.0e-9);
    }
    pub fn off(&mut self, key: u8) {
        if key < self.m.keys.0 || key > self.m.keys.1 {
            return;
        }
        let b = &mut self.bodies[usize::from(key - self.low)];
        b.held = false;
    }
    /// key の音を、すぐに止める
    pub fn cut(&mut self, key: u8) {
        if let Some(i) = key.checked_sub(self.low)
            && let Some(b) = self.bodies.get_mut(usize::from(i))
        {
            b.clear();
        }
    }
    /// 部屋の響きを消す
    pub fn dry(&mut self) {
        self.hall.reset();
    }
    /// 打った物が、まだ鳴っているか
    pub fn busy(&self) -> bool {
        self.bodies.iter().any(|b| b.on)
    }
    /// いちばん長く残る揺れの減り方 1/s
    pub fn slowest(&self) -> f64 {
        self.slowest
    }
    pub fn next(&mut self, n: usize, out: &mut [[f32; 32]; 2]) {
        let over = if self.m.twice { 2 } else { 1 };
        let dt = 1.0 / (self.rate * over as f32);
        let mut dry = [[0.0f32; 32]; 2];
        let (speed, deep) = self.m.tremolo;
        let (from, turn) = (self.spin, f64::from(speed / self.rate));
        let extra = self.extra.clamp(0.05, 2.0);
        let slow = TAU * 12.0 / self.rate;
        let high = (self.bend / 12.0).exp2();
        for b in self.bodies.iter_mut().filter(|b| b.on) {
            b.high = high;
            if b.extra != extra {
                b.ring(extra);
            }
            if b.left > 0 {
                b.fade = (-6.9 / (0.025 * self.rate * over as f32)).exp();
            } else if !b.held && self.m.stop > 0.0 {
                b.fade = (-6.9 / (self.m.stop * 0.001 * self.rate * over as f32)).exp();
            }
            for i in 0..n {
                let t = (from + turn * i as f64).fract() as f32;
                let tremolo = 1.0 - deep * (0.5 - 0.5 * (TAU * t).cos());
                let (mut l, mut r) = (0.0, 0.0);
                for _ in 0..over {
                    let [a, c] = b.step(dt, tremolo);
                    l += a;
                    r += c;
                }
                let g = b.gain / over as f32;
                (dry[0][i], dry[1][i]) = (dry[0][i] + l * g, dry[1][i] + r * g);
                for (still, x) in b.still.iter_mut().zip([l * g, r * g]) {
                    *still += slow * (x - *still);
                    b.size += (x - *still).powi(2);
                }
                if b.left > 0 {
                    b.left -= 1;
                    if b.left == 0 {
                        b.clear(); // 120 dB 下がった
                        break;
                    }
                }
                // 聞こえないほど小さくなった揺れは 0 にする（とても小さい数の計算は遅い）。
                // 響き線はわずかな差を大きくするので、鳴り終わりの判定も、n によらない決まった時刻に行う
                b.tick = (b.tick + 1) % 32;
                if b.tick == 0 {
                    for now in b.now.iter_mut() {
                        for i in 0..LANES {
                            if now[0][i].abs() + now[1][i].abs() < 1.0e-14 {
                                (now[0][i], now[1][i]) = (0.0, 0.0);
                            }
                        }
                    }
                    b.rest(over as f32);
                    b.age += 32.0 / self.rate;
                    b.quiet = (b.quiet * (-0.032f32).exp()).max(b.size / 32.0);
                    b.size = 0.0;
                    b.power = b.power.max(b.quiet);
                    if b.age > 0.3 && b.quiet < 1.0e-10 * b.power {
                        b.clear();
                        break;
                    }
                }
            }
        }
        self.spin = (from + turn * n as f64).fract();
        // 残響の計算に、とても小さい数が残らないようにする（聞こえない −300 dB の音を足す）
        for (dry, still) in dry.iter_mut().zip(&mut self.still) {
            for x in dry[..n].iter_mut() {
                *still += slow * (*x - *still);
                *x += 1.0e-15 - *still;
            }
        }
        let mut wet = [[0.0; 32]; 2];
        self.hall.next(&dry, n, &mut wet);
        let gain = 0.085 * self.room * self.m.room;
        for i in 0..n {
            for c in 0..2 {
                out[c][i] = 0.7 * dry[c][i] + gain * wet[c][i];
            }
        }
    }
    /// いま叩く物が押している力 N
    pub fn force(&self, key: u8) -> f32 {
        self.bodies[usize::from(key - self.low)].force
    }
    /// 揺れと、ゆるい物と、板のゆがみが持つエネルギーの合計 J
    #[cfg(test)]
    pub fn energy(&self, key: u8) -> f64 {
        let b = &self.bodies[usize::from(key - self.low)];
        let sum = |x: &[[Lane; 2]]| {
            x.iter()
                .flatten()
                .flatten()
                .map(|x| 0.5 * f64::from(*x).powi(2))
                .sum::<f64>()
        };
        let moved = |f: &dyn Fn(usize, usize) -> f32| -> f64 {
            b.now
                .iter()
                .zip(&b.sink)
                .enumerate()
                .map(|(k, (now, sink))| {
                    (0..LANES)
                        .map(|i| f64::from(f(k, i) * now[1][i] * sink[i]))
                        .sum::<f64>()
                })
                .sum()
        };
        let dt = 1.0 / (self.rate * if self.m.twice { 2.0 } else { 1.0 });
        let mut loose = 0.0;
        for (j, (l, (x, v))) in b.object.loose.iter().zip(&b.near).enumerate() {
            // 力を決めたのは、ゆるい物が進む前。面と同じ時刻の位置に戻して測る
            let x = x - dt * v;
            let near = f64::from(x) - moved(&|k, i| b.touch[k][j][i]);
            let (gap, hard) = (f64::from(l.gap), f64::from(l.hard));
            let deep = (-gap - near).max(0.0) + if l.walls { (near - gap).max(0.0) } else { 0.0 };
            let rest = (-gap).max(0.0);
            loose += 0.5 * f64::from(l.mass * v * v + l.pull * x * x)
                + 0.5 * hard * (deep * deep - rest * rest)
                + hard * rest * near;
        }
        let (k, h) = b.object.twin;
        let see = |i: usize| f64::from(b.now[0][1][i] * b.sink[0][i]);
        let twin =
            0.5 * k * ((see(0).powi(2) + 2.0 * h * see(1)).powi(2) - (2.0 * h * see(1)).powi(2));
        if b.object.warp == 0.0 {
            // 速さは、最後の力を半分だけ戻して同じ時刻にそろえる
            let back: f64 = (b.now.iter().zip(&b.fix))
                .flat_map(|(now, fix)| now[0].iter().zip(fix))
                .map(|(v, f)| f64::from(0.5 * dt * f * (v - 0.25 * dt * f)))
                .sum();
            return sum(&b.now) - back + loose + twin;
        }
        // 力は刻みごとにまとめて加えるので、半分だけ戻した速さと、いまの傾きでのエネルギーを足す
        let lean: [f32; SLOPES] = std::array::from_fn(|p| moved(&|k, i| b.slope[k][p][i]) as f32);
        let pull = stretch(b.object.warp as f32, dt, &b.grip, &lean);
        let back: [f32; SLOPES] = std::array::from_fn(|a| {
            dt * dt * b.grip[a].iter().zip(&pull).map(|(g, f)| g * f).sum::<f32>()
        });
        let warp: f64 = (0..SLOPES / 2)
            .map(|p| {
                let (x, y) = (
                    f64::from(lean[2 * p] - back[2 * p]),
                    f64::from(lean[2 * p + 1] - back[2 * p + 1]),
                );
                0.5 * b.object.warp * (x * x + y * y).powi(2)
            })
            .sum::<f64>()
            + 0.5
                * pull
                    .iter()
                    .zip(&back)
                    .map(|(f, b)| f64::from(f * b))
                    .sum::<f64>();
        let moving: f64 = b
            .now
            .iter()
            .zip(&b.slope)
            .map(|(now, slope)| {
                (0..LANES)
                    .map(|i| {
                        let kick: f32 = slope.iter().zip(&pull).map(|(s, f)| s[i] * f).sum();
                        let v = f64::from(now[0][i] + 0.5 * dt * kick);
                        0.5 * (v * v + f64::from(now[1][i]).powi(2))
                    })
                    .sum::<f64>()
            })
            .sum();
        moving + loose + twin + warp
    }
    #[cfg(test)]
    pub fn sounds(&self, key: u8) -> bool {
        self.bodies[usize::from(key - self.low)].on
    }
    /// ばちを、触れないまま取り去る
    #[cfg(test)]
    pub fn lift(&mut self, key: u8) {
        self.bodies[usize::from(key - self.low)].hit = None;
    }
    #[cfg(test)]
    pub fn touching(&self, key: u8) -> bool {
        self.bodies[usize::from(key - self.low)].hit.is_some()
    }
    pub fn modes(&self, key: u8) -> &[Mode] {
        &self.bodies[usize::from(key - self.low)].object.modes
    }
}
