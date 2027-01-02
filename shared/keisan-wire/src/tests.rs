use crate::engine::Player;
use crate::loud;
use crate::makes::ALL;
use std::f64::consts::TAU;

const RATE: usize = 48_000;
fn sound(p: &mut Player, samples: usize, sizes: &[usize]) -> Vec<f32> {
    let (mut out, mut i) = (Vec::new(), 0);
    while out.len() < 2 * samples {
        let n = sizes[i % sizes.len()].min(samples - out.len() / 2);
        let mut y = [[0.0; 32]; 2];
        p.next(n, &mut y);
        (0..n).for_each(|i| out.extend([y[0][i], y[1][i]]));
        i += 1;
    }
    out
}
fn size(x: &[f32]) -> f32 {
    (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()
}

/// 基音の高さ。弱い音で、2 つの区間の向きの差から求める
#[test]
fn pitch() {
    for m in ALL {
        let mut p = Player::new(m, RATE as f64);
        p.room = 0.0;
        for key in p.keys().step_by(5) {
            p.reset();
            p.on(key, 0.2);
            let x = sound(&mut p, RATE, &[32]);
            let hz = 440.0 * ((f64::from(key) - 69.0) / 12.0).exp2();
            let half = RATE / 5;
            let turn = |from: usize| {
                let (mut re, mut im) = (0.0, 0.0);
                for i in 0..half {
                    let w = 1.0 - (TAU * i as f64 / half as f64).cos();
                    let a = TAU * hz * (from + i) as f64 / RATE as f64;
                    re += w * f64::from(x[2 * (from + i)]) * a.cos();
                    im -= w * f64::from(x[2 * (from + i)]) * a.sin();
                }
                im.atan2(re)
            };
            let d = turn(RATE / 4 + half) - turn(RATE / 4);
            let off = (d - TAU * (d / TAU).round()) / TAU / (half as f64 / RATE as f64);
            let cents = 1200.0 * (1.0 + off / hz).log2();
            assert!(cents.abs() < 6.0, "{} {key} {cents}", m.name);
        }
    }
}
#[test]
fn keys_are_even() {
    for m in ALL {
        let mut p = Player::new(m, RATE as f64);
        (p.room, p.clean) = (0.0, true);
        let all: Vec<f32> = p
            .keys()
            .map(|key| {
                p.reset();
                p.on(key, 0.6);
                loud(&sound(&mut p, RATE / 2, &[32]))
            })
            .collect();
        let (low, high) = all
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
        assert!(high - low < 0.5, "{} {low} {high}", m.name);
    }
}
#[test]
fn stronger_is_louder_and_stays_bounded() {
    for m in ALL {
        let mut p = Player::new(m, RATE as f64);
        for key in p.keys().step_by(3) {
            let [a, b] = [0.24, 1.0].map(|force| {
                p.reset();
                p.on(key, force);
                let x = sound(&mut p, RATE / 2, &[32]);
                assert!(x.iter().all(|x| x.abs() < 8.0), "{} {key}", m.name);
                loud(&x)
            });
            assert!(b > a + 6.0, "{} {key} {a} {b}", m.name);
        }
    }
}
#[test]
fn blocks_do_not_matter() {
    for m in ALL {
        let run = |sizes: &[usize]| {
            let mut p = Player::new(m, RATE as f64);
            p.on(50, 0.7);
            let mut x = sound(&mut p, 9_600, sizes);
            p.on(57, 0.9);
            x.extend(sound(&mut p, 9_600, sizes));
            p.off(50);
            x.extend(sound(&mut p, 9_600, sizes));
            x
        };
        let (a, b) = (run(&[32]), run(&[7, 32, 1, 19]));
        let most = a
            .iter()
            .zip(&b)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max);
        assert!(
            most < 1.0e-4 * a.iter().fold(0.0f32, |m, x| m.max(x.abs())),
            "{} {most}",
            m.name
        );
    }
}
#[test]
fn release_and_reset() {
    for m in ALL {
        let mut p = Player::new(m, RATE as f64);
        p.room = 0.0;
        p.on(52, 0.8);
        let first = sound(&mut p, RATE / 2, &[32]);
        p.off(52);
        let after = sound(&mut p, RATE, &[32]);
        assert!(size(&after[RATE..]) < 1.0e-3 * size(&first), "{}", m.name);
        p.on(60, 1.0);
        sound(&mut p, 5_000, &[32]);
        p.reset();
        p.on(52, 0.8);
        assert!(first == sound(&mut p, RATE / 2, &[32]), "{}", m.name);
    }
}
/// 別のサンプルレートでも、同じ大きさになる
#[test]
fn rates_agree() {
    for m in ALL {
        let all = [44_100.0, 48_000.0, 96_000.0].map(|rate| {
            let mut p = Player::new(m, rate);
            p.room = 0.0;
            [45, 57, 66].map(|key| {
                p.reset();
                p.on(key, 0.6);
                20.0 * size(&sound(&mut p, (0.4 * rate) as usize, &[32])).log10()
            })
        });
        for i in 0..3 {
            assert!(
                (all[0][i] - all[1][i]).abs() < 1.0 && (all[2][i] - all[1][i]).abs() < 1.0,
                "{} {all:?}",
                m.name
            );
        }
    }
}
/// 1 本の弦で出せる音は 1 つ。6 本の弦の和音は、6 つの音が鳴る
#[test]
fn one_note_per_string() {
    let mut p = Player::new(ALL[0], RATE as f64);
    [40, 45, 50, 55, 59, 64].iter().for_each(|k| p.on(*k, 0.7));
    sound(&mut p, 4_800, &[32]);
    assert_eq!(p.sounding(), 6);
    let mut p = Player::new(ALL[0], RATE as f64);
    p.on(40, 0.7);
    p.on(41, 0.7); // どちらも、いちばん低い弦でしか出ない
    sound(&mut p, 4_800, &[32]);
    assert_eq!(p.sounding(), 1);
}
/// 押さえたまま、または離した瞬間に同じ鍵を突き直しても、はじめと同じくらいの大きさで鳴る
#[test]
fn a_repeat_sounds() {
    for m in ALL {
        for wait in [0, 50] {
            let mut p = Player::new(m, RATE as f64);
            p.room = 0.0;
            p.on(60, 0.6);
            let first = size(&sound(&mut p, RATE / 10, &[32]));
            sound(&mut p, RATE, &[32]);
            p.off(60);
            sound(&mut p, wait, &[32]);
            p.on(60, 0.6);
            let again = size(&sound(&mut p, RATE / 10, &[32]));
            assert!(again > 0.5 * first, "{} {again} {first}", m.name);
        }
    }
}
/// 鳴っている弦をもう一度はじいた瞬間に、音が飛ばない
#[test]
fn a_repeat_does_not_click() {
    let mut p = Player::new(ALL[0], RATE as f64);
    p.on(52, 0.6);
    let before = sound(&mut p, RATE / 2, &[32]);
    p.on(52, 0.6);
    let after = sound(&mut p, 24, &[24]);
    let step = |x: &[f32]| {
        x.windows(3)
            .map(|x| (x[2] - x[0]).abs())
            .fold(0.0, f32::max)
    };
    let joined: Vec<f32> = before[before.len() - 2..]
        .iter()
        .chain(&after)
        .copied()
        .collect();
    assert!(step(&joined) < 1.5 * step(&before[before.len() - 9_600..]));
}
