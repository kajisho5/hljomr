//! 録音を使わないグランドピアノ。弦・ハンマー・響板・部屋を、すべて式から計算する
#![forbid(unsafe_code)]
pub mod conv;
pub mod design;
mod grand;
mod hammer;
pub mod keys;
pub use grand::{Build, Grand};
