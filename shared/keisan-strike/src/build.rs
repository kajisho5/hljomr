//! 寸法と材料から、鍵 1 つぶんの打楽器を組み立てる
use crate::engine::{Loose, Make, Object};
use crate::modes::{AIR, Beam, Bessel, C, Form, Mode, Plate, SLOPES, Shape, Skin, general};
use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

/// 膜の太鼓
#[derive(Clone, Copy)]
pub struct Drum {
    pub skin: Skin,
    pub main: usize,      // 高さを決める揺れの、周の数（釜は 1、ほかは 0）
    pub spot: f64,        // 叩く所。中心 0、縁 1
    pub grow: f64,        // 1 オクターブ上の鍵で、半径が何倍か
    pub under: f64,       // 裏の膜の重さ kg/m²。0 なら無し
    pub tune: f64,        // 裏の膜の高さの比（膜だけのとき）
    pub deep: f64,        // 胴の深さ m。0 なら裏が開いている
    pub leak: f64,        // 空気穴から抜ける速さ 1/s
    pub sides: f64,       // 空気を動かす面の数
    pub shine: f64,       // 空気へ逃げる音の割合（胴がないと、表と裏で打ち消す）
    pub loss: (f64, f64), // 皮の中の減り方：1/s、Hz あたり
    pub glide: f64,       // 皮の伸びにくさ E・厚さ N/m。強く叩くと張りが増え、高さが上がる
    pub finger: f64,      // 面に置いた指が、丸い揺れを抑える速さ 1/s
    pub mic: (f64, f64),  // 聴く所：面からの高さ、中心からのずれ m
    pub below: f64,       // 裏から聴く音の大きさ
    pub wires: bool,
    pub jingles: bool,
}
/// 木や金属の棒
#[derive(Clone, Copy)]
pub struct Bar {
    pub goal: f64,        // 2 番目の揺れの比。0 なら削らない
    pub long: (f64, f64), // 基準の鍵での長さ m、1 オクターブ上での倍率
    pub wide: f64,        // 幅 m
    pub base: u8,
    pub speed: f64, // √(E/ρ)
    pub heavy: f64, // kg/m³
    pub loss: (f64, f64),
    pub spot: f64,  // 叩く所。中央 0、端 0.5
    pub tube: f64,  // 共鳴管の強さ。0 なら無し
    pub twist: f64, // ねじれの揺れの強さ
}
#[derive(Clone, Copy)]
pub struct Cymbal {
    pub plate: Plate,
    pub spot: f64,
    pub grow: f64,
    pub base: u8,
    pub loss: (f64, f64),
    pub hold: f64, // 留め具・手・もう 1 枚が、低い揺れを抑える速さ 1/s
    pub warp: f64,
    pub pair: f32, // 2 枚を合わせるすき間 m。0 なら 1 枚、負なら押し付ける
    pub cup: f64,  // 中央のふくらみ（ベル）。強さ
    pub count: usize,
}
#[derive(Clone, Copy)]
pub enum Kind {
    Drum(Drum),
    Bar(Bar),
    /// 両端の開いた金属の管：外径、厚さ m、√(E/ρ)、重さ、減り方
    Bell {
        wide: f64,
        thick: f64,
        speed: f64,
        heavy: f64,
        loss: (f64, f64),
    },
    /// 曲げた鋼の棒：太さ m
    Triangle {
        thick: f64,
    },
    Cymbal(Cymbal),
    /// 高さを合わせた板（スチールパン・ハンドパン）：(比, 重さ kg, 1/s, 叩く所での動き)、胴の空気の高さ、音の広がる半径
    Notes {
        list: &'static [(f64, f64, f64, f64)],
        port: f64,
        wide: f64,
        near: f64,
        twin: f64,
    },
    /// 中をくりぬいた木：(比, 1/s, 動き)、重さ kg、空洞の高さの比
    Block {
        list: &'static [(f64, f64, f64)],
        mass: f64,
        hole: f64,
        wide: f64,
        clap: bool,
    },
    /// 電気ピアノ：細い鋼の棒と、上の重い棒
    Tine {
        thick: f64,
        gap: f32,
        off: f32,
    },
}

fn bessel() -> &'static Bessel {
    static B: OnceLock<Bessel> = OnceLock::new();
    B.get_or_init(|| Bessel::new(90, 130.0))
}
fn chance(x: u64) -> f64 {
    grand_engine::keys::chance(x)
}
const TURN: f64 = 0.5; // 左右の耳の開き
/// 当たる所の広さで、細かい揺れほど起こりにくくなる
fn blur(k: f64, size: f64) -> f64 {
    1.0 / (1.0 + (k * size / 2.2).powi(2)).powf(0.75)
}

/// 全部の鍵で使い回す、表と裏の膜の揺れの形
#[derive(Default)]
pub struct Forms {
    skin: Vec<Form>,
    under: Vec<Form>,
}
impl Forms {
    pub fn new(m: &Make) -> Forms {
        let Kind::Drum(d) = &m.kind else {
            return Forms::default();
        };
        let b = bessel();
        Forms {
            skin: d.skin.forms(b, 13, 9),
            under: if d.under > 0.0 {
                under(d, d.skin).forms(b, 9, 6)
            } else {
                Vec::new()
            },
        }
    }
}
/// 裏の膜。大きさは表と同じ
fn under(d: &Drum, skin: Skin) -> Skin {
    Skin {
        heavy: d.under,
        paste: (0.3, 1.0),
        ..skin
    }
}
pub fn build(m: &Make, forms: &Forms, key: u8, top: f64) -> Object {
    let hz = 440.0 * ((f64::from(key) - 69.0) / 12.0).exp2();
    let top = top.min(18_000.0);
    match m.kind {
        Kind::Drum(d) => drum(&d, m, forms, key, hz, top),
        Kind::Bar(b) => bar(&b, m, key, hz, top),
        Kind::Bell {
            wide,
            thick,
            speed,
            heavy,
            loss,
        } => bell((wide, thick, speed, heavy, loss), m, hz, top),
        Kind::Triangle { thick } => triangle(thick, m, hz, top),
        Kind::Cymbal(c) => cymbal(&c, m, key, top),
        Kind::Notes {
            list,
            port,
            wide,
            near,
            twin,
        } => notes(list, port, wide, near, twin, hz, top),
        Kind::Block {
            list,
            mass,
            hole,
            wide,
            clap,
        } => block((list, mass, hole, wide, clap), hz, top),
        Kind::Tine { thick, gap, off } => tine(thick, (gap, off), m, hz, top),
    }
}

fn drum(d: &Drum, make: &Make, forms: &Forms, key: u8, hz: f64, top: f64) -> Object {
    let base = f64::from(make.keys.0 + make.keys.1) / 2.0;
    let skin = Skin {
        wide: d.skin.wide * d.grow.powf((f64::from(key) - base) / 12.0),
        ..d.skin
    };
    let a = skin.wide;
    let volume = PI * a * a * d.deep;
    let spring = if d.deep > 0.0 {
        AIR * C * C / volume
    } else {
        0.0
    };
    let under = under(d, skin);
    // 裏の膜は、表との張りの比で決める
    let other = |tension: f64| tension * d.tune * d.tune * d.under / skin.heavy;
    // 丸い揺れは、中の空気を通して表と裏がつながる。つながった後の揺れ方を求める
    let joined = |round: &[(f64, f64)]| -> Vec<(f64, Vec<f64>)> {
        let n = round.len();
        let k: Vec<Vec<f64>> = (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| {
                        spring * round[i].1 * round[j].1
                            + if i == j { round[i].0.powi(2) } else { 0.0 }
                    })
                    .collect()
            })
            .collect();
        let one: Vec<Vec<f64>> = (0..n)
            .map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect())
            .collect();
        general(&k, &one)
            .into_iter()
            .map(|(x, v)| (x.sqrt(), v))
            .collect()
    };
    let pitch = |tension: f64| {
        let s = skin.shapes(
            forms.skin.iter().filter(|f| f.low(d.main + 1)),
            tension,
            d.sides,
            9.0e9,
        );
        if d.main > 0 {
            return s.iter().find(|s| s.m == d.main).unwrap().w / TAU;
        }
        let mut round: Vec<(f64, f64)> = s.iter().map(|s| (s.w, s.volume())).collect();
        if d.under > 0.0 {
            round.extend(
                under
                    .shapes(
                        forms.under.iter().filter(|f| f.low(1)),
                        other(tension),
                        d.sides,
                        9.0e9,
                    )
                    .iter()
                    .map(|s| (s.w, -s.volume())),
            );
        }
        joined(&round)[0].0 / TAU
    };
    let mut tension = (TAU * hz * a / 2.405).powi(2) * skin.heavy;
    for _ in 0..9 {
        tension *= (hz / pitch(tension)).powi(2).clamp(0.3, 3.0);
    }
    let fall = |s: &Shape| {
        let f = s.w / TAU;
        d.loss.0 + d.loss.1 * f + d.shine * s.air
    };
    let lines: Vec<f64> = (0..8).map(|j| (j as f64 - 3.5) / 3.5 * 0.7).collect(); // 響き線の触れる所（横の位置）
    let ring: Vec<f64> = (0..36)
        .map(|j| (TAU * (j as f64 + 0.5) / 36.0).cos())
        .collect();
    let mut modes = Vec::new();
    let mut round: Vec<(Mode, f64, f64)> = Vec::new(); // 丸い揺れ：つなぐ前の揺れ方、押しのける空気、空気へ逃げる速さ
    for s in skin.shapes(&forms.skin, tension, d.sides, top.min(12_000.0)) {
        let k = (s.w / TAU) / hz * 2.4 / a;
        let turn = 0.7 * chance(s.m as u64 * 31 + 5);
        // 面の伸び ½∫|∇u|²/面積 は、揺れのエネルギーを張りと面積で割ったもの。皮の硬さ E・厚さ を掛けると、増える張りになる
        let stretch = d.glide / (2.0 * tension * tension * PI * a * a);
        let mode = Mode {
            w: s.w,
            fall: fall(&s),
            push: s.at(d.spot * a) * blur(k, make.hit.size),
            out: s
                .heard(d.mic.0, d.mic.1, [TURN + turn, turn - TURN], &ring)
                .map(|x| x * d.shine.sqrt()),
            stretch,
            touch: if d.jingles {
                [if s.m < 4 { 0.25 * s.at(0.92 * a) } else { 0.0 }; 8]
            } else {
                [0.0; 8]
            },
            ..Mode::default()
        };
        if s.m == 0 {
            round.push((mode, s.volume(), d.shine * s.air));
            continue;
        }
        modes.push(mode);
        // 横に割れる揺れは、叩いた向きと直角の組もあり、皮のむらで少し高さが違う
        if s.w < TAU * 2500.0 {
            let last = *modes.last().unwrap();
            modes.push(Mode {
                w: s.w * (1.0 + 0.006 * (chance(s.m as u64 * 7 + key as u64) - 0.3)),
                push: last.push * 0.35,
                out: [last.out[1], last.out[0]],
                ..last
            });
        }
    }
    let mut loose = Vec::new();
    if d.under > 0.0 {
        for s in under.shapes(&forms.under, other(tension), d.sides, top.min(12_000.0)) {
            let touch = std::array::from_fn(|j| {
                if d.wires {
                    let x: f64 = lines[j];
                    // 響き線は、裏の膜を横切る。1 本おきに、中心と端寄りを見る
                    s.at(a * x.abs()) * if x < 0.0 && s.m % 2 == 1 { -1.0 } else { 1.0 }
                } else {
                    0.0
                }
            });
            let mode = Mode {
                w: s.w,
                fall: fall(&s),
                out: s
                    .heard(
                        d.mic.0 + if d.below > 1.0 { 0.0 } else { d.deep + 0.1 },
                        d.mic.1,
                        [TURN, -TURN],
                        &ring,
                    )
                    .map(|x| -d.below * x * d.shine.sqrt()),
                touch,
                ..Mode::default()
            };
            if s.m == 0 {
                round.push((mode, -s.volume(), d.shine * s.air));
            } else {
                modes.push(mode);
            }
        }
        if d.wires {
            loose = (0..8)
                .map(|j| Loose {
                    mass: 0.0022,
                    gap: -1.0e-8,
                    pull: 420.0 + 110.0 * j as f32,
                    hard: 2.0e6,
                    drag: 0.2,
                    walls: false,
                    sound: 0.0,
                })
                .collect();
        }
    }
    for (w, v) in joined(&round.iter().map(|r| (r.0.w, r.1)).collect::<Vec<_>>()) {
        let sum = |f: &dyn Fn(&(Mode, f64, f64)) -> f64| {
            round.iter().zip(&v).map(|(r, c)| c * f(r)).sum::<f64>()
        };
        let square = |f: &dyn Fn(&(Mode, f64, f64)) -> f64| {
            round.iter().zip(&v).map(|(r, c)| c * c * f(r)).sum::<f64>()
        };
        let net = sum(&|r| r.1);
        // 表と裏が同じ向きに動くと、押しのける空気が打ち消し合い、音は逃げにくい
        let even = if d.under > 0.0 {
            (net * net / square(&|r| r.1 * r.1).max(1.0e-30)).clamp(0.08, 2.0)
        } else {
            1.0
        };
        let leak = 0.5 * d.leak * spring * net * net / (w * w + d.leak * d.leak);
        modes.push(Mode {
            w,
            fall: d.finger + square(&|r| r.0.fall - r.2) + even * square(&|r| r.2) + leak,
            push: sum(&|r| r.0.push),
            out: [sum(&|r| r.0.out[0]), sum(&|r| r.0.out[1])],
            stretch: square(&|r| r.0.stretch),
            touch: std::array::from_fn(|j| sum(&|r| r.0.touch[j])),
            ..Mode::default()
        });
    }
    if d.jingles {
        // 鈴：枠の穴の中で遊ぶ、小さな板。当たるたびに、板の高い揺れが鳴る
        for j in 0..8usize {
            for (i, ratio) in [1.0, 1.52, 2.31, 3.07, 4.2].iter().enumerate() {
                let w =
                    TAU * 2900.0 * ratio * (1.0 + 0.16 * (chance(j as u64 * 9 + i as u64) - 0.5));
                if w < top * TAU {
                    let mut touch = [0.0; 8];
                    touch[j] = 9.0;
                    let g = 4.0e-3 * (0.5 + chance(j as u64 * 5 + i as u64));
                    modes.push(Mode {
                        w,
                        fall: 14.0 + w * 2.5e-4,
                        touch,
                        out: [g, g * if (i + j) % 2 == 0 { 1.0 } else { -1.0 }],
                        ..Mode::default()
                    });
                }
            }
            loose.push(Loose {
                mass: 0.004,
                gap: 3.0e-4,
                pull: 12.0 + 3.0 * j as f32,
                hard: 4.0e5,
                drag: 0.25,
                walls: true,
                sound: 0.0,
            });
        }
        // 枠全体の動き
        modes.push(Mode {
            w: TAU * 32.0,
            fall: 30.0,
            push: 1.6,
            touch: [1.6; 8],
            ..Mode::default()
        });
    }
    Object {
        modes,
        loose,
        tight: 1.0,
        ..Object::default()
    }
}

fn bar(d: &Bar, make: &Make, key: u8, hz: f64, top: f64) -> Object {
    // えぐる深さごとの棒
    static DEPTHS: OnceLock<Vec<(f64, Beam)>> = OnceLock::new();
    let octave = (f64::from(key) - f64::from(d.base)) / 12.0;
    let long = d.long.0 * d.long.1.powf(octave);
    let height = |form: &Beam| hz * long * long / (form.scale * d.speed);
    // 短く厚い棒は、ずれとねじれの慣性で高い揺れが下がる
    let ratio = |form: &Beam, n: usize| {
        let r = |n: usize| 1.0 + form.shear[n] * (height(form) / long).powi(2);
        form.ratio[n] * (r(0) / r(n)).sqrt()
    };
    let form = if d.goal > 0.0 {
        let all = DEPTHS.get_or_init(|| {
            (0..=46)
                .map(|i| 0.02 * f64::from(i))
                .map(|x| (x, Beam::carved(x, 0.3, 2)))
                .collect()
        });
        // その鍵の棒で、下がった後の 2 番目の揺れが goal 倍になる深さ
        let deep = all.windows(2).find(|p| ratio(&p[1].1, 1) >= d.goal).map_or(
            all[all.len() - 1].0,
            |p| {
                let (a, b) = (ratio(&p[0].1, 1), ratio(&p[1].1, 1));
                p[0].0 + (p[1].0 - p[0].0) * ((d.goal - a) / (b - a)).clamp(0.0, 1.0)
            },
        );
        Beam::carved(deep, 0.3, 7)
    } else {
        Beam::new(&|_| 1.0, 7, false)
    };
    let thick = height(&form);
    let mass = d.heavy * long * d.wide * thick; // 削る前の重さ（形はこれで割ってある）
    let mut modes = Vec::new();
    for n in 0..form.ratio.len() {
        let k = (n as f64 + 1.5) * PI / long; // 波の細かさ
        let w = TAU * hz * ratio(&form, n);
        if w > top * TAU {
            break;
        }
        let f = w / TAU;
        let size = 1.0 / mass.sqrt();
        // 空気へ：表と裏が打ち消すので、低い揺れほど出にくい
        let ka = (w / C * d.wide * 0.5).min(1.2);
        let out = AIR * long * d.wide * size * if n == 0 && d.tube > 0.0 { 0.35 } else { 0.7 } * ka
            / (1.0 + 0.6 * n as f64)
            / (2.0 * PI);
        let air = AIR * C * long * d.wide / mass * 0.5 * (ka / (1.0 + n as f64)).powi(2);
        modes.push(Mode {
            w,
            fall: d.loss.0 + d.loss.1 * f + air + if n == 0 { 0.6 * d.tube } else { 0.0 },
            push: form.at(n, d.spot) * size * blur(k, make.hit.size),
            out: [out, out * if n % 2 == 0 { 1.0 } else { 0.6 }],
            feed: if n == 0 { size } else { 0.0 },
            ..Mode::default()
        });
    }
    if d.twist > 0.0 {
        for (n, ratio) in [1.9, 3.7, 5.6].iter().enumerate() {
            let w = TAU * hz * ratio * 1.03;
            if w < top * TAU {
                let g = AIR * long * d.wide / mass.sqrt() * 0.01 * d.twist;
                modes.push(Mode {
                    w,
                    fall: 2.0 * (d.loss.0 + d.loss.1 * w / TAU),
                    push: d.twist / mass.sqrt() / (1.0 + n as f64),
                    out: [g, -g],
                    ..Mode::default()
                });
            }
        }
    }
    // 管の長さは音の高さに合わせてある。ここから出る音が主になる
    let tube = (d.tube > 0.0).then_some((
        hz * 1.002,
        hz * PI / 28.0,
        d.tube * AIR * long * d.wide * 0.55,
    ));
    Object {
        modes,
        tube,
        ..Object::default()
    }
}

fn bell(
    (wide, thick, speed, heavy, loss): (f64, f64, f64, f64, (f64, f64)),
    make: &Make,
    hz: f64,
    top: f64,
) -> Object {
    let form = Beam::new(&|_| 1.0, 12, false);
    // 聞こえる高さは、4〜6 番目の揺れの並びの 1 オクターブ下
    let round = (wide * wide + (wide - 2.0 * thick).powi(2)).sqrt() / 4.0; // 断面の回転半径
    let bend = form.scale * speed * round * 12.0f64.sqrt();
    let soft =
        |n: usize, l: f64| 1.0 / (1.0 + ((n as f64 + 1.5) * PI / l * round).powi(2) * 6.0).sqrt();
    let mut long = 1.4;
    for _ in 0..30 {
        let f4 = bend * form.ratio[3] / (long * long) * soft(3, long);
        long *= (f4 / (2.0 * hz)).powf(0.45);
    }
    let mass = heavy * PI * (wide - thick) * thick * long;
    let mut modes = Vec::new();
    for (n, ratio) in form.ratio.iter().enumerate() {
        let w = TAU * bend * ratio / (long * long) * soft(n, long);
        if w > top * TAU {
            break;
        }
        let size = 1.0 / mass.sqrt();
        let ka = w / C * wide * 0.5;
        let out =
            AIR * long * wide * size * 1.2 * ka.min(1.0).powi(2) / (1.0 + n as f64) / (2.0 * PI)
                * 2.0;
        for (i, off) in [0.9995, 1.0006].iter().enumerate() {
            modes.push(Mode {
                w: w * off,
                fall: loss.0
                    + loss.1 * w / TAU
                    + AIR * C * long * wide / mass * 0.25 * ka.min(1.0).powi(3) / (1.0 + n as f64),
                push: form.at(n, 0.485)
                    * size
                    * [1.0, 0.45][i]
                    * blur((n as f64 + 1.5) * PI / long, make.hit.size),
                out: if i == 0 {
                    [out, out * 0.8]
                } else {
                    [out * 0.6, -out]
                },
                ..Mode::default()
            });
        }
    }
    Object {
        modes,
        ..Object::default()
    }
}

fn triangle(thick: f64, make: &Make, hz: f64, top: f64) -> Object {
    // 三角に曲げても、面の中と外の曲げの揺れは、まっすぐな棒に近い並びになる。角で少しずれる
    let form = Beam::new(&|_| 1.0, 24, false);
    let speed = 5050.0;
    let bend = form.scale * speed * thick * 3.0f64.sqrt() / 2.0;
    // 鍵の高さを、5 番目の揺れに合わせる
    let long = (bend * form.ratio[4] / hz).sqrt();
    let mass = 7850.0 * PI * thick * thick / 4.0 * long;
    let mut modes = Vec::new();
    for (n, ratio) in form.ratio.iter().enumerate() {
        for (i, lean) in [1.0, 0.8].iter().enumerate() {
            let w = TAU * bend * ratio / (long * long)
                * (1.0 + 0.05 * (chance(n as u64 * 2 + i as u64 + 40) - 0.5))
                / (1.0 + (n as f64 * thick / long).powi(2) * 9.0);
            if w > top * TAU {
                continue;
            }
            let size = 1.0 / mass.sqrt();
            let ka = (w / C * thick * 0.5).min(1.0);
            let out = AIR * long * thick * size * ka / (2.0 * PI)
                * (0.4 + chance(n as u64 * 3 + i as u64))
                / (1.0 + n as f64).sqrt();
            modes.push(Mode {
                w,
                fall: 0.25 + 1.6e-4 * w / TAU,
                push: form.at(n, 0.21)
                    * size
                    * lean
                    * blur((n as f64 + 1.5) * PI / long, make.hit.size),
                out: [out, if (n + i) % 2 == 0 { out } else { -out }],
                ..Mode::default()
            });
        }
    }
    Object {
        modes,
        ..Object::default()
    }
}

/// 丸い板の揺れ方 1 つの形：J_m(k r)・cos(m φ)
struct Ring {
    m: usize,
    k: f64,
    size: f64,
}
impl Ring {
    fn at(&self, b: &Bessel, r: f64, turn: f64) -> f64 {
        self.size * b.at(self.m, self.k * r) * (self.m as f64 * turn).cos()
    }
    fn heard(&self, b: &Bessel, q: f64, a: f64, turn: f64) -> f64 {
        let n = 60;
        let h = a / n as f64;
        let u: f64 = (0..n)
            .map(|i| (i as f64 + 0.5) * h)
            .map(|r| b.at(self.m, self.k * r) * b.at(self.m, q * r) * r * h)
            .sum();
        AIR * self.size * u * (self.m as f64 * turn).cos()
    }
}
fn cymbal(d: &Cymbal, make: &Make, key: u8, top: f64) -> Object {
    let b = bessel();
    let octave = (f64::from(key) - f64::from(d.base)) / 12.0;
    let plate = Plate {
        wide: d.plate.wide * d.grow.powf(octave),
        ..d.plate
    };
    let (a, mass) = (plate.wide, plate.heavy * plate.thick);
    let mut modes = Vec::new();
    for face in 0..if d.pair == 0.0 { 1 } else { 2 } {
        let waves = plate.waves(top.min(17_000.0));
        // 数が多すぎるときは、高い方をまばらに選び、そのぶん強くする
        let keep = waves
            .partition_point(|w| w.2 < TAU * 2500.0)
            .min(d.count / 4);
        let rest = waves.len() - keep;
        let skip = (rest as f64 / (d.count - keep) as f64).max(1.0);
        let mut next = keep as f64;
        for (i, &(m, _, w, k)) in waves.iter().enumerate() {
            let thin = if i < keep {
                1.0
            } else if i as f64 >= next {
                next += skip * (0.6 + 0.8 * chance(i as u64 * 3 + face));
                skip.sqrt()
            } else {
                continue;
            };
            if m >= 90 {
                continue;
            }
            let w = w * (1.0 + 0.02 * (chance(i as u64 * 11 + face * 977) - 0.5));
            let cells = 80;
            let h = a / cells as f64;
            let sum: f64 = (0..cells)
                .map(|i| (i as f64 + 0.5) * h)
                .map(|r| b.at(m, k * r).powi(2) * r * h)
                .sum();
            let ring = Ring {
                m,
                k,
                size: 1.0 / (mass * sum * if m == 0 { TAU } else { PI }).sqrt(),
            };
            let turn = TAU * chance(i as u64 * 5 + 3 + face * 313);
            // 板の波は向きごとに強さが大きく変わる。部屋の中で聴く大きさとして、向きの平均を使う
            let loud = (0..7)
                .map(|i| (i as f64 + 0.5) / 7.0 * PI / 2.0)
                .map(|e| ring.heard(b, w / C * e.sin(), a, 0.0).powi(2) * e.sin())
                .sum::<f64>()
                * PI
                / 2.0
                / 7.0;
            let side = TAU * chance(i as u64 * 13 + face * 41);
            let out = [side.cos(), (side + 1.1).cos()].map(|s| 1.4 * loud.sqrt() * s);
            // 遠くへ逃げる力は、聞こえる大きさの 2 乗に比例する
            let (air, f) = (loud * w * w / (AIR * C) * TAU, w / TAU);
            let e = 1.0e-4;
            let mut slope = [0.0; SLOPES];
            for p in 0..SLOPES / 2 {
                let (r, t) = (
                    a * (0.25 + 0.7 * chance(p as u64 + 70)),
                    TAU * chance(p as u64 + 90) + turn,
                );
                slope[2 * p] = (ring.at(b, r + e, t) - ring.at(b, r - e, t)) / (2.0 * e);
                slope[2 * p + 1] = (ring.at(b, r, t + e) - ring.at(b, r, t - e)) / (2.0 * e * r);
            }
            // 2 枚を合わせた縁の、8 か所
            let touch = std::array::from_fn(|j| {
                if d.pair == 0.0 {
                    0.0
                } else {
                    ring.at(b, 0.97 * a, TAU * j as f64 / 8.0 + turn)
                        * if face == 0 { 1.0 } else { -1.0 }
                }
            });
            modes.push(Mode {
                w,
                fall: d.loss.0 + d.loss.1 * f + air + d.hold / (1.0 + (f / 1500.0).powi(2)),
                push: if face == 0 {
                    thin * ring.at(b, d.spot * a, turn) * blur(k, make.hit.size)
                } else {
                    0.0
                },
                out: out.map(|x| x * if face == 0 { 1.0 } else { 0.5 }),
                touch,
                slope: if face == 0 { slope } else { [0.0; SLOPES] },
                ..Mode::default()
            });
        }
    }
    if d.cup > 0.0 {
        for (i, r) in [1.0, 1.58, 2.37, 3.41].iter().enumerate() {
            let w = TAU * 1150.0 * r * 2.0f64.powf(octave * 0.6);
            let g = 0.004 * d.cup;
            modes.push(Mode {
                w,
                fall: 1.2 + 3.0e-4 * w / TAU,
                push: 1.6 * d.cup,
                out: [g, if i % 2 == 0 { g } else { -g }],
                ..Mode::default()
            });
        }
    }
    let loose = if d.pair == 0.0 {
        Vec::new()
    } else {
        (0..8)
            .map(|j| Loose {
                gap: d.pair * (0.7 + 0.6 * chance(j + 20) as f32),
                hard: 2.0e5,
                drag: 0.6,
                ..Loose::default()
            })
            .collect()
    };
    // 伸びのばね：½・E・厚さ・(½|傾き|²)² を、板の面積で足したもの。面の中で逃げるぶんを warp で弱める
    let stiff = plate.speed.powi(2) * plate.heavy * plate.thick;
    let warp = d.warp * stiff * PI * a * a / (SLOPES / 2) as f64 / 4.0;
    Object {
        modes,
        loose,
        warp,
        ..Object::default()
    }
}

fn notes(
    list: &[(f64, f64, f64, f64)],
    port: f64,
    wide: f64,
    near: f64,
    twin: f64,
    hz: f64,
    top: f64,
) -> Object {
    let mut modes = Vec::new();
    for (i, &(ratio, mass, fall, push)) in list.iter().enumerate() {
        let w = TAU * hz * ratio;
        if w > top * TAU {
            continue;
        }
        let a = wide * (330.0 / hz).powf(0.35);
        let ka = (w / C * a).min(1.5);
        let g = AIR * a * a * (0.3 + 0.5 * ka) / mass.sqrt() * 0.5;
        modes.push(Mode {
            w,
            fall: fall * (hz / 330.0).powf(0.5),
            push: push / mass.sqrt(),
            out: [g, g * if i % 2 == 0 { 1.0 } else { 0.7 }],
            ..Mode::default()
        });
    }
    // ほかの音の板も、つられて小さく鳴る
    for j in 0..14u64 {
        let w = TAU
            * 220.0
            * 2.0f64.powf(
                [
                    0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0, 12.0, 14.0, 16.0, 17.0, 19.0, 21.0, 24.0,
                ][j as usize]
                    / 12.0,
            )
            * (1.0 + 0.004 * chance(j));
        let g = AIR * wide * wide * 0.3 * if j % 2 == 0 { 1.0 } else { -1.0 };
        modes.push(Mode {
            w,
            fall: 5.0,
            push: near * (0.5 + chance(j + 9)),
            out: [g, g * 0.5],
            ..Mode::default()
        });
    }
    // 板全体の、短く鳴る金属の響き
    for j in 0..26u64 {
        let w = TAU * 700.0 * 9.0f64.powf((j as f64 + chance(j + 60)) / 26.0);
        if w < top * TAU {
            let g = AIR * wide * wide * 1.3 * if j % 3 == 0 { -1.0 } else { 1.0 };
            modes.push(Mode {
                w,
                fall: 25.0 + w * 1.2e-3,
                push: (0.6 + near * 3.0) * (0.3 + chance(j + 30)),
                out: [g, g * (chance(j + 11) * 2.0 - 1.0)],
                ..Mode::default()
            });
        }
    }
    if port > 0.0 {
        modes.push(Mode {
            w: TAU * port,
            fall: 9.0,
            push: 0.5,
            out: [0.02, 0.02],
            ..Mode::default()
        });
    }
    // 2 番目の揺れのばねの 3 割が、面の丸みから来ているとする。強さ twin は 1/m²
    let (w1, w2) = (modes[0].w, modes[1].w);
    let stiff = twin * w1 * w1;
    Object {
        modes,
        twin: (stiff, (0.3 * w2 * w2 / 4.0 / stiff).sqrt()),
        ..Object::default()
    }
}

fn block(
    (list, mass, hole, wide, clap): (&[(f64, f64, f64)], f64, f64, f64, bool),
    hz: f64,
    top: f64,
) -> Object {
    let mut modes: Vec<Mode> = Vec::new();
    for (i, &(ratio, fall, push)) in list.iter().enumerate() {
        let w = TAU * hz * ratio;
        if w < top * TAU {
            let ka = (w / C * wide).min(1.3);
            let g = AIR * wide * wide * ka / mass.sqrt() * 0.6;
            let mut touch = [0.0; 8];
            if clap {
                touch[0] = push / mass.sqrt();
                touch[1] = push / mass.sqrt() * if i % 2 == 0 { -0.8 } else { 0.8 };
            }
            modes.push(Mode {
                w,
                fall,
                push: push / mass.sqrt(),
                out: [g, g * if i % 2 == 0 { 1.0 } else { -0.5 }],
                feed: push / mass.sqrt(),
                touch,
                ..Mode::default()
            });
        }
    }
    // 貝の形の 2 枚が、もう一度当たって弾む
    let loose = if clap {
        vec![Loose {
            mass: 0.02,
            gap: 4.0e-4,
            pull: 900.0,
            hard: 9.0e5,
            drag: 0.3,
            walls: false,
            sound: 0.0,
        }]
    } else {
        Vec::new()
    };
    let tube = (hole > 0.0).then_some((hz * hole, hz * hole * PI / 11.0, AIR * wide * wide * 0.7));
    Object {
        modes,
        loose,
        tube,
        ..Object::default()
    }
}

fn tine(thick: f64, (gap, off): (f32, f32), make: &Make, hz: f64, top: f64) -> Object {
    let form = Beam::new(&|_| 1.0, 5, true);
    let speed = 5050.0;
    let long = (form.scale * speed * thick * 3.0f64.sqrt() / 2.0 / hz).sqrt();
    let mass = 7850.0 * PI * thick * thick / 4.0 * long;
    let spot = 0.057f64.min(0.55 * long) / long - 0.5;
    let mut modes = Vec::new();
    for (n, ratio) in form.ratio.iter().enumerate() {
        let w = TAU
            * hz
            * ratio
            * if n > 0 {
                1.0 + 0.1 * (0.057 / long)
            } else {
                1.0
            };
        if w > top * TAU {
            break;
        }
        let tip = form.at(n, 0.5) / mass.sqrt();
        modes.push(Mode {
            w,
            fall: [0.45, 7.0, 16.0, 30.0, 50.0][n] * (hz / 260.0).powf(0.45),
            push: form.at(n, spot) / mass.sqrt()
                * blur((n as f64 + 0.5) * PI / long, make.hit.size),
            out: [tip, tip],
            ..Mode::default()
        });
    }
    // 上の重い棒（トーンバー）は、同じ高さの近くで受けて、ゆっくり返す
    let heavy = 0.14f64 * (260.0 / hz).powf(0.3);
    modes.push(Mode {
        w: TAU * hz * 1.0035,
        fall: 0.5,
        push: 0.5 / heavy.sqrt(),
        out: [0.25 / heavy.sqrt(); 2],
        ..Mode::default()
    });
    Object {
        modes,
        pickup: Some((off, gap)),
        ..Object::default()
    }
}
