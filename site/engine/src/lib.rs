//! 100 種類の音と図を、ブラウザで動かす。同じファイルを、音声スレッドと画面の両方で読み込む
#![allow(static_mut_refs)] // どちらのスレッドも自分のメモリを持ち、1 つずつしか呼ばない
#[allow(dead_code)]
mod seat;
use grand_engine::Grand;
use keisan_engine::{BANK, Player};
use keisan_window::{Fingers, open};
use seat::Engine;
use volund::view::at;
use volund::view::piece::{Key, Phase, Touch};
use volund::view::stage::Preview;

const MOST: usize = 4096;
static mut SOUND: [[f32; MOST]; 2] = [[0.0; MOST]; 2];
static mut SHOWN: [f32; MOST / 32] = [0.0; MOST / 32];
static mut PLAY: Option<(Engine, Fingers, f32, f32)> = None;
/// いま掛かっている音量。つまみを動かしたときに段差の音が出ないよう、目標へ少しずつ近づける
static mut GAIN: f32 = 1.0;
/// 手で止めている途中の大きさ。1 なら触れていない
static mut GRAB: f32 = 1.0;
static mut RATE: f32 = 48_000.0;
static mut SEEN: [Option<(usize, Preview)>; 2] = [None, None];
static mut WORDS: Vec<u8> = Vec::new();

fn name(i: usize) -> &'static str {
    BANK.get(i).map_or("piano", |(name, _)| name)
}
fn index(name: &str) -> usize {
    BANK.iter().position(|(id, _)| *id == name).unwrap_or(BANK.len())
}
#[unsafe(no_mangle)]
pub extern "C" fn words(n: usize) -> *mut u8 {
    unsafe {
        WORDS = vec![0; n];
        WORDS.as_mut_ptr()
    }
}
/// words に置いた名前の番号
#[unsafe(no_mangle)]
pub extern "C" fn find() -> usize {
    index(str::from_utf8(unsafe { &WORDS }).unwrap_or(""))
}
/// 最初に見せる高さ、いちばん低い鍵、いちばん高い鍵を、下から 8 ビットずつ
#[unsafe(no_mangle)]
pub extern "C" fn keys(i: usize) -> u32 {
    let (base, (low, high)) = BANK.get(i).map_or((60, (21, 108)), |(_, set)| (set.base as u32, set.keys));
    base | u32::from(low) << 8 | u32::from(high) << 16
}
#[unsafe(no_mangle)]
pub extern "C" fn sound() -> *mut f32 {
    unsafe { SOUND.as_mut_ptr().cast() }
}
#[unsafe(no_mangle)]
pub extern "C" fn shown() -> *mut f32 {
    unsafe { SHOWN.as_mut_ptr() }
}
#[unsafe(no_mangle)]
pub extern "C" fn a_make(i: usize, rate: f64) {
    let (engine, keys) = match BANK.get(i) {
        Some((_, set)) => {
            let mut player = Box::new(Player::new(set));
            player.prepare(rate);
            (player.room, player.extra) = (0.6, set.usual());
            (Engine::Player(player), set.keys)
        }
        None => {
            let mut grand = Box::new(Grand::default());
            grand.prepare(rate);
            (grand.room, grand.resonance) = (0.6, 1.0);
            (Engine::Grand(grand), (21, 108))
        }
    };
    unsafe { (PLAY, GAIN, GRAB, RATE) = (Some((engine, Fingers::new(keys), 1.0, 1.0)), 1.0, 1.0, rate as f32) }
}
/// つまみの値。窓が示す数のまま受け取る
#[unsafe(no_mangle)]
pub extern "C" fn a_set(touch: f32, extra: f32, room: f32, output: f32, bypass: bool) {
    let Some((engine, _, t, gain)) = (unsafe { &mut PLAY }) else { return };
    (*t, *gain) = ((touch * 0.01).exp2(), if bypass { 0.0 } else { 10f32.powf(output / 20.0) });
    match engine {
        Engine::Grand(grand) => (grand.room, grand.resonance) = (room * 0.01, extra * 0.01),
        Engine::Player(player) => (player.room, player.extra) = (room * 0.01, extra * 0.01),
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn a_note(key: u8, force: f32) {
    let Some((engine, fingers, touch, _)) = (unsafe { &mut PLAY }) else { return };
    if force > 0.0 {
        let_go(engine);
        fingers.on(key, force, 0);
        match engine {
            Engine::Grand(grand) => grand.note_on(key, force, *touch),
            Engine::Player(player) => player.on(key, force, *touch, 0),
        }
    } else {
        fingers.off(key, 0);
        match engine {
            Engine::Grand(grand) => grand.note_off(key),
            Engine::Player(player) => player.off(key, 0),
        }
    }
}
/// 音程を曲げる量（半音）
#[unsafe(no_mangle)]
pub extern "C" fn a_bend(half: f32) {
    if let Some((Engine::Player(player), ..)) = unsafe { &mut PLAY } {
        player.bend = half;
    }
}
/// ピアノのペダル。0 で上げ、1 で踏みきる
#[unsafe(no_mangle)]
pub extern "C" fn a_pedal(depth: f32) {
    if let Some((Engine::Grand(grand), ..)) = unsafe { &mut PLAY } {
        grand.pedal(depth);
    }
}
/// 鳴っている物を手でつかんで止める。0.08 秒で小さくし、そのあと揺れと部屋の響きを消す
#[unsafe(no_mangle)]
pub extern "C" fn a_grab() {
    unsafe { GRAB = GRAB.min(0.999) }
}
fn let_go(engine: &mut Engine) {
    if unsafe { GRAB } < 1.0 {
        unsafe { GRAB = 1.0 }
        if let Engine::Player(player) = engine {
            player.reset();
        }
    }
}
/// n は 32 の倍数
#[unsafe(no_mangle)]
pub extern "C" fn a_run(n: usize) {
    let Some((engine, fingers, _, gain)) = (unsafe { &mut PLAY }) else { return };
    for block in 0..n.min(MOST) / 32 {
        let mut y = [[0.0; 32]; 2];
        match engine {
            Engine::Grand(grand) => grand.next(32, &mut y),
            Engine::Player(player) => player.next(32, &mut y),
        }
        unsafe {
            for i in 0..32 {
                GAIN += (*gain - GAIN) * 0.003;
                if GRAB < 1.0 {
                    GRAB = (GRAB - 1.0 / (0.08 * RATE)).max(0.0);
                }
                for c in 0..2 {
                    SOUND[c][block * 32 + i] = y[c][i] * GAIN * GRAB;
                }
            }
            SHOWN[block] = fingers.show();
            if GRAB <= 0.0 {
                let_go(engine);
            }
        }
    }
}
/// words に置いた図で、窓を開く。同じ楽器のまま大きさだけを変えるときは、つまみの値を引き継ぐ
#[unsafe(no_mangle)]
pub extern "C" fn w_open(w: usize, i: usize, dark: bool, zoom: f32) {
    let svg: &'static str = String::from_utf8(unsafe { std::mem::take(&mut WORDS) }).unwrap_or_default().leak();
    let (title, keys, usual) = BANK.get(i).map_or(("Keisan Grand", (21, 108), 1.0), |(_, set)| (set.name, set.keys, set.usual()));
    let mut seen = Preview::new(seat::info(title, seat::extra(name(i)), usual), open(svg, keys), dark, zoom);
    unsafe {
        if let Some((was, old)) = &SEEN[w]
            && *was == i
        {
            seen.carry(old);
        }
        SEEN[w] = Some((i, seen));
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn w_wide(w: usize) -> usize {
    unsafe { SEEN[w].as_ref().map_or(0, |(_, w)| w.size().0) }
}
#[unsafe(no_mangle)]
pub extern "C" fn w_tall(w: usize) -> usize {
    unsafe { SEEN[w].as_ref().map_or(0, |(_, w)| w.size().1) }
}
#[unsafe(no_mangle)]
pub extern "C" fn w_hear(w: usize, n: usize, rate: f32) {
    unsafe {
        if let Some((_, w)) = &mut SEEN[w] {
            w.hear([SOUND[0][..n].to_vec(), SOUND[1][..n].to_vec()], rate, vec![SHOWN[..n / 32].to_vec()]);
        }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn w_step(w: usize, seconds: f32) {
    unsafe {
        if let Some((_, w)) = &mut SEEN[w] {
            w.step(seconds);
        }
    }
}
/// phase は 0 から順に、上を通る、押す、動かす、離す、外れる。
/// 上の帯の音色名は、選べる音色が 1 つだけで一覧も出せないので、触れても何もしない
#[unsafe(no_mangle)]
pub extern "C" fn w_touch(w: usize, phase: u32, x: f32, y: f32, from_x: f32, from_y: f32, taps: u32) {
    let phase = [Phase::Over, Phase::Down, Phase::Move, Phase::Up, Phase::Leave][phase.min(4) as usize];
    let start = if matches!(phase, Phase::Over | Phase::Down) { (x, y) } else { (from_x, from_y) };
    if start.1 < 44.0 && start.0 < 540.0 && phase != Phase::Leave {
        return;
    }
    if let Some((_, w)) = unsafe { &mut SEEN[w] } {
        w.touch(&Touch { phase, at: at(x, y), from: at(from_x, from_y), turn: at(0.0, 0.0), taps, fine: false });
    }
}
/// 文字はその番号、ほかのキーは 1 から順に。使ったら 1
#[unsafe(no_mangle)]
pub extern "C" fn w_key(w: usize, code: u32) -> bool {
    const KEYS: [Key; 11] = [Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End, Key::Tab, Key::Enter, Key::Escape, Key::Backspace, Key::Delete];
    let key = match code {
        1..=11 => Some(KEYS[code as usize - 1]),
        _ => char::from_u32(code).map(Key::Char),
    };
    key.is_some_and(|key| unsafe { &mut SEEN[w] }.as_mut().is_some_and(|(_, w)| w.key(key)))
}
/// 数字を打ち込んでいる途中か
#[unsafe(no_mangle)]
pub extern "C" fn w_writes(w: usize) -> bool {
    unsafe { SEEN[w].as_ref() }.is_some_and(|(_, w)| w.is_writing())
}
/// つまみの値。0 から順に Touch、Ring など、Room、Output、Bypass
#[unsafe(no_mangle)]
pub extern "C" fn w_value(w: usize, i: usize, n: usize) -> f32 {
    let id = ["touch", seat::extra(name(i)).0, "room", "volund.output", "volund.bypass"][n.min(4)];
    unsafe { SEEN[w].as_ref() }.and_then(|(_, w)| w.value(id)).unwrap_or(0.0) as f32
}
/// 変わらなければ 0。色の並びは、ブラウザに合わせて RGBA にする
#[unsafe(no_mangle)]
pub extern "C" fn w_paint(w: usize) -> *const u32 {
    static mut KEPT: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
    unsafe {
        let Some((_, seen)) = &mut SEEN[w] else { return std::ptr::null() };
        let (pixels, painted) = seen.paint();
        let rgba = &mut KEPT[w];
        if painted == 0 && rgba.len() == pixels.len() {
            return std::ptr::null();
        }
        rgba.clear();
        rgba.extend(pixels.iter().map(|p| 0xff00_0000 | (p & 0xff) << 16 | p & 0xff00 | p >> 16 & 0xff));
        rgba.as_ptr()
    }
}
