//! 全部の楽器で、同じことを確かめる
use crate::{engine::Player, makes::ALL};
const CALLS: [(f64, u8, f32); 6] = [
    (0.0, 0, 0.9),
    (0.13, 4, 0.4),
    (0.26, 7, 0.7),
    (0.39, 12, 1.0),
    (0.52, 0, 0.6),
    (0.6, 7, 0.0),
];
fn middle(p: &[u8]) -> u8 {
    p[p.len() / 3]
}
fn play(m: usize, rate: f64, sizes: &[usize], seconds: f64) -> Vec<f32> {
    let m = ALL[m];
    let mut p = Player::new(m, rate);
    p.room = 0.0;
    let base = middle(&p.keys());
    let (mut out, mut i, mut at) = (Vec::new(), 0, 0);
    let end = (seconds * rate) as usize;
    let mut calls = CALLS.iter().peekable();
    while at < end {
        while let Some(c) = calls.next_if(|c| (c.0 * rate) as usize <= at) {
            if c.2 > 0.0 {
                p.on(base + c.1, c.2)
            } else {
                p.off(base + c.1)
            }
        }
        let next = calls
            .peek()
            .map_or(end, |c| ((c.0 * rate) as usize).min(end));
        let n = sizes[i % sizes.len()].min(next - at);
        let mut y = [[0.0; 32]; 2];
        p.next(n, &mut y);
        out.extend_from_slice(&y[0][..n]);
        at += n;
        i += 1;
    }
    out
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()
}
fn each(f: impl Fn(usize) + Sync) {
    std::thread::scope(|s| {
        for k in 0..4 {
            let f = &f;
            s.spawn(move || (k..ALL.len()).step_by(4).for_each(f));
        }
    });
}
/// 区切り方で音が変わらない
#[test]
fn blocks_do_not_matter() {
    each(|m| {
        let a = play(m, 48_000.0, &[32], 0.9);
        let top = a.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        for sizes in [&[7, 32, 1, 19][..], &[1]] {
            let most = a
                .iter()
                .zip(&play(m, 48_000.0, sizes, 0.9))
                .fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
            assert!(
                top > 0.0 && most <= top * 1.0e-4,
                "{} {sizes:?} {}",
                ALL[m].name,
                most / top
            );
        }
    });
}
/// サンプルレートを変えても、音量がそろう
#[test]
fn rates() {
    each(|m| {
        let base = rms(&play(m, 48_000.0, &[32], 0.9));
        let d = [44_100.0, 96_000.0].map(|r| 20.0 * (rms(&play(m, r, &[32], 0.9)) / base).log10());
        println!(
            "{:18} 44.1 kHz {:+.2} dB  96 kHz {:+.2} dB",
            ALL[m].name, d[0], d[1]
        );
        assert!(d.iter().all(|d| d.abs() < 2.0), "{} {d:?}", ALL[m].name);
    });
}
/// 全部の鍵を最強で弾いても、壊れた値にならず、放っておけば静かになる
#[test]
fn every_key_sounds_and_ends() {
    each(|m| {
        let mut p = Player::new(ALL[m], 48_000.0);
        p.room = 0.0;
        let keys = p.keys();
        let mut y = [[0.0f32; 32]; 2];
        let (mut low, mut high) = (f32::MAX, 0.0f32);
        for &k in &keys {
            p.on(k, 1.0);
            let mut top = 0.0f32;
            for _ in 0..90 {
                p.next(32, &mut y);
                top = y[0].iter().fold(top, |m, x| m.max(x.abs()));
            }
            p.off(k);
            for _ in 0..20 {
                p.next(32, &mut y);
            }
            assert!(top.is_finite() && top > 0.0, "{} {k}", ALL[m].name);
            (low, high) = (low.min(top), high.max(top));
        }
        println!(
            "{:18} {}〜{} の {} 鍵  最大値のひらき {:.1} dB",
            ALL[m].name,
            keys[0],
            keys[keys.len() - 1],
            keys.len(),
            20.0 * (high / low).log10()
        );
        for _ in 0..45_000 {
            p.next(32, &mut y);
        }
        let left = y[0].iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(left < high * 1.0e-3, "{} {left} {high}", ALL[m].name);
    });
}
/// さわりは弦の上だけで起きる。三味線は開放弦だけ、琵琶はどこを押さえてもさわる
#[test]
fn buzz_stays_on_the_string() {
    let sound = |name: &str, key: u8, buzz: bool| {
        let mut m = *ALL.iter().find(|m| m.name == name).unwrap();
        if !buzz {
            m.buzz = (0.0, 0.0);
        }
        let mut p = Player::new(m, 48_000.0);
        p.room = 0.0;
        p.on(key, 0.8);
        let mut all = Vec::new();
        for _ in 0..600 {
            let mut y = [[0.0; 32]; 2];
            p.next(32, &mut y);
            all.extend_from_slice(&y[0]);
        }
        all
    };
    for (name, key, buzzes) in [
        ("shamisen", 47, true),
        ("shamisen", 49, false),
        ("shamisen", 52, false),
        ("biwa", 40, true),
        ("biwa", 43, true),
        ("sitar", 48, true),
    ] {
        let (with, without) = (sound(name, key, true), sound(name, key, false));
        assert_eq!(with != without, buzzes, "{name} {key}");
    }
}
/// 止めた後は、新しく作ったときと同じ音になる
#[test]
fn reset_forgets_everything() {
    each(|m| {
        let take = |p: &mut Player, key: u8| {
            p.on(key, 0.8);
            let mut all = Vec::new();
            for _ in 0..300 {
                let mut y = [[0.0; 32]; 2];
                p.next(32, &mut y);
                all.extend_from_slice(&y[0]);
            }
            all
        };
        let mut used = Player::new(ALL[m], 48_000.0);
        let keys = used.keys();
        let (first, second) = (keys[3], keys[keys.len() / 2]);
        take(&mut used, first);
        used.reset();
        let again = take(&mut used, second);
        let new = take(&mut Player::new(ALL[m], 48_000.0), second);
        assert!(again == new, "{}", ALL[m].name);
    });
}
/// 鳴り終わりかけの鍵を弾き直しても、押さえたままの別の音は消えない
#[test]
fn a_repeat_does_not_steal_a_held_string() {
    let m = *ALL.iter().find(|m| m.name == "classical-guitar").unwrap();
    let mut p = Player::new(m, 48_000.0);
    let mut y = [[0.0; 32]; 2];
    p.on(67, 0.7);
    p.next(32, &mut y);
    p.off(67);
    p.on(69, 0.7);
    p.next(32, &mut y);
    p.on(67, 0.7);
    p.next(32, &mut y);
    assert!(p.rings(69) && p.rings(67));
}
/// 触れて止める雑音は、聞こえなくなったら 0 になる。極端に小さい値が残ると、計算が遅くなり続ける
#[test]
fn the_click_ends() {
    let mut p = Player::new(ALL[0], 48_000.0);
    p.on(60, 0.9);
    let mut y = [[0.0; 32]; 2];
    for _ in 0..3000 {
        p.next(32, &mut y);
    }
    assert_eq!(p.click, 0.0);
}
/// さわりは、低いサンプルレートでも音が際限なく大きくならない
#[test]
fn buzz_is_stable_at_low_rates() {
    each(|m| {
        if ALL[m].buzz.1 == 0.0 {
            return;
        }
        for rate in [22_050.0, 32_000.0] {
            let mut p = Player::new(ALL[m], rate);
            p.room = 0.0;
            for k in p.keys() {
                p.reset();
                p.on(k, 1.0);
                let mut y = [[0.0; 32]; 2];
                for _ in 0..200 {
                    p.next(32, &mut y);
                    let top = y[0].iter().fold(0.0f32, |m, x| m.max(x.abs()));
                    assert!(top < 1.0, "{} {rate} {k} {top}", ALL[m].name);
                }
            }
        }
    });
}
/// どの鍵も、まわりの 7 鍵の中央値から大きく外れない。左右の音は足さず、強さどうしを足す（足すと、逆向きの波が消し合って見誤る）
#[test]
fn keys_are_even() {
    each(|m| {
        let rate = 48_000.0;
        let keys = Player::new(ALL[m], rate).keys();
        let level: Vec<f32> = keys
            .iter()
            .map(|&key| {
                // 2 本組の弦は、弾くたびにうなり方が変わる。3 回の平均で比べる
                let once = |force: f32| {
                    let mut p = Player::new(ALL[m], rate);
                    p.room = 0.0;
                    p.on(key, force);
                    let (mut y, mut sum) = ([[0.0; 32]; 2], 0.0);
                    for _ in 0..600 {
                        p.next(32, &mut y);
                        sum += y.iter().flatten().map(|x| x * x).sum::<f32>();
                    }
                    10.0 * sum.log10()
                };
                [0.4, 0.6, 0.8].map(once).iter().sum::<f32>() / 3.0
            })
            .collect();
        let most = (0..level.len())
            .map(|i| {
                let mut near = level[i.saturating_sub(3)..(i + 4).min(level.len())].to_vec();
                near.sort_by(f32::total_cmp);
                (level[i] - near[near.len() / 2]).abs()
            })
            .fold(0.0, f32::max);
        println!("{:18} {most:.1} dB", ALL[m].name);
        assert!(most < 6.0, "{} {most}", ALL[m].name);
    });
}
