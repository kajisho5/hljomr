//! 全部の楽器で、同じことを確かめる
use crate::build::{Forms, Kind};
use crate::engine::{Make, Player};
use crate::makes::ALL;
const CALLS: [(f64, i8, f32); 7] = [
    (0.0, 0, 0.9),
    (0.15, 3, 0.4),
    (0.3, 0, 0.7),
    (0.45, -4, 1.0),
    (0.6, 0, 0.0),
    (0.7, 3, 0.25),
    (0.8, 3, 0.95),
];

/// CALLS を鳴らし、左の音を返す。sizes は、1 回に求めるサンプル数
fn play(p: &mut Player, rate: f64, sizes: &[usize]) -> Vec<f32> {
    p.room = 0.0;
    let keys = p.keys();
    let base = keys[keys.len() / 2];
    let end = rate as usize;
    let (mut out, mut at, mut calls) = (Vec::new(), 0, CALLS.iter().peekable());
    for i in 0.. {
        while let Some(c) = calls.next_if(|c| (c.0 * rate) as usize <= at) {
            let key = base.saturating_add_signed(c.1);
            if c.2 > 0.0 {
                p.on(key, c.2)
            } else {
                p.off(key)
            }
        }
        let next = calls.peek().map_or(end, |c| (c.0 * rate) as usize);
        let n = sizes[i % sizes.len()].min(next - at);
        let mut y = [[0.0; 32]; 2];
        p.next(n, &mut y);
        out.extend_from_slice(&y[0][..n]);
        at += n;
        if at == end {
            break;
        }
    }
    out
}
/// 鍵 1 つを鳴らした音。左右を続けて返す
fn strike(p: &mut Player, key: u8, force: f32, seconds: f32, rate: f32) -> [Vec<f32>; 2] {
    p.reset();
    p.room = 0.0;
    p.on(key, force);
    let mut all = [Vec::new(), Vec::new()];
    for _ in 0..(seconds * rate) as usize / 32 {
        let mut y = [[0.0; 32]; 2];
        p.next(32, &mut y);
        (0..2).for_each(|c| all[c].extend_from_slice(&y[c]));
    }
    all
}
fn db(x: &[Vec<f32>; 2]) -> f64 {
    10.0 * x
        .iter()
        .flatten()
        .map(|x| f64::from(*x).powi(2))
        .sum::<f64>()
        .log10()
}
fn each(f: impl Fn(Make) + Sync) {
    std::thread::scope(|s| {
        for k in 0..4 {
            let f = &f;
            s.spawn(move || ALL.iter().skip(k).step_by(4).for_each(|m| f(*m)));
        }
    });
}
/// 求める区切りの大きさで、音が変わらない
#[test]
fn blocks_do_not_matter() {
    each(|m| {
        let a = play(&mut Player::new(m, 48_000.0), 48_000.0, &[32]);
        let top = a.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        let b = play(&mut Player::new(m, 48_000.0), 48_000.0, &[7, 32, 1, 19]);
        let most = a
            .iter()
            .zip(&b)
            .fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        assert!(
            top > 0.0 && most <= top * 1.0e-3,
            "{} {}",
            m.name,
            most / top
        );
    });
}
/// 鳴り終わってから打ち直しても、求める区切りの大きさで音が変わらない
#[test]
fn blocks_do_not_matter_after_silence() {
    each(|m| {
        let play = |n: usize| {
            let mut p = Player::new(m, 48_000.0);
            p.room = 0.0;
            let keys = p.keys();
            let mut all = Vec::new();
            for force in [0.5, 0.8] {
                p.on(keys[keys.len() / 2], force);
                for _ in 0..56_000 / n {
                    let mut y = [[0.0; 32]; 2];
                    p.next(n, &mut y);
                    all.extend_from_slice(&y[0][..n]);
                }
            }
            all
        };
        let (a, b) = (play(1), play(7));
        let top = a.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        let most = (a.iter().zip(&b)).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        assert!(most <= top * 1.0e-5, "{} {}", m.name, most / top);
    });
}
/// reset の後は、新しく作ったときと同じ音になる
#[test]
fn reset_forgets_everything() {
    each(|m| {
        let mut used = Player::new(m, 48_000.0);
        let first = play(&mut used, 48_000.0, &[32]);
        used.reset();
        assert!(first == play(&mut used, 48_000.0, &[32]), "{}", m.name);
    });
}
/// 強く叩くほど大きい。どの鍵も壊れた値にならず、大きさがそろう
#[test]
fn louder_and_even() {
    each(|m| {
        let mut p = Player::new(m, 48_000.0);
        let mut all = Vec::new();
        for key in p.keys().into_iter().step_by(3) {
            let [soft, middle, hard] =
                [0.2, 0.6, 1.0].map(|f| db(&strike(&mut p, key, f, 0.4, 48_000.0)));
            assert!(
                soft.is_finite() && soft + 4.0 < middle && middle + 3.0 < hard,
                "{} {key} {soft:.1} {middle:.1} {hard:.1}",
                m.name
            );
            assert!(hard - soft < 40.0, "{} {key} {soft:.1} {hard:.1}", m.name);
            all.push(middle);
        }
        // 低い太鼓は耳に合わせて大きくしてあるので、隣どうしで比べる
        let jump = all
            .windows(2)
            .fold(0.0f64, |m, w| m.max((w[0] - w[1]).abs()));
        println!("{:22} 隣とのひらき {jump:.1} dB", m.name);
        assert!(jump < 5.0, "{} {all:.1?}", m.name);
    });
}
/// サンプルレートを変えても、大きさがそろう
#[test]
fn rates() {
    each(|m| {
        let level = |rate: f64| {
            let mut p = Player::new(m, rate);
            let keys = p.keys();
            (0..6)
                .map(|i| {
                    db(&strike(
                        &mut p,
                        keys[i * (keys.len() - 1) / 5],
                        0.6,
                        0.5,
                        rate as f32,
                    )) - 10.0 * rate.log10()
                })
                .sum::<f64>()
                / 6.0
        };
        let base = level(48_000.0);
        let off = [44_100.0, 96_000.0].map(|r| level(r) - base);
        println!(
            "{:22} 44.1 kHz {:+.2} dB  96 kHz {:+.2} dB",
            m.name, off[0], off[1]
        );
        assert!(off.iter().all(|d| d.abs() < 2.0), "{} {off:?}", m.name);
    });
}
/// 高さのある楽器は、鳴らした音の高さが鍵に合う
#[test]
fn in_tune() {
    each(|m| {
        let tuned = match m.kind {
            Kind::Bar(_) | Kind::Notes { .. } | Kind::Tine { .. } => true,
            Kind::Drum(_) => m.name == "timpani",
            _ => false,
        };
        if !tuned {
            return;
        }
        let mut p = Player::new(m, 48_000.0);
        for key in p.keys().into_iter().step_by(5) {
            let [x, _] = strike(&mut p, key, 0.3, 0.5, 48_000.0);
            let x = &x[2400..]; // 当たった直後は高さが動く
            let hz = 440.0 * ((f64::from(key) - 69.0) / 12.0).exp2();
            let size = |cents: f64| {
                let w = std::f64::consts::TAU * hz * (cents / 1200.0).exp2() / 48_000.0;
                let n = x.len() as f64;
                let (mut a, mut b) = (0.0, 0.0);
                for (i, x) in x.iter().enumerate() {
                    let i = i as f64;
                    let x = f64::from(*x) * (1.0 - (std::f64::consts::TAU * i / n).cos());
                    (a, b) = (a + x * (w * i).cos(), b + x * (w * i).sin());
                }
                a.hypot(b)
            };
            let best = (-40..=40)
                .map(|c| f64::from(c) * 2.0)
                .max_by(|a, b| size(*a).total_cmp(&size(*b)))
                .unwrap();
            assert!(best.abs() <= 12.0, "{} {key} {best} セント", m.name);
        }
    });
}
/// 叩き終わった後は、揺れのエネルギーが増えない。板のゆがみや響き線が、どこからもエネルギーを作らない
#[test]
fn no_energy_from_nowhere() {
    each(|m| {
        let mut p = Player::new(m, 48_000.0);
        p.room = 0.0;
        let keys = p.keys();
        for key in [keys[1], keys[keys.len() / 2], keys[keys.len() - 2]] {
            p.reset();
            p.on(key, 1.0);
            let mut y = [[0.0; 32]; 2];
            let (mut most, mut first) = (None, 0.0);
            for i in 0..1500 {
                p.next(32, &mut y);
                let now = p.energy(key);
                assert!(now.is_finite(), "{} {key}", m.name);
                if p.touching(key) {
                    continue;
                }
                let top = *most.get_or_insert(now);
                first = now.max(first);
                // 叩いた直後の 100 万分の 1 より小さい増減は、f32 の丸め
                assert!(
                    now <= top * 1.02 + 1.0e-6 * first,
                    "{} {key} {i} {now} {top}",
                    m.name
                );
                most = Some(top.min(now.max(0.5 * top)));
            }
            assert!(most.is_some(), "{} {key} ばちが離れない", m.name);
        }
    });
}
/// 鍵を離すと止まる楽器は止まり、ほかは鳴り続ける
#[test]
fn release() {
    each(|m| {
        let mut p = Player::new(m, 48_000.0);
        let keys = p.keys();
        let key = keys[keys.len() / 2];
        let mut level = |off: bool| {
            strike(&mut p, key, 0.7, 0.1, 48_000.0);
            if off {
                p.off(key);
            }
            let mut all = [Vec::new(), Vec::new()];
            for i in 0..600 {
                let mut y = [[0.0; 32]; 2];
                p.next(32, &mut y);
                if i > 450 {
                    (0..2).for_each(|c| all[c].extend_from_slice(&y[c]));
                }
            }
            db(&all)
        };
        let (held, gone) = (level(false), level(true));
        if m.stop > 0.0 {
            assert!(gone < held - 15.0, "{} {held:.1} {gone:.1}", m.name);
        } else {
            assert!(
                (gone - held).abs() < 1.0e-6,
                "{} {held:.1} {gone:.1}",
                m.name
            );
        }
    });
}
/// 鳴っている途中で叩き直しても、ばちが触れるまでは、前の音が変わらない
#[test]
fn a_new_blow_leaves_the_old_sound_alone() {
    each(|m| {
        let (mut p, mut q) = (Player::new(m, 48_000.0), Player::new(m, 48_000.0));
        let keys = p.keys();
        let key = keys[keys.len() / 2];
        for (first, next) in [(0.95, 0.05), (0.3, 1.0)] {
            let (mut y, mut z) = ([[0.0; 32]; 2], [[0.0; 32]; 2]);
            for p in [&mut p, &mut q] {
                p.reset();
                p.on(key, first);
                (0..90).for_each(|_| p.next(32, &mut y));
                p.lift(key);
            }
            p.on(key, next);
            p.lift(key);
            for _ in 0..20 {
                p.next(32, &mut y);
                q.next(32, &mut z);
                assert!(y == z, "{} {first} {next}", m.name);
            }
        }
    });
}
/// えぐった棒の 2 番目の揺れは、どの鍵でも決めた比になる
#[test]
fn bars_reach_their_ratio() {
    each(|m| {
        let Kind::Bar(b) = m.kind else { return };
        if b.goal == 0.0 {
            return;
        }
        for key in m.keys.0..=m.keys.1 {
            let all = crate::build::build(&m, &Forms::new(&m), key, 21_000.0).modes;
            let ratio = all[1].w / all[0].w;
            assert!(
                (ratio / b.goal - 1.0).abs() < 0.005,
                "{} {key} {ratio}",
                m.name
            );
        }
    });
}
/// シンバルの揺れを間引いても、高い音の強さの合計は変わらない
#[test]
fn thinning_keeps_the_treble() {
    each(|m| {
        let Kind::Cymbal(c) = m.kind else { return };
        let treble = |count: usize| {
            let mut c = c;
            c.count = count;
            let make = Make {
                kind: Kind::Cymbal(c),
                ..m
            };
            let all = crate::build::build(&make, &Forms::new(&make), m.keys.0, 18_000.0).modes;
            let high = all.iter().filter(|m| m.w > std::f64::consts::TAU * 3000.0);
            10.0 * high
                .map(|m| (m.push * m.out[0]).powi(2))
                .sum::<f64>()
                .log10()
        };
        let (few, all) = (treble(c.count), treble(20_000));
        println!("{:20} {few:.1} dB  全部 {all:.1} dB", m.name);
        assert!((few - all).abs() < 2.5, "{} {few} {all}", m.name);
    });
}

/// 同時に響く数を超えたら、いちばん前の音から、ぷつっと鳴らさずに消す
#[test]
fn too_many_sounds_leave_from_the_oldest() {
    let m = *ALL.iter().find(|m| m.name == "crash-cymbal").unwrap();
    let mut p = Player::new(m, 48_000.0);
    p.room = 0.0;
    let mut out = [[0.0; 32]; 2];
    let (mut last, mut plain, mut step) = (0.0f32, 0.0f32, 0.0f32);
    for i in 0..m.most + 2 {
        p.on(m.keys.0 + 2 * i, 0.8);
        for block in 0..300 {
            p.next(32, &mut out);
            for x in out[0] {
                // 打った直後ではない所で、隣のサンプルとの差を見る
                let most = if i < m.most { &mut plain } else { &mut step };
                if block > 20 {
                    *most = most.max((x - last).abs());
                }
                last = x;
            }
        }
    }
    let on = (0..m.most + 2).filter(|i| p.sounds(m.keys.0 + 2 * i));
    assert_eq!(on.collect::<Vec<_>>(), (2..m.most + 2).collect::<Vec<_>>());
    assert!(step < 1.5 * plain, "{step} {plain}");
}
