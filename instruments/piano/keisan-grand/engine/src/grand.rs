//! 演奏中の計算。メモリの確保はしない
use crate::conv::{Conv, HEAD};
use crate::design::{Board, Group, LANES, ZONES, room, strings};
use crate::hammer::{FAST, LEVELS, SLOW, press};
use crate::keys::{KEYS, Key, LOW, VOICING, along};
use std::f64::consts::TAU;

const CHECK: usize = 512; // 聞こえなくなった振動を止める間隔
const QUIET: f32 = 3.0e-5; // これより小さい力（N）は止める

/// 低い弦が大きく揺れたときに出る、縦の振動
#[derive(Clone, Copy, Default)]
struct Growl {
    turn: [[f32; 2]; 2],
    now: [[f32; 2]; 2],
    mean: f32,
    size: f32,
    limit: f32, // 揺れの 2 乗は、これの逆数で頭打ちになる
}

/// 進んでいるハンマーの力
#[derive(Clone, Copy)]
struct Strike {
    at: usize,
    until: usize,
    pick: (usize, f32),
    speed: f32,
}
impl Strike {
    fn on(&self) -> bool {
        self.at < self.until
    }
}
const NONE: Strike = Strike {
    at: 0,
    until: 0,
    pick: (0, 0.0),
    speed: 0.0,
};

struct Course {
    struck: Vec<Group>,
    before: Vec<Group>, // 打ち直す前から鳴っていた分。ハンマーが触れている間に keep 倍まで減らし、そのあと struck に戻す
    keep: f32,
    fade: f32,     // before の、1 サンプルごとの倍率
    fading: usize, // 減らし終わるまでのサンプル数
    mixed: bool,   // before に音が残っている
    moved: Vec<Group>,
    pulses: Vec<Vec<f32>>, // 強さの段ごとの、ハンマーの力
    zone: usize,
    share: f32, // 次の場所へ分ける割合
    level: f32,
    damped: bool,
    knock: f32,
    growl: Growl,
    // 演奏中に変わるもの
    held: bool,
    strikes: [Strike; 4], // ハンマーが触れている打鍵。ふつうは 1 つ
    ringing: bool,
    moving: bool,
    thump: [f32; 3], // 鍵が底に当たる音：残り、フィルターの記憶 2 つ
    felt: [f32; 2],
    dice: u32,
    out: [f32; 32],
}

#[derive(Default)]
pub struct Grand {
    rate: f32,
    courses: Vec<Course>,
    body: Option<Conv>,
    hall: Option<Conv>,
    lift: f32, // ペダルで上がったダンパーの高さ 0〜1
    count: usize,
    awake: bool, // どれかの弦が、打たれて鳴っている
    pub room: f32,
    pub resonance: f32,
    #[cfg(test)]
    raw: f32, // 出力を抑える前の、いちばん大きい値
}

fn run(groups: &mut [Group], x: &[f32], grip: f32, fade: f32, y: &mut [f32]) {
    let n = x.len().min(y.len()).min(32);
    let mut lanes = [[0.0f32; LANES]; 32];
    for group in groups.iter_mut().filter(|group| group.alive) {
        let (mut c, mut s) = (group.turn[0], group.turn[1]);
        if grip > 0.0 || fade < 1.0 {
            for i in 0..LANES {
                let fade = (1.0 - group.damp[i] * grip).max(0.0) * fade;
                c[i] *= fade;
                s[i] *= fade;
            }
        }
        let [mut re, mut im] = group.now;
        let [gr, gi] = group.gain;
        for (x, lanes) in x[..n].iter().zip(&mut lanes) {
            for i in 0..LANES {
                let (a, b) = (re[i] * c[i] - im[i] * s[i] + x, re[i] * s[i] + im[i] * c[i]);
                (re[i], im[i]) = (a, b);
                lanes[i] += a * gr[i] + b * gi[i];
            }
        }
        group.now = [re, im];
    }
    for (y, lanes) in y[..n].iter_mut().zip(&lanes) {
        *y += lanes.iter().sum::<f32>();
    }
}
/// 聞こえなくなったまとまりを止める。1 つでも残っていれば true
fn sweep(groups: &mut [Group]) -> bool {
    let mut any = false;
    for group in groups.iter_mut().filter(|group| group.alive) {
        let mut most = 0.0f32;
        for i in 0..LANES {
            let size = (group.now[0][i].abs() + group.now[1][i].abs())
                * (group.gain[0][i].abs() + group.gain[1][i].abs());
            most = most.max(size);
        }
        if most < QUIET {
            group.alive = false;
            group.now = Default::default();
        } else {
            any = true;
        }
    }
    any
}

/// 縦の振動の高さ（基音の何倍か）。横の部分音 2 つの和から、いちばん離れた所を選ぶ
fn apart(key: &Key) -> f64 {
    let heat = |ratio: f64| -> f64 {
        let one = |hz: f64, loss: f64| -> f64 {
            let wide = loss / TAU;
            (1..=16)
                .flat_map(|a| (a..=24).map(move |b| (a, b)))
                .map(|(a, b)| {
                    let size = key.catch(a) * key.catch(b) / (a * b) as f64;
                    let gap = key.partial(a) + key.partial(b) - hz;
                    size * size / (gap * gap + wide * wide)
                })
                .sum()
        };
        one(key.hz * ratio, 12.0) + 0.25 * one(key.hz * ratio * 2.02, 26.0)
    };
    (0..=90)
        .map(|i| 14.6 + 0.02 * i as f64)
        .min_by(|&a, &b| heat(a).total_cmp(&heat(b)))
        .unwrap_or(15.2)
}
/// 0.9 までは何もしない。それを超えた分だけなめらかに抑え、1 を超えない
fn guard(x: f32) -> f32 {
    let over = x.abs() - 0.9;
    if over <= 0.0 {
        x
    } else {
        (0.9 + 0.1 * (over / 0.1).tanh()).copysign(x)
    }
}

/// 打ち直したときに残る振動の割合。動いている弦をハンマーが打つ計算で、同じ鍵の連打が何倍まで積み上がるかに合わせた
const KEEP: &[(f64, f64)] = &[
    (21.0, 0.75),
    (45.0, 0.75),
    (57.0, 0.65),
    (69.0, 0.5),
    (108.0, 0.4),
];
impl Course {
    /// 減らし終わった before を、struck に戻す
    fn mix(&mut self) {
        for (group, before) in self.struck.iter_mut().zip(&mut self.before) {
            for (now, before) in group
                .now
                .iter_mut()
                .flatten()
                .zip(before.now.iter().flatten())
            {
                *now += before;
            }
            group.alive |= before.alive;
            before.now = Default::default();
            before.alive = false;
        }
        self.mixed = false;
    }
    fn stop(&mut self) {
        for group in self
            .struck
            .iter_mut()
            .chain(&mut self.before)
            .chain(&mut self.moved)
        {
            group.now = Default::default();
            group.alive = false;
        }
        (self.held, self.ringing, self.moving, self.mixed) = (false, false, false, false);
        (self.strikes, self.fading) = ([NONE; 4], 0);
        (self.thump, self.felt, self.growl.now, self.growl.mean) =
            ([0.0; 3], [0.0; 2], Default::default(), 0.0);
    }
}

impl Grand {
    pub fn latency(&self) -> usize {
        HEAD
    }
    pub fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
        let board = Board::new();
        self.body = Some(Conv::new(&board.sounds(rate)));
        self.hall = Some(Conv::new(&room(rate)));
        let make = |i: usize| {
            let key = Key::new(LOW + i);
            let (struck, moved) = strings(LOW + i, &key, &board, rate);
            let pulses = (0..LEVELS)
                .map(|level| press(&key, crate::hammer::speed(level), rate))
                .collect();
            let spot = key.place * (ZONES - 1) as f64;
            let zone = (spot as usize).min(ZONES - 2);
            // 縦の振動は、横の基音のおよそ 15 倍の高さにある。横の部分音の和と重なると、その鍵だけ吠えるので避ける
            let along_hz = key.hz * apart(&key);
            let turn = |hz: f64, loss: f64| {
                let (s, c) = (TAU * hz / rate).sin_cos();
                let f = (-loss / rate).exp();
                [(c * f) as f32, (s * f) as f32]
            };
            let k = (LOW + i) as f64;
            Course {
                before: struck.clone(),
                keep: along(KEEP, k) as f32,
                fade: 1.0,
                fading: 0,
                mixed: false,
                struck,
                moved,
                pulses,
                zone,
                share: (spot - zone as f64) as f32,
                level: 10.0_f32.powf(VOICING[i] / 20.0),
                damped: key.damped,
                knock: along(
                    &[(21.0, 0.05), (60.0, 0.06), (84.0, 0.08), (108.0, 0.09)],
                    k,
                ) as f32,
                growl: Growl {
                    turn: [
                        turn(along_hz.min(6000.0), 12.0),
                        turn((along_hz * 2.02).min(9000.0), 26.0),
                    ],
                    size: (along(&[(21.0, 1.0), (45.0, 0.8), (62.0, 0.0)], k) * 0.0008 * 48_000.0
                        / rate
                        * along_hz
                        / 700.0) as f32,
                    limit: 1.0e-4,
                    ..Growl::default()
                },
                held: false,
                strikes: [NONE; 4],
                ringing: false,
                moving: false,
                thump: [0.0; 3],
                felt: [0.0; 2],
                dice: 1,
                out: [0.0; 32],
            }
        };
        self.courses = (0..KEYS).map(make).collect();
        self.reset();
    }
    pub fn reset(&mut self) {
        for (i, course) in self.courses.iter_mut().enumerate() {
            course.stop();
            course.dice = 0x1234_5678 ^ (i as u32 * 7919 + 1);
        }
        self.body
            .iter_mut()
            .chain(&mut self.hall)
            .for_each(Conv::reset);
        self.lift = 0.0;
        self.count = 0;
        self.awake = false;
    }
    /// force は 0〜1。touch は、弱い音から強い音までの広がり方（1 が標準）
    pub fn note_on(&mut self, key: u8, force: f32, touch: f32) {
        let Some(course) = usize::from(key)
            .checked_sub(LOW)
            .and_then(|i| self.courses.get_mut(i))
        else {
            return;
        };
        let speed = 0.42 * (5.6f32 / 0.42).powf(force.clamp(0.0, 1.0).powf(touch));
        let at = (speed / SLOW as f32).ln() / ((FAST / SLOW) as f32).ln() * (LEVELS - 1) as f32;
        let level = (at as usize).min(LEVELS - 2);
        course.held = true;
        // 同じ鍵が、ハンマーが離れる前にもう一度来たら、大きいほうの力を使う。始まった力は途中で切らない
        let most = course.strikes.iter().filter(|strike| strike.on());
        if most.fold(0.0f32, |most, strike| most.max(strike.speed)) >= speed {
            return;
        }
        let overlap = course.strikes.iter().any(Strike::on);
        let Some(free) = course.strikes.iter_mut().find(|strike| !strike.on()) else {
            return;
        };
        let until = course.pulses[level]
            .len()
            .max(course.pulses[level + 1].len());
        *free = Strike {
            at: 0,
            until,
            pick: (level, at - level as f32),
            speed,
        };
        if course.ringing && !overlap && until > 0 {
            if course.mixed {
                course.mix();
            }
            for (group, before) in course.struck.iter_mut().zip(&mut course.before) {
                (before.now, before.alive) = (group.now, group.alive);
                group.now = Default::default();
            }
            (course.mixed, course.fading) = (true, until);
            course.fade = course.keep.powf(1.0 / until as f32);
        }
        course.thump[0] = speed;
        course.ringing = true;
        self.awake = true;
        course
            .struck
            .iter_mut()
            .for_each(|group| group.alive = true);
    }
    pub fn note_off(&mut self, key: u8) {
        if let Some(course) = usize::from(key)
            .checked_sub(LOW)
            .and_then(|i| self.courses.get_mut(i))
        {
            if course.held && course.damped && self.lift < 0.9 {
                course.felt[0] = 1.0;
            }
            course.held = false;
        }
    }
    /// 音を止める。鍵を指定しなければ全部。響板と部屋の余韻は残る
    pub fn cut(&mut self, key: Option<u8>) {
        for (_, course) in (LOW..)
            .zip(&mut self.courses)
            .filter(|&(i, _)| key.is_none_or(|key| usize::from(key) == i))
        {
            course.stop();
        }
    }
    /// ペダルの深さ 0〜1
    pub fn pedal(&mut self, depth: f32) {
        let x = ((depth - 0.25) / 0.45).clamp(0.0, 1.0);
        self.lift = x * x * (3.0 - 2.0 * x);
    }
    /// 32 サンプルまで
    pub fn next(&mut self, n: usize, out: &mut [[f32; 32]; 2]) {
        let mut at = 0;
        while at < n {
            let part = (n - at).min(CHECK - self.count % CHECK);
            let mut y = [[0.0; 32]; 2];
            self.part(part, &mut y);
            for c in 0..2 {
                out[c][at..at + part].copy_from_slice(&y[c][..part]);
            }
            at += part;
            self.count += part;
            if self.count.is_multiple_of(CHECK) {
                // 聞こえなくなったものを止めるのは、ここだけ。区切り方で時刻が変わらないように、数えたサンプルで決める
                for course in &mut self.courses {
                    if course.thump[0] < 1.0e-4 {
                        course.thump = [0.0; 3];
                    }
                    if course.felt[0] < 1.0e-4 {
                        course.felt = [0.0; 2];
                    }
                    if course.mixed && course.fading == 0 {
                        course.mix();
                    }
                    if course.ringing && !course.strikes.iter().any(Strike::on) {
                        course.ringing = sweep(&mut course.struck);
                    }
                    if course.moving {
                        course.moving = sweep(&mut course.moved);
                    }
                }
                self.awake = self.courses.iter().any(|course| course.ringing);
            }
        }
    }
    fn part(&mut self, n: usize, out: &mut [[f32; 32]; 2]) {
        let (Some(body), Some(hall)) = (&mut self.body, &mut self.hall) else {
            return;
        };
        let mut bus = [[0.0f32; 32]; ZONES];
        let mut all = [0.0f32; 32];
        let loose = (1.0 - self.lift) * (1.0 - self.lift);
        let thump_fade = (-1.0 / (0.006 * self.rate)).exp();
        let felt_fade = (-1.0 / (0.022 * self.rate)).exp();
        // 雑音の濃さを、サンプルレートによらず同じにする
        let hiss = (self.rate / 48_000.0).sqrt();
        let slow = 96.0 / self.rate;
        let soft = (TAU as f32 * 420.0 / self.rate).min(1.0);
        for course in &mut self.courses {
            if !(course.ringing || course.felt[0] > 0.0) {
                continue;
            }
            let mut force = [0.0f32; 32];
            let mut extra = [0.0f32; 32];
            for strike in course.strikes.iter_mut().filter(|strike| strike.on()) {
                let (level, mix) = strike.pick;
                let (a, b) = (&course.pulses[level], &course.pulses[level + 1]);
                for i in 0..n {
                    let t = strike.at + i;
                    let push = a.get(t).map_or(0.0, |x| x * (1.0 - mix))
                        + b.get(t).map_or(0.0, |x| x * mix);
                    force[i] = force[i].max(push);
                }
                strike.at += n;
            }
            for i in 0..n {
                extra[i] = force[i] * course.knock / course.level;
            }
            let grip = if course.held { 0.0 } else { loose };
            course.out = [0.0; 32];
            run(
                &mut course.struck,
                &force[..n],
                grip,
                1.0,
                &mut course.out[..n],
            );
            if course.mixed {
                let (still, m) = ([0.0; 32], course.fading.min(n));
                run(
                    &mut course.before,
                    &still[..m],
                    grip,
                    course.fade,
                    &mut course.out[..m],
                );
                run(
                    &mut course.before,
                    &still[m..n],
                    grip,
                    1.0,
                    &mut course.out[m..n],
                );
                course.fading -= m;
            }
            // 弦の張りは揺れの 2 乗で変わり、縦の振動を起こす
            if course.growl.size > 0.0 {
                let g = &mut course.growl;
                for i in 0..n {
                    let x = course.out[i] * course.out[i];
                    let x = x / (1.0 + x * g.limit);
                    g.mean += slow * (x - g.mean);
                    let x = (x - g.mean) * g.size;
                    for (turn, now) in g.turn.iter().zip(&mut g.now) {
                        *now = [
                            now[0] * turn[0] - now[1] * turn[1] + x,
                            now[0] * turn[1] + now[1] * turn[0],
                        ];
                    }
                    extra[i] += g.now[0][1] + 0.5 * g.now[1][1];
                }
            }
            // 鍵の底と、ダンパーのフェルトの音
            if course.thump[0] > 0.0 || course.felt[0] > 0.0 {
                for extra in &mut extra[..n] {
                    course.dice = course
                        .dice
                        .wrapping_mul(1_664_525)
                        .wrapping_add(1_013_904_223);
                    let noise = course.dice as i32 as f32 / 2_147_483_648.0 * hiss;
                    course.thump[0] *= thump_fade;
                    course.felt[0] *= felt_fade;
                    // 木とフェルトの鈍い音。高い音は 2 段で落とす
                    course.thump[1] += soft * (noise * course.thump[0] * 4.0 - course.thump[1]);
                    course.thump[2] += soft * (course.thump[1] - course.thump[2]);
                    course.felt[1] += 0.6 * soft * (noise * course.felt[0] * 0.10 - course.felt[1]);
                    *extra += (course.thump[2] + course.felt[1]) / course.level; // 鍵の底の音は、鍵ごとの補正を受けない
                }
            }
            for i in 0..n {
                all[i] += course.out[i];
                let x = (course.out[i] + extra[i]) * course.level;
                bus[course.zone][i] += x * (1.0 - course.share);
                bus[course.zone + 1][i] += x * course.share;
            }
        }
        // 駒の揺れが、ダンパーの上がっている弦を鳴らす
        // 量を 0 にしても、鳴っている分は計算を続けて自然に消す
        if self.resonance > 0.0 || self.courses.iter().any(|course| course.moving) {
            let awake = self.awake;
            for course in &mut self.courses {
                let grip = if course.held || !course.damped {
                    0.0
                } else {
                    loose
                };
                if !course.moving && (grip > 0.6 || !awake || self.resonance <= 0.0) {
                    continue;
                }
                if !course.moving {
                    course.moving = true;
                    course.moved.iter_mut().for_each(|group| group.alive = true);
                }
                let mut x = all;
                if course.ringing {
                    x.iter_mut().zip(&course.out).for_each(|(x, own)| *x -= own);
                }
                let mut y = [0.0f32; 32];
                run(&mut course.moved, &x[..n], grip, 1.0, &mut y[..n]);
                for i in 0..n {
                    let y = y[i] * self.resonance;
                    bus[course.zone][i] += y * (1.0 - course.share);
                    bus[course.zone + 1][i] += y * course.share;
                }
            }
        }
        let mut dry = [[0.0f32; 32]; 2];
        body.next(&bus, n, &mut dry);
        let mut wet = [[0.0f32; 32]; 2];
        hall.next(&dry, n, &mut wet);
        for c in 0..2 {
            for i in 0..n {
                let x = (dry[c][i] + wet[c][i] * self.room) * LEVEL;
                #[cfg(test)]
                {
                    self.raw = self.raw.max(x.abs());
                }
                out[c][i] = guard(x);
            }
        }
    }
}
const LEVEL: f32 = 0.00135;

#[cfg(test)]
mod tests {
    use super::*;
    fn play(sizes: &[usize]) -> Vec<f32> {
        let mut grand = Grand {
            room: 1.0,
            resonance: 1.0,
            ..Grand::default()
        };
        grand.prepare(48_000.0);
        grand.pedal(1.0);
        [36u8, 60, 64, 67, 96]
            .iter()
            .for_each(|&key| grand.note_on(key, 0.8, 1.0));
        let (mut out, mut i) = (Vec::new(), 0);
        while out.len() < 24_000 {
            // 途中で離し、ペダルなしでもう一度弾く
            if out.len() == 12_000 {
                [36u8, 60, 64, 67, 96]
                    .iter()
                    .for_each(|&key| grand.note_off(key));
                grand.pedal(0.0);
                [48u8, 55, 60]
                    .iter()
                    .for_each(|&key| grand.note_on(key, 0.3, 1.0));
            }
            let stop = if out.len() < 12_000 { 12_000 } else { 24_000 };
            let n = sizes[i % sizes.len()].min(stop - out.len());
            let mut y = [[0.0; 32]; 2];
            grand.next(n, &mut y);
            out.extend_from_slice(&y[0][..n]);
            i += 1;
        }
        out
    }
    /// 区切り方で音が変わらない
    #[test]
    fn blocks_do_not_matter() {
        let a = play(&[32]);
        assert!(a.iter().any(|x| x.abs() > 0.004));
        for sizes in [&[7, 32, 1, 19][..], &[1], &[7]] {
            let most = a
                .iter()
                .zip(&play(sizes))
                .fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
            assert!(most < 1.0e-6, "{sizes:?} {most}");
        }
    }
    /// 弾いて、離すまで。打撃音とダンパーの雑音の乱数が、区切り方でずれない
    #[test]
    fn blocks_do_not_matter_for_noise() {
        let play = |size: usize| {
            let mut grand = Grand {
                room: 0.0,
                resonance: 1.0,
                ..Grand::default()
            };
            grand.prepare(48_000.0);
            let mut out = Vec::new();
            for (key, force) in [(100u8, 0.02), (45, 0.05), (69, 0.5), (57, 0.9)] {
                grand.note_on(key, force, 1.0);
                for _ in 0..(13_440 / size) {
                    let mut y = [[0.0; 32]; 2];
                    grand.next(size, &mut y);
                    out.extend_from_slice(&y[0][..size]);
                }
                grand.note_off(key);
            }
            out
        };
        let a = play(32);
        for size in [1, 7] {
            let most = a
                .iter()
                .zip(&play(size))
                .fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
            assert!(most < 1.0e-6, "{size} {most}");
        }
    }

    fn piano(rate: f64, room: f32, resonance: f32) -> Grand {
        let mut grand = Grand {
            room,
            resonance,
            ..Grand::default()
        };
        grand.prepare(rate);
        grand
    }
    fn take(grand: &mut Grand, count: usize) -> Vec<f32> {
        let mut out = Vec::new();
        for _ in 0..count.div_ceil(32) {
            let mut y = [[0.0; 32]; 2];
            grand.next(32, &mut y);
            out.extend_from_slice(&y[0]);
        }
        out
    }
    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()
    }
    /// 共鳴を 0 にしている間に消えた和音は、戻しても鳴らない
    #[test]
    fn resonance_does_not_freeze() {
        let mut grand = piano(48_000.0, 0.0, 1.0);
        grand.pedal(1.0);
        [48, 60]
            .iter()
            .for_each(|&key| grand.note_on(key, 0.8, 1.0));
        take(&mut grand, 24_000);
        grand.resonance = 0.0;
        [48, 60].iter().for_each(|&key| grand.note_off(key));
        grand.pedal(0.0);
        take(&mut grand, 48_000 * 12);
        grand.resonance = 1.0;
        let left = rms(&take(&mut grand, 9_600));
        assert!(left < 1.0e-5, "{left}");
    }
    /// どのサンプルレートでも壊れず、部屋と鍵の底の音量が変わらない
    #[test]
    fn rates() {
        let measure = |rate: f64| {
            let play = |key: u8| {
                let mut grand = piano(rate, 0.0, 0.0);
                grand.note_on(key, 0.6, 1.0);
                take(&mut grand, (rate * 0.8) as usize)
            };
            // 部屋は、4 つの向きと、100〜8000 Hz の 300 点での強さの平均で比べる
            let paths = room(rate);
            let hall: f64 = (0..300)
                .flat_map(|i| paths.iter().flatten().map(move |sound| (i, sound)))
                .map(|(i, sound)| {
                    let (sin, cos) = (TAU * (100.0 + 26.3 * i as f64) / rate).sin_cos();
                    let (mut re, mut im) = (0.0, 0.0);
                    for &x in sound.iter().rev() {
                        (re, im) = (re * cos - im * sin + f64::from(x), re * sin + im * cos);
                    }
                    re * re + im * im
                })
                .sum();
            // 最高音の 420 Hz より下は、鍵の底の音だけ。乱数なので、60 回の平均で比べる
            let (mut low, soft) = ([0.0f32; 2], 1.0 - (-TAU * 300.0 / rate).exp() as f32);
            let mut grand = piano(rate, 0.0, 0.0);
            let hits: Vec<f32> = (0..60)
                .flat_map(|_| {
                    grand.note_on(108, 0.6, 1.0);
                    take(&mut grand, (rate * 0.06) as usize)
                })
                .collect();
            let knock: Vec<f32> = hits
                .iter()
                .map(|x| {
                    low[0] += soft * (x - low[0]);
                    low[1] += soft * (low[0] - low[1]);
                    low[1]
                })
                .collect();
            [rms(&play(60)), hall.sqrt() as f32, rms(&knock)]
        };
        let base = measure(48_000.0);
        assert!(measure(22_050.0).iter().all(|x| x.is_finite() && *x > 0.0));
        let more = [44_100.0, 96_000.0, 192_000.0].map(|rate| (rate, measure(rate)));
        for (rate, now) in more {
            println!(
                "{rate} {:?}",
                [0, 1, 2].map(|i| 20.0 * (now[i] / base[i]).log10())
            );
        }
        for (rate, now) in more {
            for i in 0..3 {
                assert!(
                    (20.0 * (now[i] / base[i]).log10()).abs() < 1.5,
                    "{rate} {i} {now:?} {base:?}"
                );
            }
        }
    }
    /// 同じ鍵が、ハンマーが離れる前に弱く重なっても、強い音は消えない
    #[test]
    fn doubled_notes() {
        let play = |second: f32| {
            let mut grand = piano(48_000.0, 0.0, 0.0);
            grand.note_on(36, 0.8, 1.0);
            let mut y = [[0.0; 32]; 2];
            grand.next(16, &mut y);
            if second > 0.0 {
                grand.note_on(36, second, 1.0);
            }
            rms(&take(&mut grand, 24_000))
        };
        assert!(play(0.2) >= play(0.0) * 0.99 && play(1.0) > play(0.0));
        // 同時に来たら、順番によらず強いほうの音になる
        let both = |forces: &[f32]| {
            let mut grand = piano(48_000.0, 0.0, 0.0);
            forces
                .iter()
                .for_each(|&force| grand.note_on(36, force, 1.0));
            rms(&take(&mut grand, 24_000))
        };
        let one = both(&[0.8]);
        for forces in [&[0.8, 0.75][..], &[0.75, 0.8], &[0.5, 0.65, 0.8]] {
            assert!((both(forces) / one - 1.0).abs() < 0.05, "{forces:?}");
        }
    }
    /// 低音の最強打で、特定の鍵だけが飛び出さない。ペダルを踏んだ連打でも積み上がりすぎない
    #[test]
    fn hard_bass_and_repeats() {
        let mut grand = piano(48_000.0, 0.6, 1.0);
        let mut peaks = Vec::new();
        for key in 21..64 {
            grand.reset();
            grand.note_on(key, 1.0, 1.0);
            peaks.push(
                take(&mut grand, 24_000)
                    .iter()
                    .fold(0.0f32, |a, x| a.max(x.abs())),
            );
        }
        println!("{peaks:.3?}");
        for near in peaks.windows(5) {
            let mut near = near.to_vec();
            near.sort_by(f32::total_cmp);
            assert!(near[4] < near[2] * 2.0, "{near:?}");
        }
        // 抑える前の値で見る。強さ 0.8 では抑えず、最強の打鍵がそろって重なっても 2 倍を超えない
        for key in [24, 28, 33, 40, 57] {
            for gap in [4_800, 6_000, 7_200] {
                for (force, most) in [(0.8, 0.9), (1.0, 2.0)] {
                    grand.reset();
                    grand.pedal(1.0);
                    grand.raw = 0.0;
                    let mut out = 0.0f32;
                    for _ in 0..12 {
                        grand.note_on(key, force, 1.0);
                        out = take(&mut grand, gap)
                            .iter()
                            .fold(out, |a, x| a.max(x.abs()));
                    }
                    println!("{key} {gap} {force} {:.3}", grand.raw);
                    assert!(
                        grand.raw < most && out <= 1.0,
                        "{key} {gap} {force} {} {out}",
                        grand.raw
                    );
                }
            }
        }
    }
}
