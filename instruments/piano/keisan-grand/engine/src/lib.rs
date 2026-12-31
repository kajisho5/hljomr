//! 録音を使わないグランドピアノ。弦・ハンマー・響板・部屋を、すべて式から計算する
#![forbid(unsafe_code)]
mod conv;
mod design;
mod grand;
mod hammer;
mod keys;
pub use grand::Grand;
