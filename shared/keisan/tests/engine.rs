//! 全部の楽器に、同じ検査をかける
use keisan_engine::{BANK, Player, live::Way, set::Sound};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

thread_local!(static COUNT: Cell<Option<usize>> = const { Cell::new(None) });
struct Counting;
// メモリの確保を数えるだけで、実際の仕事は System に任せる
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get().map(|n| n + 1)));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let _ = COUNT.try_with(|c| c.set(c.get().map(|n| n + 1)));
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static COUNTING: Counting = Counting;

fn player(i: usize, rate: f64) -> Player {
    let mut p = Player::new(&BANK[i].1);
    p.prepare(rate);
    p
}
/// 左右の音を、block サンプルずつ計算する
fn run(p: &mut Player, frames: usize, block: usize) -> Vec<[f32; 2]> {
    let mut all = Vec::with_capacity(frames);
    while all.len() < frames {
        let n = block.min(frames - all.len());
        let mut y = [[0.0; 32]; 2];
        p.next(n, &mut y);
        all.extend((0..n).map(|i| [y[0][i], y[1][i]]));
    }
    all
}
fn peak(x: &[[f32; 2]]) -> f32 {
    x.iter().flatten().fold(0.0, |a, b| a.max(b.abs()))
}
/// 4 つのスレッドで全部の楽器を調べ、失敗した楽器をまとめて出す
fn each(test: impl Fn(usize, &str) + Sync) {
    let next = AtomicUsize::new(0);
    let failed = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while let Some((name, _)) = BANK.get(next.fetch_add(1, Relaxed)) {
                    let i = BANK.iter().position(|(one, _)| one == name).unwrap();
                    if catch_unwind(AssertUnwindSafe(|| test(i, name))).is_err() {
                        failed.lock().unwrap().push(*name);
                    }
                }
            });
        }
    });
    let failed = failed.into_inner().unwrap();
    assert!(failed.is_empty(), "失敗した楽器：{failed:?}");
}

#[test]
fn covers_every_instrument_except_the_piano() {
    assert_eq!(BANK.len(), 99);
    for (name, set) in BANK {
        assert!(
            set.keys.0 < set.keys.1 && set.name.starts_with("Keisan "),
            "{name}"
        );
        assert!((set.keys.0..=set.keys.1).contains(&set.base), "{name}");
    }
}
#[test]
fn block_size_does_not_change_the_sound() {
    each(|i, name| {
        let play = |block: usize| {
            let mut p = player(i, 48_000.0);
            let base = BANK[i].1.base;
            p.bend = 0.4;
            p.on(base, 0.8, 1.0, 0);
            let mut all = run(&mut p, 3001, block);
            p.on(base + 3, 0.4, 1.0, 0);
            all.extend(run(&mut p, 5003, block));
            p.off(base, 0);
            all.extend(run(&mut p, 9000, block));
            all
        };
        let (a, b, c) = (play(32), play(7), play(1));
        assert!(peak(&a) > 0.003, "{name} が鳴らない");
        assert!(a == b && a == c, "{name}：区切り方で音が変わる");
    });
}
#[test]
fn loud_chords_stay_in_range_at_every_rate() {
    each(|i, name| {
        for rate in [44_100.0, 96_000.0, 192_000.0] {
            let mut p = player(i, rate);
            let (low, high) = BANK[i].1.keys;
            (p.room, p.extra, p.wheel) = (2.0, 2.0, 1.0);
            for key in (low..=high).step_by(3) {
                p.on(key, 1.0, 1.0, 0);
            }
            let x = run(&mut p, (0.12 * rate) as usize, 32);
            assert!(
                x.iter().flatten().all(|x| x.is_finite() && x.abs() <= 1.0),
                "{name} {rate}"
            );
            assert!(peak(&x) > 0.02, "{name} {rate}");
        }
    });
}
#[test]
fn sampling_rate_keeps_the_level() {
    each(|i, name| {
        let level = |rate: f64| {
            let mut p = player(i, rate);
            p.extra = if BANK[i].1.held() { 0.0 } else { 1.0 };
            p.room = 0.0; // 部屋の響きは雑音から作るので、1 つの高さだけを比べると差が出る
            p.on(BANK[i].1.base, 0.7, 1.0, 0);
            let x = run(&mut p, (0.6 * rate) as usize, 32);
            10.0 * (x.iter().flatten().map(|x| f64::from(x * x)).sum::<f64>() / x.len() as f64)
                .log10()
        };
        let (a, b) = (level(48_000.0), level(96_000.0));
        assert!(
            (a - b).abs() < 1.5,
            "{name}：48 kHz {a:.1} dB、96 kHz {b:.1} dB"
        );
    });
}
#[test]
fn notes_are_in_tune() {
    each(|i, name| {
        let set = &BANK[i].1;
        let noisy = match set.sound {
            Sound::Strike(_) => true,
            Sound::Live(recipe) => {
                recipe.way() == Way::Strike && !["handpan", "electric-piano"].contains(&name)
            }
            _ => false,
        };
        if noisy || !set.open.keys.is_empty() {
            return; // 音の高さがはっきりしない楽器と、いつも鳴る弦を持つ楽器は除く
        }
        for key in [set.base, set.base + 5] {
            let mut p = player(i, 48_000.0);
            p.extra = if set.held() { 0.0 } else { 1.0 };
            p.room = 0.0;
            p.on(key, 0.7, 1.0, 0);
            run(&mut p, 24_000, 32);
            let x = run(&mut p, 24_000, 32);
            let hz = 440.0 * ((f64::from(key) - 69.0) / 12.0).exp2();
            // 倍音の列に最もよく合う高さを探す
            let fit = |cents: f64| {
                (1..7)
                    .map(|k| {
                        let w = std::f64::consts::TAU * hz * (cents / 1200.0).exp2() * f64::from(k)
                            / 48_000.0;
                        let (mut re, mut im) = (0.0, 0.0);
                        for (t, x) in x.iter().enumerate() {
                            let window =
                                0.5 - 0.5 * (std::f64::consts::TAU * t as f64 / 24_000.0).cos();
                            let v = f64::from(x[0]) * window;
                            re += v * (w * t as f64).cos();
                            im += v * (w * t as f64).sin();
                        }
                        re.hypot(im)
                    })
                    .sum::<f64>()
            };
            let best = (-20..=20)
                .map(|c| f64::from(c) * 4.0)
                .max_by(|a, b| fit(*a).total_cmp(&fit(*b)))
                .unwrap();
            assert!(
                best.abs() <= 16.0,
                "{name} の {key} が {best} セントずれている"
            );
        }
    });
}
#[test]
fn playing_does_not_touch_the_heap() {
    each(|i, name| {
        let mut p = player(i, 48_000.0);
        let (low, high) = BANK[i].1.keys;
        let mut y = [[0.0; 32]; 2];
        COUNT.set(Some(0));
        for t in 0..900 {
            let key = low + (t % usize::from(high - low)) as u8;
            if t % 5 == 0 {
                p.on(key, 0.9, 1.0, 0)
            }
            if t % 7 == 0 {
                p.off(key, 0)
            }
            if t == 700 {
                p.cut(None, None)
            }
            p.next(32, &mut y);
        }
        p.reset();
        let count = COUNT.replace(None);
        assert_eq!(count, Some(0), "{name}：演奏中にメモリを確保した");
    });
}
#[test]
fn cut_and_reset_make_it_silent() {
    each(|i, name| {
        let base = BANK[i].1.base;
        let mut p = player(i, 48_000.0);
        p.on(base, 1.0, 1.0, 0);
        run(&mut p, 9600, 32);
        p.reset();
        assert_eq!(
            peak(&run(&mut p, 4800, 32)),
            0.0,
            "{name}：最初の状態に戻らない"
        );
        // 範囲の外の鍵とチャンネルは無視する
        for (key, channel) in [(0, 0), (127, 0), (255, 0), (base, 16), (base, 255)] {
            p.on(key, 1.0, 1.0, channel);
            p.off(key, channel);
            p.cut(Some(channel), Some(key));
        }
        assert_eq!(
            peak(&run(&mut p, 4800, 32)),
            0.0,
            "{name}：範囲の外で鳴った"
        );
    });
}
#[test]
fn channels_hold_the_same_key_separately() {
    each(|i, name| {
        let base = BANK[i].1.base;
        let tail = |second: bool| {
            let mut p = player(i, 48_000.0);
            p.room = 0.0;
            p.on(base, 0.8, 1.0, 0);
            if second {
                p.on(base, 0.8, 1.0, 1)
            }
            run(&mut p, 4800, 32);
            p.off(base, 0);
            run(&mut p, 19_200, 32);
            peak(&run(&mut p, 9600, 32))
        };
        if BANK[i].1.held() {
            assert!(
                tail(false) < 0.2 * tail(true),
                "{name}：ほかのチャンネルが押さえている鍵が離れた"
            );
        }
    });
}
fn rms(x: &[[f32; 2]]) -> f64 {
    let sum: f64 = x.iter().flatten().map(|x| f64::from(x * x)).sum();
    10.0 * (sum / x.len() as f64 + 1.0e-20).log10()
}
#[test]
fn long_notes_keep_the_open_strings_ringing() {
    each(|i, name| {
        let set = &BANK[i].1;
        if set.open.keys.is_empty() || !set.held() {
            return;
        }
        let mut p = player(i, 48_000.0);
        (p.room, p.extra) = (0.0, 0.0);
        p.on(set.base, 0.8, 1.0, 0);
        run(&mut p, 7 * 48_000, 32);
        let before = rms(&run(&mut p, 24_000, 32));
        run(&mut p, 48_000, 32);
        let after = rms(&run(&mut p, 24_000, 32));
        assert!(
            (before - after).abs() < 1.0,
            "{name}：{before:.1} → {after:.1} dB"
        );
    });
}
#[test]
fn cut_stops_everything_but_the_room() {
    each(|i, name| {
        let mut p = player(i, 48_000.0);
        p.room = 0.0;
        p.on(BANK[i].1.base, 1.0, 1.0, 0);
        run(&mut p, 24_000, 32);
        p.cut(None, None);
        run(&mut p, 24_000, 32); // 胴の響きが終わるまで
        assert_eq!(
            peak(&run(&mut p, 4800, 32)),
            0.0,
            "{name}：止めても鳴っている"
        );
    });
}
#[test]
fn a_short_closed_hit_stops_the_open_hat() {
    let i = BANK.iter().position(|(name, _)| *name == "hi-hat").unwrap();
    let after = |frames: usize| {
        let mut p = player(i, 48_000.0);
        p.room = 0.0;
        p.on(74, 0.9, 1.0, 0);
        run(&mut p, 9600, 32);
        p.off(74, 0);
        p.on(62, 0.3, 1.0, 0);
        run(&mut p, frames, 32);
        p.off(62, 0);
        run(&mut p, 14_400 - frames, 32);
        rms(&run(&mut p, 4800, 32))
    };
    let (short, long) = (after(960), after(14_400));
    assert!(
        (short - long).abs() < 1.0,
        "短く打つと {short:.1} dB、押さえ続けると {long:.1} dB"
    );
}
#[test]
fn reset_repeats_the_same_sound() {
    each(|i, name| {
        let mut p = player(i, 48_000.0);
        let mut play = || {
            p.on(BANK[i].1.base, 0.8, 1.0, 0);
            let mut all = run(&mut p, 6000, 32);
            p.off(BANK[i].1.base, 0);
            all.extend(run(&mut p, 3000, 32));
            p.reset();
            all
        };
        assert!(play() == play(), "{name}：最初の状態に戻すと、違う音になる");
    });
}
#[test]
fn vibrato_can_be_added_to_every_sustained_instrument() {
    each(|i, name| {
        if !BANK[i].1.held() {
            return;
        }
        let play = |extra: f32| {
            let mut p = player(i, 48_000.0);
            p.extra = extra;
            p.on(BANK[i].1.base, 0.8, 1.0, 0);
            run(&mut p, 48_000, 32)
        };
        assert!(
            play(0.0) != play(2.0),
            "{name}：Vibrato を動かしても変わらない"
        );
    });
}
/// 打ち直すと、鳴っていた揺れが land の分だけ弱まる。弱く打ち直して、前の揺れの残りを見る
#[test]
fn striking_again_damps_the_ringing_plate() {
    let i = BANK
        .iter()
        .position(|(name, _)| *name == "cymbals")
        .unwrap();
    let after = |again: bool| {
        let mut p = player(i, 48_000.0);
        p.room = 0.0;
        p.on(60, 1.0, 1.0, 0);
        run(&mut p, 24_000, 32);
        if again {
            p.on(60, 0.05, 1.0, 0);
        }
        run(&mut p, 2400, 32);
        rms(&run(&mut p, 4800, 32))
    };
    let change = after(true) - after(false);
    assert!(
        (-3.0..-1.0).contains(&change),
        "打ち直しで {change:.1} dB。設計は -1.9 dB"
    );
}
/// 太鼓の高さの下がり方が、サンプルレートで変わらない
#[test]
fn drum_glide_does_not_depend_on_the_rate() {
    let i = BANK
        .iter()
        .position(|(name, _)| *name == "bass-drum")
        .unwrap();
    let crossings = |rate: f64| -> Vec<f64> {
        let mut p = player(i, rate);
        p.room = 0.0;
        p.on(BANK[i].1.base, 1.0, 1.0, 0);
        let x = run(&mut p, (0.3 * rate) as usize, 32);
        // 高い音を除いてから、下から上へ 0 を通る時刻を並べる
        let w = 1.0 - (-std::f64::consts::TAU * 90.0 / rate).exp();
        let (mut a, mut b, mut c, mut out) = (0.0, 0.0, 0.0, Vec::new());
        for (t, x) in x.iter().enumerate() {
            let old = c;
            a += w * (f64::from(x[0]) - a);
            b += w * (a - b);
            c += w * (b - c);
            if old < 0.0 && c >= 0.0 {
                out.push(1000.0 * t as f64 / rate);
            }
        }
        out
    };
    let (a, b) = (crossings(48_000.0), crossings(192_000.0));
    // 打った瞬間の細かい揺れを除き、揺れ 1 回の長さで比べる。音が出るまでの遅れには左右されない
    let [a, b] = [a, b].map(|x| {
        let x: Vec<f64> = x.into_iter().filter(|t| *t > 5.0).collect();
        x.windows(2)
            .take(6)
            .map(|w| w[1] - w[0])
            .collect::<Vec<_>>()
    });
    let most = a
        .iter()
        .zip(&b)
        .map(|(a, b)| (a / b - 1.0).abs())
        .fold(0.0, f64::max);
    assert!(
        a.len() == 6 && most < 0.04,
        "ずれ {:.1} %\n{a:.1?}\n{b:.1?}",
        100.0 * most
    );
}
/// 知らせた長さのあとには、聞こえる音が残っていない
#[test]
fn tail_covers_the_longest_ringing() {
    for name in [
        "tam-tam",
        "vibraphone",
        "zither",
        "violin",
        "hi-hat",
        "koto",
        "oud",
        "double-bass",
        "handpan",
    ] {
        let i = BANK.iter().position(|(one, _)| *one == name).unwrap();
        for extra in [1.0, 2.0] {
            let mut p = player(i, 44_100.0);
            p.extra = extra;
            let key = BANK[i].1.base;
            p.on(key, 1.0, 1.0, 0);
            let first = rms(&run(&mut p, 44_100, 32));
            p.off(key, 0);
            let tail = p.tail(extra);
            assert!((2.0..200.0).contains(&tail), "{name}：{tail:.0} 秒");
            run(&mut p, (tail * 44_100.0) as usize, 32);
            let left = rms(&run(&mut p, 4410, 32));
            assert!(
                left < first - 60.0,
                "{name}：{tail:.0} 秒のあとに {left:.1} dB 残る（はじめ {first:.1} dB）"
            );
        }
    }
}
/// 曲げてから弾くと、はじめから曲げた高さで鳴る。その間に音を計算していなくても変わらない
#[test]
fn a_koto_is_pressed_before_it_is_plucked() {
    let i = BANK.iter().position(|(name, _)| *name == "koto").unwrap();
    let play = |early: bool| {
        let mut p = player(i, 48_000.0);
        p.room = 0.0;
        p.bend = 2.0;
        if early {
            run(&mut p, 32, 32);
        }
        p.on(62, 0.8, 1.0, 0);
        run(&mut p, 2400, 32)
    };
    assert!(play(true) == play(false));
}

/// ピッチベンドは、鳴っている全部の音に掛かる
#[test]
fn bending_moves_every_sounding_note() {
    each(|i, name| {
        let set = &BANK[i].1;
        let Sound::Live(recipe) = set.sound else {
            return;
        };
        if recipe.way() == Way::Strike && !["handpan", "electric-piano"].contains(&name) {
            return; // 音の高さがはっきりしない
        }
        let mut p = player(i, 48_000.0);
        p.extra = if set.held() { 0.0 } else { 1.0 };
        p.room = 0.0;
        let keys = [set.base, set.base + 6]; // 7 つ上は、ギターの開放弦と重なる
        for key in keys {
            p.on(key, 0.7, 1.0, 0);
            run(&mut p, 480, 32); // 弓は、ほぼ同時に押した音だけを和音にする
        }
        run(&mut p, 9600, 32);
        p.bend = 2.0;
        run(&mut p, 9600, 32);
        let x = run(&mut p, 24_000, 32);
        for key in keys {
            let level = |bend: f64| {
                let w = std::f64::consts::TAU / 48_000.0
                    * 440.0
                    * ((f64::from(key) - 69.0 + bend) / 12.0).exp2();
                let (mut re, mut im) = (0.0, 0.0);
                for (t, x) in x.iter().enumerate() {
                    let window = 0.5 - 0.5 * (std::f64::consts::TAU * t as f64 / 24_000.0).cos();
                    let v = f64::from(x[0]) * window;
                    re += v * (w * t as f64).cos();
                    im += v * (w * t as f64).sin();
                }
                20.0 * re.hypot(im).log10()
            };
            let (moved, stayed) = (level(2.0), level(0.0));
            assert!(
                moved > stayed + 10.0, // つられて鳴る開放弦は曲がらない
                "{name} の {key}：曲げた高さ {moved:.1} dB、元の高さ {stayed:.1} dB"
            );
        }
    });
}

/// 寸法から組み立てる楽器は、置いた範囲の全部の鍵で鳴り、鳴り終わると計算を休む
#[test]
fn built_instruments_sound_on_every_key_and_then_rest() {
    each(|i, name| {
        let set = &BANK[i].1;
        if !matches!(set.sound, Sound::Live(_)) {
            return;
        }
        let mut p = player(i, 48_000.0);
        p.room = 0.0;
        for key in set.keys.0..=set.keys.1 {
            p.on(key, 0.8, 1.0, 0);
            let loud = peak(&run(&mut p, 19_200, 32));
            p.reset();
            assert!(loud > 0.003, "{name} の {key} が鳴らない（{loud}）");
        }
        p.extra = 0.05;
        p.on(set.base, 0.8, 1.0, 0);
        run(&mut p, 9600, 32);
        p.off(set.base, 0);
        let rests = (0..60).any(|_| peak(&run(&mut p, 24_000, 32)) == 0.0);
        assert!(rests, "{name}：鳴り終わっても計算を続ける");
    });
}
/// 胴の中で打ち消し合う高さに当たった鍵だけが、小さく聞こえてはいけない
#[test]
fn neighbouring_keys_are_equally_loud() {
    each(|i, name| {
        if !["cello", "viola", "erhu", "accordion", "lute"].contains(&name) {
            return;
        }
        let (low, high) = BANK[i].1.keys;
        let mut p = player(i, 48_000.0);
        let loud: Vec<f64> = (low..=high).map(|key| alone(&mut p, key, 0.0)).collect();
        for (k, pair) in loud.windows(2).enumerate() {
            let step = (pair[1] - pair[0]).abs();
            assert!(
                step < 5.0,
                "{name} の {} と次の鍵の差が {step:.1} dB",
                usize::from(low) + k
            );
        }
    });
}
/// 音程を曲げた先で、その高さの鍵より飛び出したり引っ込んだりしてはいけない
#[test]
fn a_bent_key_is_as_loud_as_the_key_it_reaches() {
    each(|i, name| {
        if !["viola-da-gamba", "erhu", "viola", "classical-guitar"].contains(&name) {
            return;
        }
        let (low, high) = BANK[i].1.keys;
        let mut p = player(i, 48_000.0);
        for key in low..=high - 2 {
            let (bent, there) = (alone(&mut p, key, 2.0), alone(&mut p, key + 2, 0.0));
            let step = (bent - there).abs();
            assert!(
                step < 7.0,
                "{name} の {key} を 2 半音上げると、その高さの鍵との差が {step:.1} dB"
            );
        }
    });
}
/// 1 つの鍵を、部屋の響きなしで 0.6 秒鳴らした大きさ（dB）
fn alone(p: &mut Player, key: u8, bend: f32) -> f64 {
    p.cut(None, None);
    (p.room, p.bend) = (0.0, bend);
    p.on(key, 0.7, 1.0, 0);
    let x = run(p, 28_800, 32);
    let heard = (0..2).map(|c| heard(x.iter().map(|x| f64::from(x[c]))));
    10.0 * heard.sum::<f64>().log10()
}
/// 48 kHz の音の、ITU-R BS.1770 の重みを付けたエネルギー
fn heard(x: impl Iterator<Item = f64>) -> f64 {
    let mut a = [0.0; 4];
    let mut b = [0.0; 4];
    x.map(|x| {
        let y = 1.53512485958697 * x - 2.69169618940638 * a[0]
            + 1.19839281085285 * a[1]
            + 1.69065929318241 * a[2]
            - 0.73248077421585 * a[3];
        a = [x, a[0], y, a[2]];
        let z = y - 2.0 * b[0] + b[1] + 1.99004745483398 * b[2] - 0.99007225036621 * b[3];
        b = [y, b[0], z, b[2]];
        z * z
    })
    .sum()
}
