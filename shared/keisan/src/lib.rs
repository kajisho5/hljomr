//! 録音を使わない楽器のエンジン。音はすべて、楽器ごとの設定（instruments/*/keisan.rs）から計算する
#![forbid(unsafe_code)]
mod body;
mod cycle;
pub mod family;
pub mod live;
mod modal;
mod play;
pub mod set;
pub use play::Player;

/// 全部の楽器。フォルダの名前と設定
pub static BANK: &[(&str, set::Instrument)] = {
    #[allow(unused_imports)]
    use {family::*, set::*};
    include!(concat!(env!("OUT_DIR"), "/bank.rs"))
};
