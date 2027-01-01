//! 全部の楽器で、同じことを確かめる
use crate::{
    engine::{Player, Watch},
    makes::ALL,
};
// 弓は立ち上がりが遅く、手のゆらぎもあるので、1 音を長めに取る
const CALLS: [(f64, u8, f32); 6] = [
    (0.0, 0, 0.9),
    (0.4, 4, 0.4),
    (0.8, 7, 0.7),
    (1.2, 12, 1.0),
    (1.6, 0, 0.6),
    (2.0, 7, 0.0),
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
        let a = play(m, 48_000.0, &[32], 2.7);
        let top = a.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        for sizes in [&[7, 32, 1, 19][..], &[1]] {
            let most = a
                .iter()
                .zip(&play(m, 48_000.0, sizes, 2.7))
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
/// サンプルレートを変えても、音量がそろう。弓の音は 1 つずつ偶然で変わるので、16 の鍵の平均で比べる
#[test]
fn rates() {
    each(|m| {
        let level = |rate: f64| {
            let mut p = Player::new(ALL[m], rate);
            p.room = 0.0;
            let keys = p.keys();
            (0..16)
                .map(|i| {
                    p.reset();
                    p.on(keys[i * (keys.len() - 8) / 15], 0.4 + 0.3 * (i % 3) as f32);
                    let mut out = Vec::new();
                    while (out.len() as f64) < 0.7 * rate {
                        let mut y = [[0.0; 32]; 2];
                        p.next(32, &mut y);
                        out.extend_from_slice(&y[0]);
                    }
                    20.0 * rms(&out[(0.25 * rate) as usize..]).log10()
                })
                .sum::<f32>()
                / 16.0
        };
        let base = level(48_000.0);
        let d = [44_100.0, 96_000.0].map(|r| level(r) - base);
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
/// 音をつないだとき、偶然で音がやせない。レートをわずかに変えると手のゆらぎと弦の細部だけが変わるので、3 通りを比べる
#[test]
fn slurs_do_not_fail_by_chance() {
    each(|m| {
        let all = [48_000.0, 48_001.0, 48_002.0].map(|rate| {
            let x = play(m, rate, &[32], 2.7);
            [0.3, 0.7, 1.1, 1.5, 1.9]
                .map(|t| 20.0 * rms(&x[((t - 0.15) * rate) as usize..(t * rate) as usize]).log10())
        });
        for i in 0..5 {
            let (low, high) = all.iter().fold((f32::MAX, f32::MIN), |(a, b), row| {
                (a.min(row[i]), b.max(row[i]))
            });
            assert!(high - low < 8.0, "{} {i} {low} {high}", ALL[m].name);
        }
    });
}
/// 強く弾いても、大きな滑りは 1 周期に 1 回。弓が速すぎると、つかみ直せずに何度も滑り、音がやせる
#[test]
fn one_slip_in_a_period() {
    each(|m| {
        let rate = 48_000.0;
        let low = ALL[m].strings[0].0 as u8;
        let mut all = Vec::new();
        for up in [2, 5, 9, 12, 14, 17, 19, 22, 24] {
            let mut p = Player::new(ALL[m], rate);
            p.room = 0.0;
            p.on(low + up, 0.83);
            let mut y = [[0.0; 32]; 2];
            for _ in 0..(0.35 * rate) as usize {
                p.next(1, &mut y);
            }
            let period = rate as f32 / (440.0 * ((f32::from(low + up) - 69.0) / 12.0).exp2());
            let (mut slips, mut run, n) = (0, 0, (0.45 * rate) as usize);
            for _ in 0..n {
                p.next(1, &mut y);
                if p.stuck() {
                    slips += usize::from(run as f32 > 0.05 * period);
                    run = 0;
                } else {
                    run += 1;
                }
            }
            all.push(slips as f32 * period / n as f32);
        }
        let mean = all.iter().sum::<f32>() / all.len() as f32;
        println!("{:18} {mean:.2} 回 {all:.2?}", ALL[m].name);
        assert!(mean < 1.25, "{} {all:?}", ALL[m].name);
    });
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
/// 重ねた鍵の片方を離したら、まだ押している鍵の音に戻る
#[test]
fn returns_to_the_held_key() {
    each(|m| {
        let mut p = Player::new(ALL[m], 48_000.0);
        p.room = 0.0;
        let low = ALL[m].strings[0].0 as u8 + 3;
        let mut level = |p: &mut Player, blocks: usize| {
            let mut all = Vec::new();
            for _ in 0..blocks {
                let mut y = [[0.0; 32]; 2];
                p.next(32, &mut y);
                all.extend_from_slice(&y[0]);
            }
            rms(&all[all.len() / 2..])
        };
        p.on(low, 0.7);
        let first = level(&mut p, 900);
        p.on(low + 7, 0.7);
        level(&mut p, 600);
        p.off(low + 7);
        let back = level(&mut p, 1500);
        assert!(back > 0.2 * first, "{} {back} {first}", ALL[m].name);
        p.off(low);
        let end = level(&mut p, 6000);
        assert!(end < 0.05 * first, "{} {end} {first}", ALL[m].name);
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
                    for _ in 0..500 {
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
        assert!(most < 4.0, "{} {most}", ALL[m].name);
    });
}
/// 強く弾いても、すぐに規則正しく滑り始める。力をかけすぎると、弦が弓から離れられず、0.1〜0.3 秒のあいだ荒れる
#[test]
fn starts_clean() {
    each(|m| {
        let rate = 48_000.0;
        let keys = Player::new(ALL[m], rate).keys();
        let mut waits: Vec<f32> = keys
            .iter()
            .step_by(3)
            .map(|&key| {
                let mut p = Player::new(ALL[m], rate);
                (p.room, p.watch) = (0.0, Some(Watch::default()));
                p.on(key, 0.95);
                let mut y = [[0.0; 32]; 2];
                (0..900).for_each(|_| p.next(32, &mut y));
                let w = p.watch.unwrap();
                let tick = w.tick as f32 / 0.6;
                let period = tick / (440.0 * ((f32::from(key) - 69.0) / 12.0).exp2());
                let gaps: Vec<f32> = w
                    .caught
                    .windows(2)
                    .map(|w| (w[1] - w[0]) as f32 / period)
                    .collect();
                gaps.windows(6)
                    .position(|g| g.iter().all(|g| (g - 1.0).abs() < 0.1))
                    .map_or(600.0, |i| w.caught[i] as f32 / tick * 1000.0)
            })
            .collect();
        waits.sort_by(f32::total_cmp);
        let wait = waits[waits.len() / 2];
        println!("{:18} {wait:.0} ms", ALL[m].name);
        assert!(wait < 125.0, "{} {waits:?}", ALL[m].name);
    });
}
