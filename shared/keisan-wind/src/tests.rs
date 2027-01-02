use crate::bore::{self, C, Gate, Piece};
use crate::engine::{Make, Mouth, Player, Shape, Touch};
use crate::makes::ALL;
use std::f64::consts::TAU;

/// 楽器ごとに分けて、同時に調べる
fn each(f: impl Fn(Make) + Sync) {
    std::thread::scope(|s| {
        for k in 0..4 {
            let f = &f;
            s.spawn(move || ALL.iter().skip(k).step_by(4).for_each(|m| f(*m)));
        }
    });
}
fn sound(p: &mut Player, seconds: f64, rate: f64, sizes: &[usize]) -> Vec<f32> {
    let (mut out, end) = (Vec::new(), (seconds * rate) as usize);
    let mut i = 0;
    while out.len() < end {
        let n = sizes[i % sizes.len()].min(end - out.len());
        let mut y = [[0.0; 32]; 2];
        p.next(n, &mut y);
        out.extend_from_slice(&y[0][..n]);
        i += 1;
    }
    out
}
fn middle(m: &Make) -> u8 {
    (m.keys.0 + m.keys.1) / 2
}
fn size(x: &[f32]) -> f32 {
    (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()
}

/// 教科書どおりの管：片方が閉じた筒は 1:3:5、円すいと、両方が開いた筒は 1:2:3
#[test]
fn textbook() {
    let ratio = |pieces: &[Piece], gate: Gate| -> [f64; 2] {
        let w: Vec<f64> = bore::modes(pieces, gate, false, 2.0, 1500.0, 5, None)
            .iter()
            .map(|m| m.w / TAU)
            .collect();
        [w[1] / w[0], w[2] / w[0]]
    };
    let near = |a: [f64; 2], b: [f64; 2], by: f64| {
        assert!(
            a.iter().zip(b).all(|(a, b)| (a / b - 1.0).abs() < by),
            "{a:?} {b:?}"
        )
    };
    // 太い筒。細い筒では、壁のねばりで低い音ほど遅く伝わり、比が 2% ほどずれる
    let tube = [Piece {
        long: 0.6,
        wide: 0.02,
        hole: None,
    }];
    near(ratio(&tube, Gate::Closed), [3.0, 5.0], 0.01);
    near(ratio(&tube, Gate::Open { mass: 1.0 }), [2.0, 3.0], 0.01);
    // 先の方まで、ほとんど切り取られていない円すい
    let cone: Vec<Piece> = (0..200)
        .map(|i| Piece {
            long: 0.003,
            wide: 0.02 * (i as f64 + 0.5) / 200.0 + 2.0e-4,
            hole: None,
        })
        .collect();
    near(ratio(&cone, Gate::Closed), [2.0, 3.0], 0.03);
}

/// 管から取り出した共鳴を足し合わせると、もとの入口の響きやすさに 2 dB 以内で戻る
#[test]
fn modes_rebuild_the_tube() {
    let tube = [Piece {
        long: 0.6,
        wide: 0.007,
        hole: None,
    }];
    let unit = bore::RHO * C / (std::f64::consts::PI * 0.007f64.powi(2));
    let all = bore::modes(&tube, Gate::Closed, false, 2.0, 4000.0, 40, None);
    for m in &all[..5] {
        let want = bore::look(m.w, &tube, false).size() / unit;
        let got: f64 = all
            .iter()
            .map(|n| n.push * n.fall / (n.fall * n.fall + (m.w - n.w).powi(2)))
            .sum();
        assert!((got / want - 1.0).abs() < 0.2, "{got} {want}");
    }
}

#[test]
fn blocks_do_not_matter() {
    each(|m| {
        let run = |sizes: &[usize]| {
            let mut p = Player::new(m, 48_000.0);
            p.on(middle(&m), 0.7);
            let mut all = sound(&mut p, 0.3, 48_000.0, sizes);
            p.on(middle(&m) + 2, 0.5);
            all.extend(sound(&mut p, 0.2, 48_000.0, sizes));
            p.off(middle(&m) + 2);
            p.off(middle(&m));
            all.extend(sound(&mut p, 0.2, 48_000.0, sizes));
            all
        };
        let (a, b) = (run(&[32]), run(&[7, 32, 1, 19]));
        // 鍵の切り替えは、区切りのどこで来ても同じ時刻になる
        let most = a
            .iter()
            .zip(&b)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max);
        let top = a.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(most < 1.0e-3 * top, "{} {most} {top}", m.name);
    });
}

/// いちばん強く吹いても、どの鍵も大きくなりすぎず、離すと消える
#[test]
fn stays_bounded_and_stops() {
    each(|m| {
        let mut p = Player::new(m, 48_000.0);
        for (i, key) in p.keys().into_iter().enumerate() {
            p.reset();
            p.room = 0.0;
            p.on(key, 1.0);
            let loud = sound(&mut p, 0.4, 48_000.0, &[32]);
            let top = loud.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(
                top.is_finite() && top > 0.01 && top < 4.0,
                "{} {key} {top}",
                m.name
            );
            if i % 4 != 0 {
                continue;
            }
            // 低い金管は、管に残った音が 1 秒ほど続く
            p.off(key);
            let after = sound(&mut p, 2.5, 48_000.0, &[32]);
            assert!(
                size(&after[112_000..]) < 1.0e-3 * size(&loud[9_600..]),
                "{} {key} {} {}",
                m.name,
                size(&after[112_000..]),
                size(&loud[9_600..])
            );
        }
    });
}

#[test]
fn reset_forgets_everything() {
    each(|m| {
        let mut p = Player::new(m, 48_000.0);
        p.on(middle(&m), 0.6);
        let a = sound(&mut p, 0.3, 48_000.0, &[32]);
        p.on(middle(&m) + 1, 0.9);
        sound(&mut p, 0.1, 48_000.0, &[32]);
        p.reset();
        p.on(middle(&m), 0.6);
        let b = sound(&mut p, 0.3, 48_000.0, &[32]);
        assert!(a == b, "{}", m.name);
    });
}

/// 振れる金属の舌は、息を吹かなければ、管とやり取りしても力を増やさない。1 サンプルの長さが違っても同じ
#[test]
fn free_reeds_do_not_make_energy() {
    for m in ALL
        .iter()
        .filter(|m| matches!(m.mouth, Mouth::Tongue { .. }))
    {
        let mut still = *m;
        if let Mouth::Tongue { blow, .. } = &mut still.mouth {
            *blow = (0.0, 0.0);
        }
        let mut p = Player::new(still, 48_000.0);
        for key in p.keys() {
            p.reset();
            p.room = 0.0;
            p.on(key, 1.0);
            let x = sound(&mut p, 0.5, 48_000.0, &[32]);
            assert!(size(&x[19_200..]) <= size(&x[..4_800]), "{} {key}", m.name);
        }
    }
}

/// 1 本で 1 音の楽器の、中くらいの強さの音の高さ。5 鍵ごとに、0.7 秒後に調べる
#[test]
fn pitch() {
    let all = std::sync::Mutex::new((0, Vec::new()));
    each(|m| {
        if m.many {
            return;
        }
        let mut p = Player::new(m, 48_000.0);
        for key in p.keys().into_iter().step_by(5) {
            p.reset();
            p.on(key, 0.6);
            sound(&mut p, 0.7, 48_000.0, &[32]);
            let mut all = all.lock().unwrap();
            all.0 += 1;
            if p.drift().abs() > 30.0 {
                all.1.push((m.name, key, p.drift()));
            }
        }
    });
    let all = all.into_inner().unwrap();
    assert!(
        all.1.len() * 20 <= all.0,
        "{} / {} {:?}",
        all.1.len(),
        all.0,
        all.1
    );
}

/// つないだ音のほとんどが、次の音の高さになる
#[test]
fn slurs() {
    each(|m| {
        if !["clarinet", "flute", "trumpet", "trombone"].contains(&m.name) {
            return;
        }
        let (bad, count) = crate::slurs(&mut Player::new(m, 48_000.0), &[-7, 2, 12]);
        assert!(
            bad.len() * 10 <= count,
            "{} {} / {count}",
            m.name,
            bad.len()
        );
    });
}

/// つないだ音に移るとき、ぷつっと鳴らない。1 サンプルでの飛びを、のばした所と比べる。直す前は 190 倍を超えた
#[test]
fn slurs_do_not_click() {
    let step = |x: &[f32]| {
        x.windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max)
    };
    for (name, from, to) in [
        ("soprano-saxophone", 61, 63),
        ("english-horn", 63, 65),
        ("clarinet", 62, 63),
        ("bass-flute", 48, 49),
        ("alto-trombone", 52, 54),
        ("flugelhorn", 58, 60),
    ] {
        let m = *ALL.iter().find(|m| m.name == name).unwrap();
        let mut p = Player::new(m, 48_000.0);
        p.room = 0.0;
        for (a, b) in [(from, to), (to, from)] {
            p.reset();
            p.on(a, 0.6);
            let before = sound(&mut p, 0.8, 48_000.0, &[32]);
            p.on(b, 0.6);
            let after = sound(&mut p, 0.8, 48_000.0, &[32]);
            let calm = step(&before[24_000..]).max(step(&after[24_000..]));
            let turn = (after[0] - before[before.len() - 1])
                .abs()
                .max(step(&after[..480]));
            assert!(turn < 2.5 * calm, "{name} {a} {b} {turn} {calm}");
        }
    }
}

/// 鳴らない管の息の雑音を、隣の鍵より大きく増幅しない
#[test]
fn noise_is_not_boosted() {
    each(|m| {
        let all = Player::new(m, 48_000.0).levels();
        for (i, w) in all.windows(2).enumerate() {
            let far = (w[1] / w[0]).log2().abs();
            assert!(far < 4.0, "{} {i} {far}", m.name);
        }
    });
}

/// どの鍵の管にも、鍵の高さの共鳴がある。サンプルレートが違っても同じ
#[test]
fn every_key_has_its_resonance() {
    each(|m| {
        if matches!(m.shape, Shape::Box { .. }) {
            return;
        }
        for rate in [48_000.0, 96_000.0] {
            let p = Player::new(m, rate);
            for key in p.keys() {
                let all = p.waves(key);
                let off = all.iter().map(|w| (w - 1.0).abs()).fold(f32::MAX, f32::min);
                // 基音の山が低くなだらかな低い鍵では、波の進み方で決めた高さと、山の頂上が少しずれる
                assert!(off < 0.03, "{} {key} {off}", m.name);
            }
        }
    });
}

/// 隣の鍵の管より、急に短くならない。穴が入口に近いと、穴のまわりだけの響きに合わせて、管がどこまでも短くなる
#[test]
fn tubes_shorten_step_by_step() {
    each(|m| {
        if !matches!(m.shape, Shape::Holes { .. }) {
            return;
        }
        let p = Player::new(m, 48_000.0);
        let long = |key| -> f32 { p.show(key).split(' ').nth(1).unwrap().parse().unwrap() };
        for pair in p.keys().windows(2) {
            let share = long(pair[1]) / long(pair[0]);
            assert!(share > 0.78, "{} {} {share}", m.name, pair[1]);
        }
    });
}

/// 速いサンプルレートでも、同じ高さと大きさで鳴る
#[test]
fn rates_agree() {
    each(|m| {
        let all = [48_000.0, 96_000.0].map(|rate| {
            let mut p = Player::new(m, rate);
            p.room = 0.0;
            let keys = [m.keys.0, middle(&m)];
            keys.map(|key| {
                p.reset();
                p.on(key, 0.6);
                let x = sound(&mut p, 1.0, rate, &[32]);
                20.0 * size(&x[x.len() / 2..]).log10()
            })
        });
        for (a, b) in all[0].iter().zip(all[1]) {
            assert!((a - b).abs() < 3.0, "{} {all:?}", m.name);
        }
    });
}

/// 同じ鍵を弾き直しても、前の音が急に切れない
#[test]
fn a_repeat_does_not_cut() {
    for m in ALL.iter().filter(|m| m.many) {
        let mut p = Player::new(*m, 48_000.0);
        p.room = 0.0;
        p.on(middle(m), 0.6);
        let before = sound(&mut p, 1.0, 48_000.0, &[32]);
        p.on(middle(m), 0.6);
        let after = sound(&mut p, 0.01, 48_000.0, &[32]);
        assert!(size(&after) > 0.3 * size(&before[40_000..]), "{}", m.name);
    }
}

/// のばした音が、揺らしたり高さを直したりしても、同じ形の波をくり返す。雑音が管で響いているだけの音を、鳴ったと数えない
#[test]
fn held_notes_repeat() {
    let all = std::sync::Mutex::new((0, Vec::new()));
    each(|m| {
        let mut p = Player::new(m, 48_000.0);
        // わざと混ぜた息の雑音は、音を出す助けになる分だけ残す。雑音が響いているだけの音なら、これでほとんど消える
        let mut still = Player::new(
            Make {
                noise: 0.1 * m.noise,
                ..m
            },
            48_000.0,
        );
        for key in p.keys().into_iter().step_by(4) {
            let [loud, x] = [&mut p, &mut still].map(|p| {
                p.reset();
                p.room = 0.0;
                p.on(key, 0.6);
                sound(p, 1.5, 48_000.0, &[32])
            });
            let x = &x[33_600..];
            let period = 48_000.0 / (440.0 * ((f32::from(key) - 69.0) / 12.0).exp2());
            let lag = period * (400.0 / period).ceil();
            // ビブラートで高さが動くので、50 ミリ秒ごとに、いちばん合うずらし方で重ねる
            let parts: Vec<f32> = x
                .chunks_exact(2400)
                .map(|x| {
                    ((lag * 0.97) as usize..(lag * 1.03) as usize + 1)
                        .map(|lag| {
                            let both: f32 = x[lag..].iter().zip(x).map(|(a, b)| a * b).sum();
                            both / (size(&x[lag..]) * size(&x[..x.len() - lag]))
                                / (x.len() - lag) as f32
                        })
                        .fold(0.0, f32::max)
                })
                .collect();
            let best = parts.iter().sum::<f32>() / parts.len() as f32;
            let mut all = all.lock().unwrap();
            all.0 += 1;
            if best < 0.85 || size(x) < 0.5 * size(&loud[33_600..]) {
                all.1.push(format!("{} {key} {best:.2}", m.name));
            }
        }
    });
    let (count, bad) = all.into_inner().unwrap();
    assert!(bad.len() * 50 <= count, "{} / {count} {bad:?}", bad.len());
}
/// 音域を切り替える穴が抜け落ちると、いちばん高い鍵が低い音に落ちる。息の雑音しだいで決まる鍵は、ときどき裏返る
#[test]
fn reeds_speak_whatever_the_noise() {
    let cases = [
        ("alto-saxophone", 62, 64), // 雑音で裏返っていた
        ("alto-saxophone", 79, 80), // ここから下は、穴が抜け落ちていた
        ("tenor-saxophone", 74, 75),
        ("soprano-saxophone", 85, 87),
        ("bassoon", 72, 74),
        ("oboe-damore", 85, 88),
    ];
    std::thread::scope(|s| {
        for (name, low, high) in cases {
            s.spawn(move || {
                let m = ALL.iter().find(|m| m.name == name).unwrap();
                for (key, right, all) in Player::new(*m, 48_000.0).hear(0..6, (low, high)) {
                    assert!(
                        right + 2 >= all.len(),
                        "{name} {key}: {right}/{}",
                        all.len()
                    );
                }
            });
        }
    });
}
/// オルガンの風は、弾く強さでも、音の途中でも変わらない。変わると、同じ波がくり返さなくなる
#[test]
fn organ_wind_is_steady() {
    let m = ALL.iter().find(|m| m.name == "pipe-organ").unwrap();
    for (key, right, all) in Player::new(*m, 48_000.0).hear(0..6, (60, 64)) {
        assert!(right + 1 >= all.len(), "{key}: {right}/{}", all.len());
    }
    let play = |force: f32| {
        let mut p = Player::new(*m, 48_000.0);
        p.on(60, force);
        sound(&mut p, 1.0, 48_000.0, &[32])
    };
    let (soft, loud) = (size(&play(0.2)), size(&play(0.95)));
    assert!((soft / loud - 1.0).abs() < 0.01, "{soft} {loud}");
}
/// 舌を使うと、息だけより速く立ち上がる。舌を使わない楽器は変わらない
#[test]
fn the_tongue_starts_notes_faster() {
    let rise = |name: &str, key: u8, touch: Touch| {
        let m = ALL.iter().find(|m| m.name == name).unwrap();
        let mut p = Player::new(*m, 48_000.0);
        p.touch = touch;
        let (_, right, all) = p.hear(0..3, (key, key)).remove(0);
        assert!(right + 1 >= all.len(), "{name} {touch:?} {right}");
        all.iter().map(|h| h.wait).sum::<f32>() / all.len() as f32
    };
    for (name, key) in [
        ("alto-saxophone", 65),
        ("clarinet", 60),
        ("oboe", 70),
        ("trumpet", 67),
        ("trombone", 58),
    ] {
        let all = [Touch::Breath, Touch::Soft, Touch::Hard].map(|t| rise(name, key, t));
        assert!(all[1] < 0.8 * all[0] && all[2] < all[1], "{name} {all:?}");
    }
    for (name, key) in [("pipe-organ", 60), ("accordion", 65)] {
        assert_eq!(
            rise(name, key, Touch::Breath),
            rise(name, key, Touch::Hard),
            "{name}"
        );
    }
}
/// 同じ音を舌でくり返すと、間に切れ目ができる。息だけでつないだ音にはできない
#[test]
fn the_tongue_separates_repeated_notes() {
    let m = ALL.iter().find(|m| m.name == "trumpet").unwrap();
    let dip = |touch: Touch| {
        let mut p = Player::new(*m, 48_000.0);
        (p.room, p.touch) = (0.0, touch);
        p.on(70, 0.7);
        let before = size(&sound(&mut p, 0.5, 48_000.0, &[32])[14_400..]);
        p.on(72, 0.7);
        let x = sound(&mut p, 0.2, 48_000.0, &[32]);
        let low = x.chunks(240).map(size).fold(f32::MAX, f32::min);
        20.0 * (low / before).log10()
    };
    let all = [Touch::Breath, Touch::Soft, Touch::Hard].map(dip);
    assert!(
        all[0] > -6.0 && all[1] < -10.0 && all[2] < all[1],
        "{all:?}"
    );
}
/// 続けて吹いた 2 つの音の間で、大きさがいちばん下がった所 dB。鳴らす前の 0.2 秒と比べる
fn gap(p: &mut Player, move_on: impl Fn(&mut Player)) -> f32 {
    let before = size(&sound(p, 0.5, 48_000.0, &[32])[14_400..]);
    move_on(p);
    let x = sound(p, 0.2, 48_000.0, &[32]);
    let low = x.chunks(240).map(size).fold(f32::MAX, f32::min);
    20.0 * (low / before).log10()
}
/// 舌が当たっている間に次の音が来ても、切れ目は消えない。直す前は消えた
#[test]
fn a_note_during_the_contact_keeps_the_gap() {
    let m = ALL.iter().find(|m| m.name == "trumpet").unwrap();
    for wait in [0, 480] {
        let mut p = Player::new(*m, 48_000.0);
        (p.room, p.touch) = (0.0, Touch::Hard);
        p.on(67, 0.7);
        let low = gap(&mut p, |p| {
            p.on(69, 0.7);
            if wait > 0 {
                sound(p, wait as f64 / 48_000.0, 48_000.0, &[32]);
            }
            p.on(72, 0.7);
        });
        assert!(low < -12.0, "{wait} {low}");
    }
}
/// 押したままの鍵に戻るときは、舌で切り直さない。直す前は切り直した
#[test]
fn letting_go_of_a_key_is_not_a_stroke_of_the_tongue() {
    let m = ALL.iter().find(|m| m.name == "trumpet").unwrap();
    let mut p = Player::new(*m, 48_000.0);
    (p.room, p.touch) = (0.0, Touch::Hard);
    p.on(67, 0.7);
    sound(&mut p, 0.5, 48_000.0, &[32]);
    p.on(69, 0.7);
    let low = gap(&mut p, |p| p.off(69));
    assert!(low > -6.0, "{low}");
}
/// 舌で始めた音の息は、息だけで始めた音より遅く届くことはない。直す前は、低く強い音で遅かった
#[test]
fn the_tongue_is_never_slower_than_breath() {
    each(|m| {
        let p = Player::new(m, 48_000.0);
        for key in p.keys() {
            for force in [0.05, 0.5, 0.95] {
                let all = [Touch::Breath, Touch::Soft, Touch::Hard].map(|t| p.rise(key, force, t));
                assert!(
                    all[1] <= all[0] && all[2] <= all[1],
                    "{} {key} {all:?}",
                    m.name
                );
            }
        }
    });
}
