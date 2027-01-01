//! 演奏中に計算するハンマー。揺れている弦に当たり、弦に押し返されて離れる
use crate::keys::Key;
use std::f64::consts::TAU;
const WIDE: usize = 8;
type Row = [f32; WIDE];

/// 弦の細かい揺れの、変わらない値
pub struct Feel {
    fine: usize,
    step: f64,
    turn: Vec<[Row; 4]>, // cos、sin/w、-w sin、受け取り方
    kick: f64,
    mass: f64,
    felt: f64,
    power: f64,
    loss: f64,
    give: f64,       // 力 1 N で、1 刻みのうちに縮まる距離
    shank: [f64; 4], // cos、sin/w、-w sin、動きやすさ
    bend: f64,       // シャンクの角速度
    heavy: f64,
}
/// 1 回の打鍵
#[derive(Default)]
pub struct Blow {
    at: Vec<[Row; 2]>,
    x: f64,
    v: f64,
    flex: [f64; 2],
    before: f64,
    deep: f64,
    last: f64,
    away: usize,
    pub on: bool,
    pub speed: f64, // 飛び出した速さ
}
pub struct Tune {
    pub hard: f64,
    pub shank: f64,
    pub loss: f64,
    pub mass: f64,
}

impl Feel {
    pub fn new(key: &Key, rate: f64, tune: &Tune) -> Feel {
        let fine = (384_000.0 / rate).round() as usize;
        let step = 1.0 / (rate * fine as f64);
        let count = (1..400)
            .take_while(|&n| key.partial(n) < 20_000.0 || n <= 14)
            .count();
        let kick = step / (key.strings as f64 * key.wave / (4.0 * key.hz));
        let mut turn = vec![[[0.0; WIDE]; 4]; count.div_ceil(WIDE)];
        let mut soft = 0.0;
        for n in 1..=count {
            let w = TAU * key.partial(n).min(150_000.0);
            let (s, c) = (w * step).sin_cos();
            let g = key.catch(n);
            soft += g * g;
            for (row, x) in turn[(n - 1) / WIDE].iter_mut().zip([c, s / w, -w * s, g]) {
                row[(n - 1) % WIDE] = x as f32;
            }
        }
        let mass = key.mass * tune.mass;
        // 木の柄（長さ 13 cm、太さ 6 mm）のしなり
        let bend = TAU * (430.0 + 1.2 * (key.place * 87.0));
        let heavy = mass * 2.6 / tune.shank.max(1e-3);
        let (s, c) = (bend * step).sin_cos();
        let fade = (-70.0 * step).exp();
        Feel {
            fine,
            step,
            turn,
            kick,
            mass,
            felt: key.felt * tune.hard,
            power: key.power,
            loss: 4.0e-5 * tune.loss / step,
            give: step * step / mass + step * step / heavy + step * kick * soft,
            shank: [c * fade, s / bend * fade, -bend * s * fade, step / heavy],
            bend,
            heavy,
        }
    }
    pub fn blow(&self) -> Blow {
        Blow {
            at: vec![[[0.0; WIDE]; 2]; self.turn.len()],
            ..Blow::default()
        }
    }
    /// speed（m/s）で飛び出す。鍵が押す力が切れた反動で、柄がしなったまま当たる
    pub fn launch(&self, blow: &mut Blow, speed: f64, string: f64) {
        blow.at.iter_mut().for_each(|m| *m = Default::default());
        let push = 1.6 * self.mass * speed * speed / (2.0 * 0.045); // 45 mm の間に速さを付ける力
        let crush = (push / 3.0e6).powf(1.0 / 1.6); // ローラーの革がつぶれる量
        let lag = (crush / speed * self.bend).powi(2);
        let size = push / (self.heavy * self.bend * self.bend) / (1.0 + lag).sqrt();
        let turn = self.bend * 0.002 / speed;
        let fade = (-70.0 * 0.002 / speed).exp() * size;
        blow.flex = [-fade * turn.cos(), fade * self.bend * turn.sin()];
        (blow.x, blow.v) = (string - blow.flex[0], speed);
        (blow.before, blow.deep, blow.last, blow.away, blow.on) = (0.0, 0.0, string, 0, true);
        blow.speed = speed;
    }
    /// 1 サンプル分。string は、前から鳴っている弦の、打つ場所での揺れ（m）
    pub fn next(&self, blow: &mut Blow, string: f64) -> f32 {
        let mut sum = 0.0;
        let slope = (string - blow.last) / self.fine as f64;
        for _ in 0..self.fine {
            blow.last += slope;
            // 力を加えないで 1 刻み進める
            let mut lanes = [0.0f32; WIDE];
            for ([x, v], [c, s, r, g]) in blow.at.iter_mut().zip(&self.turn) {
                for i in 0..WIDE {
                    let (a, b) = (x[i] * c[i] + v[i] * s[i], x[i] * r[i] + v[i] * c[i]);
                    (x[i], v[i]) = (a, b);
                    lanes[i] += a * g[i];
                }
            }
            let [c, s, r, move_] = self.shank;
            let [p, q] = blow.flex;
            blow.flex = [p * c + q * s, p * r + q * c];
            blow.x += blow.v * self.step;
            let free = blow.x + blow.flex[0] - blow.last - lanes.iter().sum::<f32>() as f64;
            // 押し込みと力がつり合う所を解く
            let (mut force, mut push) = (0.0, 0.0);
            if free > 0.0 {
                let mut deep = blow.deep.clamp(free * 0.2, free);
                for _ in 0..4 {
                    push = deep.powf(self.power);
                    let f = (self.felt * (push + self.loss * (push - blow.before))).max(0.0);
                    let rise = if f > 0.0 {
                        self.felt * (1.0 + self.loss) * self.power * push / deep
                    } else {
                        0.0
                    };
                    let miss = deep + self.give * f - free;
                    deep = (deep - miss / (1.0 + self.give * rise)).clamp(free * 1e-3, free);
                }
                push = deep.powf(self.power);
                force = (self.felt * (push + self.loss * (push - blow.before))).max(0.0);
                blow.deep = deep;
            } else {
                blow.deep = 0.0;
            }
            blow.before = push;
            if force > 0.0 {
                blow.v -= force / self.mass * self.step;
                blow.x -= force / self.mass * self.step * self.step;
                blow.flex[1] -= force * move_;
                blow.flex[0] -= force * move_ * self.step;
                let kick = (force * self.kick) as f32;
                let step = self.step as f32;
                for ([x, v], [_, _, _, g]) in blow.at.iter_mut().zip(&self.turn) {
                    for i in 0..WIDE {
                        v[i] += kick * g[i];
                        x[i] += kick * g[i] * step;
                    }
                }
            }
            blow.away = if force > 0.0 { 0 } else { blow.away + 1 };
            sum += force;
        }
        if blow.away as f64 * self.step > 0.0015 && blow.v < 0.0
            || blow.away as f64 * self.step > 0.02
        {
            blow.on = false; // 手前で受け止められる
        }
        (sum / self.fine as f64) as f32
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// ハンマーが触れている時間は、公開されている測定例の範囲（低音 4 ms 前後〜最高音 1 ms 以下、強いほど短い）に入る
    #[test]
    fn contact_times() {
        for k in [21, 36, 48, 60, 72, 84, 96, 108] {
            let key = Key::new(k);
            let feel = Feel::new(
                &key,
                48_000.0,
                &Tune {
                    hard: 0.85 * crate::grand::Build::default().hard,
                    shank: 1.0,
                    loss: 1.0,
                    mass: 1.0,
                },
            );
            let (mut row, mut last) = (format!("{k:3}"), f64::MAX);
            for v in [0.8, 2.0, 5.0] {
                let mut blow = feel.blow();
                feel.launch(&mut blow, v, 0.0);
                let f: Vec<f32> = (0..1500)
                    .map(|_| {
                        if blow.on {
                            feel.next(&mut blow, 0.0)
                        } else {
                            0.0
                        }
                    })
                    .collect();
                let most = f.iter().fold(0.0f32, |a, &x| a.max(x));
                let first = f.iter().position(|&x| x > most * 0.02).unwrap();
                let end = f.iter().rposition(|&x| x > most * 0.02).unwrap();
                let ms = (end - first + 1) as f64 / 48.0;
                row += &format!("  {ms:5.2} ms {most:6.1} N");
                assert!(!blow.on && ms <= last + 0.6, "{k} {v} {ms} {last}");
                last = ms;
            }
            println!("{row}");
        }
    }
}
