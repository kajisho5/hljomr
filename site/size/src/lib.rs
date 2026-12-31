//! ホームページに書く「100 種類の音の計算の大きさ」を測るためのもの。楽器を選び、弾き、音を受け取るところまでを含む
#![allow(static_mut_refs)] // 1 つのスレッドから、1 つずつしか呼ばない
use grand_engine::Grand;
use keisan_engine::{BANK, Player};

enum Engine {
    Player(Box<Player>),
    Grand(Box<Grand>),
}
static mut ENGINE: Option<Engine> = None;
static mut OUT: [[f32; 32]; 2] = [[0.0; 32]; 2];

#[unsafe(no_mangle)]
pub extern "C" fn make(i: usize, rate: f64) {
    let engine = match BANK.get(i) {
        Some((_, set)) => {
            let mut player = Box::new(Player::new(set));
            player.prepare(rate);
            (player.room, player.extra) = (0.6, set.usual());
            Engine::Player(player)
        }
        None => {
            let mut grand = Box::new(Grand::default());
            grand.prepare(rate);
            (grand.room, grand.resonance) = (0.6, 1.0);
            Engine::Grand(grand)
        }
    };
    unsafe { ENGINE = Some(engine) }
}
#[unsafe(no_mangle)]
pub extern "C" fn note(key: u8, force: f32) {
    match (unsafe { &mut ENGINE }, force > 0.0) {
        (Some(Engine::Player(player)), true) => player.on(key, force, 1.0, 0),
        (Some(Engine::Player(player)), false) => player.off(key, 0),
        (Some(Engine::Grand(grand)), true) => grand.note_on(key, force, 1.0),
        (Some(Engine::Grand(grand)), false) => grand.note_off(key),
        (None, _) => {}
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn next() -> *const f32 {
    unsafe {
        OUT = [[0.0; 32]; 2];
        match &mut ENGINE {
            Some(Engine::Player(player)) => player.next(32, &mut OUT),
            Some(Engine::Grand(grand)) => grand.next(32, &mut OUT),
            None => {}
        }
        OUT.as_ptr().cast()
    }
}
