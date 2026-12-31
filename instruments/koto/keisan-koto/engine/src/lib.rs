//! 箏を、弦・柱・胴の寸法と重さから計算する。録音は使わない
pub mod body;
pub mod koto;
pub mod press;
pub mod string;
pub use koto::Koto;
