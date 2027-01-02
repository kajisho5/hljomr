//! 寸法から組み立てた楽器の受け口。弦・弓・打つ物・管の計算は、隣のフォルダ（keisan-pluck など）にある
use std::fmt;

const DROP: f64 = 9.21; // ln(10^4)。80 dB 下がるまで

/// 演奏中に変わる値
#[derive(Clone, Copy)]
pub struct Hand {
    pub bend: f32,  // 半音
    pub extra: f32, // 余韻の長さ、またはビブラートの深さ。1 が標準
    pub room: f32,
}
/// 鳴らせる状態の楽器。胴と部屋の響きも含む。演奏中にメモリを確保しない
pub trait Live: Send {
    fn on(&mut self, key: u8, force: f32);
    fn off(&mut self, key: u8);
    /// key の音をすぐに止める
    fn cut(&mut self, key: u8);
    /// 弾いていない弦と胴の揺れを消す。部屋の響きは残す
    fn hush(&mut self);
    /// 部屋の響きを消す
    fn dry(&mut self);
    fn reset(&mut self);
    fn busy(&self) -> bool;
    /// 鍵を離してから 80 dB 下がるまでの秒数
    fn tail(&self, extra: f32) -> f64;
    fn next(&mut self, hand: Hand, n: usize, out: &mut [[f32; 32]; 2]);
}
/// 楽器の寸法。使う計算だけがプラグインに入るように、種類ごとの分岐ではなく、ここから直接呼ぶ
pub trait Recipe: Sync {
    fn start(&self, rate: f64) -> Box<dyn Live>;
    /// 押さえている間だけ鳴る楽器なら、ビブラートの標準の値。鳴り終わるのを待つ楽器では None
    fn shaken(&self) -> Option<f32>;
    /// 鳴らし方
    fn way(&self) -> Way;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Pluck,
    Bow,
    Strike,
}
impl fmt::Debug for dyn Recipe {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self.way())
    }
}

impl Recipe for keisan_pluck::engine::Make {
    fn start(&self, rate: f64) -> Box<dyn Live> {
        let mut p = keisan_pluck::engine::Player::new(*self, rate);
        p.together = true;
        Box::new(p)
    }
    fn shaken(&self) -> Option<f32> {
        None
    }
    fn way(&self) -> Way {
        Way::Pluck
    }
}
impl Recipe for keisan_bow::engine::Make {
    fn start(&self, rate: f64) -> Box<dyn Live> {
        let mut p = keisan_bow::engine::Player::new(*self, rate);
        p.together = true;
        Box::new(p)
    }
    fn shaken(&self) -> Option<f32> {
        Some(1.0)
    }
    fn way(&self) -> Way {
        Way::Bow
    }
}
impl Recipe for keisan_strike::engine::Make {
    fn start(&self, rate: f64) -> Box<dyn Live> {
        Box::new(keisan_strike::engine::Player::new(*self, rate))
    }
    fn shaken(&self) -> Option<f32> {
        None
    }
    fn way(&self) -> Way {
        Way::Strike
    }
}

/// 同じ名前の関数を、そのまま呼ぶ
macro_rules! same {
    () => {
        fn on(&mut self, key: u8, force: f32) {
            self.on(key, force);
        }
        fn off(&mut self, key: u8) {
            self.off(key);
        }
        fn cut(&mut self, key: u8) {
            self.cut(key);
        }
        fn dry(&mut self) {
            self.dry();
        }
        fn reset(&mut self) {
            self.reset();
        }
        fn busy(&self) -> bool {
            self.busy()
        }
    };
}
impl Live for keisan_pluck::engine::Player {
    same!();
    fn hush(&mut self) {
        self.hush();
    }
    fn tail(&self, extra: f32) -> f64 {
        DROP / self.slowest() * f64::from(extra.clamp(0.05, 2.0))
    }
    fn next(&mut self, hand: Hand, n: usize, out: &mut [[f32; 32]; 2]) {
        (self.bend, self.extra, self.room) = (hand.bend, hand.extra, hand.room);
        self.next(n, out);
    }
}
impl Live for keisan_bow::engine::Player {
    same!();
    fn hush(&mut self) {
        self.hush();
    }
    fn tail(&self, _: f32) -> f64 {
        0.3 + DROP / self.slowest()
    }
    fn next(&mut self, hand: Hand, n: usize, out: &mut [[f32; 32]; 2]) {
        (self.bend, self.vibrato, self.room) = (hand.bend, hand.extra, hand.room);
        self.next(n, out);
    }
}
impl Live for keisan_strike::engine::Player {
    same!();
    fn hush(&mut self) {} // 揺れるのは打った物だけ
    fn tail(&self, extra: f32) -> f64 {
        DROP / self.slowest() * f64::from(extra.clamp(0.05, 2.0))
    }
    fn next(&mut self, hand: Hand, n: usize, out: &mut [[f32; 32]; 2]) {
        (self.bend, self.extra, self.room) = (hand.bend, hand.extra, hand.room);
        self.next(n, out);
    }
}
