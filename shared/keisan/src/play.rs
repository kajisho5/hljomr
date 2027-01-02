//! 楽器 1 つを鳴らす。鍵の出し入れ、胴、部屋をまとめる。演奏中にメモリを確保しない
use crate::body::{Ear, db, sounds};
use crate::cycle::{Bank, Bend};
use crate::live::{Hand, Live};
use crate::modal::{Course, Group, hush, open, run, zeros};
use crate::set::{Instrument, Shape, Sound, Strike};
use grand_engine::conv::{Conv, HEAD};
use grand_engine::design::room;
use koto_engine::Koto;

const CHECK: usize = 512; // 聞こえなくなった音を止める間隔

/// 部屋の響きの大きさ。離した直後の響きが、弾いた音より 15 dB ほど小さくなる
const ROOM: f32 = 0.085;

enum Tone {
    Modal(Vec<Course>),
    Cycle(Bank),
    Koto(Box<Koto>),
    Live(Box<dyn Live>),
}
/// これより小さい音しか出していなければ、計算を休む（−120 dB）
const FAINT: f32 = 1.0e-6;
pub struct Player {
    set: &'static Instrument,
    rate: f32,
    tone: Option<Tone>,
    open: Vec<Group>,
    choking: bool,  // 閉じたシンバルを打ったあと、開いて打つまで
    ringing: usize, // つられて鳴る弦が、まだ鳴っている残りの検査回数
    body: Option<Conv>,
    hall: Option<Conv>,
    count: usize,
    asleep: bool,       // 何も鳴っていないので、計算を休んでいる（Live だけ）
    loud: f32,          // 前の CHECK からあとの、音の最大値
    held: [u16; 128],   // 鍵ごとの、押しているチャンネル
    owners: [u16; 128], // 鳴っている音を弾いたチャンネル
    level: f32,
    hall_size: f32,
    pub gain: f32, // 抑える前に掛ける倍率。ふつうは 1
    pub room: f32,
    pub extra: f32, // 余韻の長さ、またはビブラート。標準の値は Instrument::usual
    pub bend: f32,  // 半音
    pub wheel: f32,
}

/// 0.9 までは何もしない。それを超えた分だけなめらかに抑え、1 を超えない
fn guard(x: f32) -> f32 {
    let over = x.abs() - 0.9;
    if over <= 0.0 {
        x
    } else {
        (0.9 + 0.1 * (over / 0.1).tanh()).copysign(x)
    }
}

/// 右寄りの入口へ入れる割合。低い鍵ほど左に寄る
fn aside(place: f32) -> f32 {
    0.3 + 0.4 * place
}

impl Player {
    pub fn new(set: &'static Instrument) -> Player {
        Player {
            set,
            rate: 48_000.0,
            tone: None,
            open: Vec::new(),
            choking: false,
            ringing: 0,
            body: None,
            hall: None,
            count: 0,
            asleep: true,
            loud: 0.0,
            held: [0; 128],
            owners: [0; 128],
            level: 1.0,
            hall_size: ROOM,
            gain: 1.0,
            room: 0.6,
            extra: set.usual(),
            bend: 0.0,
            wheel: 0.0,
        }
    }
    pub fn latency(&self) -> usize {
        match self.set.sound {
            Sound::Koto | Sound::Live(_) => 0, // 胴を畳み込みで計算しないので、遅れない
            _ => HEAD,
        }
    }
    pub fn prepare(&mut self, rate: f64) {
        let set = self.set;
        self.rate = rate as f32;
        self.level = (0.11 * db(set.trim)) as f32;
        self.hall_size = ROOM * set.hall;
        if let Sound::Koto = set.sound {
            let mut koto = Box::new(Koto::default());
            koto.prepare(rate);
            self.tone = Some(Tone::Koto(koto));
            self.reset();
            return;
        }
        if let Sound::Live(recipe) = set.sound {
            self.tone = Some(Tone::Live(recipe.start(rate)));
            self.reset();
            return;
        }
        let seed = set
            .name
            .bytes()
            .fold(7u64, |a, b| a.wrapping_mul(131).wrapping_add(b.into()))
            & 0xffff;
        let shape = sounds(&set.body, seed, rate);
        let ear = Ear::new(&shape, rate);
        let (low, high) = set.keys;
        let modal = |make: &dyn Fn(u8, &Ear) -> Course| {
            Tone::Modal(
                (low..=high)
                    .map(|key| {
                        let place = f32::from(key - low) / f32::from((high - low).max(1));
                        let mut course = make(key, &ear.facing(f64::from(aside(place)), rate));
                        course.place = place;
                        course
                    })
                    .collect(),
            )
        };
        self.tone = Some(match &set.sound {
            Sound::Pluck(p) => modal(&|key, ear| Course::pluck(p, set.base, key, ear, seed, rate)),
            Sound::Strike(s) => {
                let zeros = match s.shape {
                    Shape::Skin { .. } => zeros(30.0),
                    _ => Vec::new(),
                };
                modal(&|key, ear| Course::strike(s, set.base, key, ear, &zeros, seed, rate))
            }
            Sound::Cycle(c) => Tone::Cycle(Bank::new(c, set.keys, set.base, &ear, seed, rate)),
            Sound::Koto | Sound::Live(_) => unreachable!("上で用意した"),
        });
        self.open = open(set.open.keys, rate);
        self.body = Some(Conv::new(&shape));
        self.hall = Some(Conv::new(&room(rate)));
        self.reset();
    }
    pub fn reset(&mut self) {
        for key in 0..128 {
            self.silence(key);
        }
        match &mut self.tone {
            Some(Tone::Modal(courses)) => courses.iter_mut().for_each(Course::reset),
            Some(Tone::Cycle(bank)) => bank.reset(),
            Some(Tone::Koto(koto)) => koto.reset(),
            Some(Tone::Live(live)) => live.reset(),
            None => {}
        }
        self.choking = false;
        self.body
            .iter_mut()
            .chain(&mut self.hall)
            .for_each(Conv::reset);
        hush(&mut self.open);
        (self.ringing, self.count) = (0, 0);
        (self.asleep, self.loud) = (true, 0.0);
        (self.bend, self.wheel) = (0.0, 0.0);
    }
    fn silence(&mut self, key: usize) {
        (self.held[key], self.owners[key]) = (0, 0);
        let at = key.checked_sub(self.set.keys.0.into());
        match &mut self.tone {
            Some(Tone::Modal(courses)) => {
                if let Some(course) = at.and_then(|i| courses.get_mut(i)) {
                    course.stop();
                }
            }
            Some(Tone::Cycle(bank)) => bank.stop(key),
            Some(Tone::Koto(koto)) => koto.cut(key as u8),
            Some(Tone::Live(live)) => live.cut(key as u8),
            None => {}
        }
    }
    /// force は 0〜1。touch は、弱い音から強い音までの広がり方（1 が標準）
    pub fn on(&mut self, key: u8, force: f32, touch: f32, channel: u8) {
        let (low, high) = self.set.keys;
        let Some(bit) = 1u16
            .checked_shl(channel.into())
            .filter(|_| (low..=high).contains(&key))
        else {
            return;
        };
        let k = usize::from(key);
        self.owners[k] = if self.held[k] == 0 {
            bit
        } else {
            self.owners[k] | bit
        };
        self.held[k] |= bit;
        let force = force.clamp(0.0, 1.0).powf(touch);
        let force = force + (0.75 - force) * self.set.flat as f32;
        match &mut self.tone {
            Some(Tone::Modal(courses)) => {
                let course = &mut courses[k - usize::from(low)];
                course.held = true;
                course.hit(force, self.rate);
                self.choking = course.closed;
            }
            Some(Tone::Cycle(bank)) => bank.on(k, force),
            Some(Tone::Koto(koto)) => {
                koto.bend = self.bend; // 押してから弾く
                koto.on(key, force);
            }
            Some(Tone::Live(live)) => {
                live.on(key, force);
                self.asleep = false;
            }
            None => {}
        }
        self.ringing = self.after();
    }
    pub fn off(&mut self, key: u8, channel: u8) {
        let k = usize::from(key);
        let Some(bit) = 1u16.checked_shl(channel.into()).filter(|_| k < 128) else {
            return;
        };
        // 同じ鍵を、ほかのチャンネルがまだ押さえていれば、離さない
        if self.held[k] & bit == 0 {
            return;
        }
        self.held[k] &= !bit;
        if self.held[k] == 0 {
            self.release(k);
        }
    }
    /// 弾いた音がどれも止まってから、つられて鳴る弦が消えるまでの検査回数
    fn after(&self) -> usize {
        usize::from(!self.open.is_empty()) * (8.0 * self.rate) as usize / CHECK
    }
    fn sounding(&self) -> bool {
        match &self.tone {
            Some(Tone::Modal(courses)) => courses.iter().any(|c| c.on),
            Some(Tone::Cycle(bank)) => bank.busy(),
            Some(Tone::Koto(koto)) => koto.busy(),
            Some(Tone::Live(live)) => live.busy(),
            None => false,
        }
    }
    /// 鍵を離してから 80 dB 下がるまでの秒数。extra は、これから使う値
    pub fn tail(&self, extra: f32) -> f64 {
        const DROP: f64 = 9.21; // ln(10^4)
        let room = 2.5;
        let open = if self.open.is_empty() { 0.0 } else { 8.0 };
        let own = match &self.tone {
            Some(Tone::Modal(courses)) => {
                let slowest = courses.iter().map(|c| c.slowest).fold(f64::MAX, f64::min);
                DROP / slowest * f64::from(extra.clamp(0.05, 2.0))
            }
            Some(Tone::Live(live)) => live.tail(extra),
            Some(Tone::Koto(koto)) => DROP / koto.slowest() * f64::from(extra.clamp(0.05, 2.0)),
            _ => 1.5,
        };
        own + open + room
    }
    fn release(&mut self, k: usize) {
        match &mut self.tone {
            Some(Tone::Modal(courses)) => {
                if let Some(c) = k
                    .checked_sub(self.set.keys.0.into())
                    .and_then(|i| courses.get_mut(i))
                {
                    c.held = false;
                }
            }
            Some(Tone::Cycle(bank)) => bank.off(k),
            Some(Tone::Live(live)) => live.off(k as u8),
            Some(Tone::Koto(_)) => {} // 箏には止める仕組みがない。指を離しても鳴り続ける
            None => {}
        }
    }
    /// 強制的に音を止める。チャンネルを指定したら、そのチャンネルが弾いた鍵だけ
    pub fn cut(&mut self, channel: Option<u8>, key: Option<u8>) {
        let mask = channel.map_or(u16::MAX, |c| 1u16.checked_shl(c.into()).unwrap_or(0));
        for k in (0..128).filter(|&k| key.is_none_or(|key| usize::from(key) == k)) {
            if channel.is_some() && self.owners[k] & mask == 0 {
                continue;
            }
            self.held[k] &= !mask;
            self.owners[k] &= !mask;
            if self.owners[k] == 0 {
                self.silence(k);
            } else if self.held[k] == 0 {
                self.release(k);
            }
        }
        if !self.sounding() {
            hush(&mut self.open);
            self.ringing = 0;
            match &mut self.tone {
                Some(Tone::Koto(koto)) => koto.hush(),
                Some(Tone::Live(live)) => live.hush(),
                _ => {}
            }
        }
    }
    /// 32 サンプルまで
    pub fn next(&mut self, n: usize, out: &mut [[f32; 32]; 2]) {
        let mut at = 0;
        while at < n {
            // 途中で変わる値は、数えたサンプルが 32 の倍数のときだけ更新する。区切り方で音が変わらない
            if self.count.is_multiple_of(32)
                && let Some(Tone::Modal(courses)) = &mut self.tone
            {
                courses.iter_mut().filter(|c| c.on).for_each(Course::tune);
            }
            let part = (n - at).min(32 - self.count % 32);
            let mut y = [[0.0; 32]; 2];
            self.part(part, &mut y);
            for (out, y) in out.iter_mut().zip(&y) {
                out[at..at + part].copy_from_slice(&y[..part]);
            }
            at += part;
            self.count += part;
            if self.count.is_multiple_of(CHECK) {
                // 音を止めるかどうかは、ここだけで決める。区切り方で時刻が変わらない
                match &mut self.tone {
                    Some(Tone::Modal(courses)) => courses
                        .iter_mut()
                        .filter(|c| c.on)
                        .for_each(|c| c.check(2.0e-5)),
                    Some(Tone::Cycle(bank)) => bank.check(),
                    Some(Tone::Live(live)) => {
                        if !self.asleep && self.loud < FAINT && !live.busy() {
                            live.dry();
                            self.asleep = true;
                        }
                        self.loud = 0.0;
                    }
                    Some(Tone::Koto(_)) | None => {}
                }
                if self.sounding() {
                    self.ringing = self.after();
                } else if self.ringing > 0 {
                    self.ringing -= 1;
                    if self.ringing == 0 {
                        hush(&mut self.open);
                    }
                }
            }
        }
    }
    fn part(&mut self, n: usize, out: &mut [[f32; 32]; 2]) {
        if let Some(Tone::Koto(koto)) = &mut self.tone {
            (koto.bend, koto.extra) = (self.bend, self.extra);
            koto.room = self.room * self.set.hall;
            koto.next(n, out);
            for x in out.iter_mut().flat_map(|out| &mut out[..n]) {
                *x = guard(*x * self.level * self.gain);
            }
            return;
        }
        if let Some(Tone::Live(live)) = &mut self.tone {
            if self.asleep {
                return; // out は 0 のまま
            }
            let held = self.set.held();
            let hand = Hand {
                bend: self.bend,
                extra: self.extra + if held { 1.5 * self.wheel } else { 0.0 },
                room: self.room * self.set.hall,
            };
            live.next(hand, n, out);
            for x in out.iter_mut().flat_map(|out| &mut out[..n]) {
                self.loud = self.loud.max((*x * self.level).abs());
                *x = guard(*x * self.level * self.gain);
            }
            return;
        }
        let (Some(tone), Some(body), Some(hall)) = (&mut self.tone, &mut self.body, &mut self.hall)
        else {
            return;
        };
        let mut bus = [[0.0f32; 32]; 2];
        let mut all = [0.0f32; 32];
        match tone {
            Tone::Modal(courses) => {
                // 余韻の量を、減り方の足し引きに直す
                let ring = 1.0 / self.extra.clamp(0.05, 2.0) - 1.0;
                // 閉じたシンバルを打つと、開いた音は止まる
                for c in courses.iter_mut().filter(|c| c.on) {
                    let mut y = [[0.0; 32]; 3];
                    let choke = if self.choking && !c.closed {
                        60.0 / self.rate
                    } else {
                        0.0
                    };
                    c.next(n, self.bend, ring, choke, &mut y);
                    let right = aside(c.place);
                    for i in 0..n {
                        bus[0][i] += y[0][i] * (1.0 - right) + y[1][i];
                        bus[1][i] += y[0][i] * right + y[2][i];
                        all[i] += y[0][i];
                    }
                }
            }
            Tone::Cycle(bank) => {
                let mut y = [[0.0; 32]; 3];
                if bank.busy() {
                    let vibrato = self.extra + 1.5 * self.wheel;
                    bank.next(
                        n,
                        Bend {
                            high: self.bend,
                            vibrato,
                        },
                        &mut y,
                    );
                }
                for i in 0..n {
                    bus[0][i] += 0.5 * y[0][i];
                    bus[1][i] += 0.5 * y[0][i];
                }
                all = y[0];
            }
            Tone::Koto(_) | Tone::Live(_) => {} // 上で計算した
        }
        if self.ringing > 0 {
            let mut y = [[0.0; 32]; 3];
            run(&mut self.open, &all[..n], (0.0, 0.0, 1.0), &mut y);
            let gain = self.set.open.gain as f32;
            for i in 0..n {
                bus[0][i] += 0.5 * gain * y[0][i];
                bus[1][i] += 0.5 * gain * y[0][i];
            }
        }
        if let Sound::Strike(Strike {
            tremolo: (hz, deep),
            ..
        }) = self.set.sound
            && deep > 0.0
        {
            for i in 0..n {
                let t = (self.count + i) as f64 * hz / f64::from(self.rate);
                let x = 1.0 - (deep * (0.5 - 0.5 * (std::f64::consts::TAU * t).cos())) as f32;
                bus.iter_mut().for_each(|b| b[i] *= x);
            }
        }
        let mut near = [[0.0f32; 32]; 2];
        body.next(&bus, n, &mut near);
        let mut far = [[0.0f32; 32]; 2];
        hall.next(&near, n, &mut far);
        for c in 0..2 {
            for i in 0..n {
                out[c][i] = guard(
                    (near[c][i] + self.room * self.hall_size * far[c][i]) * self.level * self.gain,
                );
            }
        }
    }
}
