//! 楽器のしくみの図を、VOLUND の窓の部品にする。図は pictures/*.svg、動き方はここで決める。
//! 図は出ている音の大きさと、いま弾いた鍵で動く。どちらも、音の計算には何も返さない
#![forbid(unsafe_code)]

mod picture;

use picture::{Moves, Node, Way};
use std::f32::consts::{PI, TAU};
use volund::view::motion::{Spring, ease, mix};
use volund::view::piece::{Phase, Piece, Sound, Touch};
use volund::view::sheet::{FAINT, GROUND, HINT, INK, Shade, Sheet};
use volund::view::stage::Stage;
use volund::view::{Point, at};

const SIZE: (f32, f32) = (720.0, 400.0);
/// これより長く音が届かなければ、止まったとみなす（秒）。44.1 kHz で 8192 サンプルのバッファより長い
const LATE: f32 = 0.2;

/// 窓へ送る、いちばん新しく弾いた鍵。1 つの数にまとめて送る
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Played {
    key: u8,
    force: f32, // 0〜1
    held: bool, // どれかの鍵を押さえている
    count: u32, // 弾くたびに変わる。1〜63 を回る
}

/// 音声スレッドの側。どの鍵を、どのチャンネルが押さえているか。数え方は、音のエンジンと同じ
#[derive(Clone, Copy, Debug)]
pub struct Fingers {
    keys: (u8, u8),
    held: [u16; 128],
    last: Played,
}

impl Fingers {
    /// keys は、その楽器で鳴る鍵の範囲。ほかの鍵は、音と同じく無視する
    pub const fn new(keys: (u8, u8)) -> Self {
        let last = Played {
            key: 0,
            force: 0.0,
            held: false,
            count: 0,
        };
        Fingers {
            keys,
            held: [0; 128],
            last,
        }
    }
    pub fn on(&mut self, key: u8, force: f32, channel: u8) {
        let inside = (self.keys.0..=self.keys.1).contains(&key) && key < 128;
        let Some(bit) = 1u16.checked_shl(channel.into()).filter(|_| inside) else {
            return;
        };
        self.held[usize::from(key)] |= bit;
        self.last = Played {
            key,
            force,
            held: true,
            count: self.last.count % 63 + 1, // 0 は、まだ何も弾いていない印
        };
    }
    pub fn off(&mut self, key: u8, channel: u8) {
        self.cut(Some(channel), Some(key));
    }
    /// None は、全部のチャンネル、全部の鍵
    pub fn cut(&mut self, channel: Option<u8>, key: Option<u8>) {
        let mask = channel.map_or(u16::MAX, |c| 1u16.checked_shl(c.into()).unwrap_or(0));
        for (i, held) in self.held.iter_mut().enumerate() {
            if key.is_none_or(|key| usize::from(key) == i) {
                *held &= !mask;
            }
        }
        // 押さえている鍵が残っていれば、その中でいちばん高い鍵に戻る
        if self.held[usize::from(self.last.key)] == 0 {
            let high = self.held.iter().rposition(|&held| held != 0);
            self.last.held = high.is_some();
            self.last.key = high.map_or(self.last.key, |i| i as u8);
        }
    }
    /// `[[readout]]` の played に見せる数
    pub fn show(&self) -> f32 {
        self.last.pack()
    }
}

impl Played {
    /// f32 で正確に表せる 21 ビットに収める
    const MOST: f32 = (1u32 << 21) as f32;

    fn pack(&self) -> f32 {
        let force = (self.force.clamp(0.0, 1.0) * 127.0) as u32;
        (u32::from(self.key) | force << 7 | u32::from(self.held) << 14 | (self.count & 63) << 15)
            as f32
    }
    fn unpack(x: f32) -> Self {
        let x = x as u32;
        Played {
            key: (x & 127) as u8,
            force: (x >> 7 & 127) as f32 / 127.0,
            held: x >> 14 & 1 == 1,
            count: x >> 15 & 63,
        }
    }
}

/// 図から窓を作る。keys は、その楽器で鳴る鍵の範囲
pub fn open(svg: &'static str, keys: (u8, u8)) -> Stage {
    let (nodes, spots) = picture::read(svg);
    let ids = spots.iter().map(|spot| spot.id).collect();
    let stops = nodes.iter().find_map(|node| {
        if let Node::Group {
            way:
                Way::Line {
                    stop: Some((stops, _)),
                    ..
                },
            ..
        } = node
        {
            Some(*stops)
        } else {
            None
        }
    });
    Stage {
        size: SIZE,
        spots,
        piece: Box::new(Scene {
            nodes,
            ids,
            now: Now::new(keys, stops.unwrap_or(1)),
        }),
    }
}

struct Scene {
    nodes: Vec<Node>,
    ids: Vec<&'static str>, // turned() に届く値の順
    now: Now,
}

/// 図のどこも同じ値を使う、いまの様子
struct Now {
    keys: (u8, u8),
    stops: u8, // 1 本の弦の上で、指が動く半音の数
    played: Played,
    known: bool,  // 1 度でも弾いた知らせを受け取った
    struck: bool, // このコマで弾いた
    heard: f32,   // 届いた音の大きさ（0〜1）。次の音が届くまで残る
    since: f32,   // 最後に音が届いてからの秒数
    level: f32,
    poke: f32,    // 図を直接つついたときの揺れ
    time: f32,    // 鳴っている間だけ進む秒数。静かになれば、図は止まる
    lift: Spring, // 道具が弦や皮から離れている量。0 で触れている
    bow: Spring,
    swing: Spring, // つるした物の揺れ
    stop: Spring,  // 弦を押さえる所（開放から数えた半音）
    touch: f32,    // −1〜1
    vibrato: f32,
    room: Spring,
    aim: f32,
}

impl Now {
    fn new(keys: (u8, u8), stops: u8) -> Self {
        Now {
            keys,
            stops,
            played: Played {
                key: keys.0.midpoint(keys.1),
                ..Played::default()
            },
            known: false,
            struck: false,
            heard: 0.0,
            since: 0.0,
            level: 0.0,
            poke: 0.0,
            time: 0.0,
            lift: Spring::new(1.0),
            bow: Spring::new(1.0),
            swing: Spring::new(0.0),
            stop: Spring::new(f32::from(stops / 2)),
            touch: 0.0,
            vibrato: 0.0,
            room: Spring::new(0.3),
            aim: 0.3,
        }
    }
    fn hit(&mut self, force: f32) {
        self.struck = true;
        self.lift = Spring::new(0.0);
        self.swing = Spring {
            at: self.swing.at,
            speed: (6.0 + 8.0 * force) * if self.swing.speed < 0.0 { -1.0 } else { 1.0 },
        };
    }
    /// n 個のうち、何番めを弾いているか
    fn active(&self, n: usize) -> usize {
        let (low, high) = self.keys;
        let ratio =
            f32::from(self.played.key.clamp(low, high) - low) / f32::from((high - low).max(1));
        (ratio * (n - 1) as f32).round() as usize
    }
    fn degree(&self) -> u8 {
        self.played.key.saturating_sub(self.keys.0) % 12
    }
    /// 端から数えて i 番めの穴が、ふさがっているか。音が上がるほど、端から順に開く
    fn closed(&self, i: usize, n: usize) -> bool {
        self.played.held && i >= usize::from(self.degree()) * (n + 1) / 12
    }
    /// 3 本のピストンの押し方。C から半音ずつ
    fn valve(&self, i: usize) -> bool {
        const FINGERS: [u8; 12] = [
            0b000, 0b111, 0b101, 0b110, 0b011, 0b001, 0b010, 0b000, 0b110, 0b011, 0b001, 0b010,
        ];
        self.played.held && FINGERS[usize::from(self.played.key % 12)] >> i & 1 == 1
    }
    /// スライドを伸ばす段。C から半音ずつ
    fn slide(&self) -> f32 {
        const STEPS: [u8; 12] = [2, 1, 0, 2, 1, 0, 4, 3, 2, 1, 0, 3];
        f32::from(STEPS[usize::from(self.played.key % 12)])
    }
    fn shake(&self, speed: f32) -> f32 {
        (self.time * speed).sin()
    }
    /// まだ動いていれば true
    fn step(&mut self, seconds: f32) -> bool {
        // 音はホストのバッファごとにまとめて届く。次が届くまでは、そのままの大きさとみなす
        self.since += seconds;
        if self.since > LATE {
            self.heard *= (-seconds / 0.05).exp();
        }
        let goal = self.heard;
        self.poke *= (-seconds / 0.35).exp();
        let goal = goal.max(self.poke);
        self.level += (goal - self.level)
            * (1.0 - (-seconds / if goal > self.level { 0.012 } else { 0.09 }).exp());
        if self.level < 0.004 {
            self.level = 0.0;
        } else {
            self.time = (self.time + seconds) % 3600.0;
        }
        let mut moving = self.level > 0.0;
        moving |= self.lift.swing(1.0, 2.6, 0.12, 0.002, seconds);
        moving |= self.bow.go(
            if self.played.held { 0.0 } else { 1.0 },
            0.035,
            0.002,
            seconds,
        );
        moving |= self.swing.swing(0.0, 1.5, 0.7, 0.003, seconds);
        let stop = self.played.key.saturating_sub(self.keys.0) % self.stops;
        moving |= self.stop.go(
            if self.known {
                f32::from(stop)
            } else {
                f32::from(self.stops / 2)
            },
            0.022,
            0.002,
            seconds,
        );
        self.room.go(self.aim, 0.03, 0.001, seconds) | moving
    }
}

impl Piece for Scene {
    fn size(&self) -> (f32, f32) {
        SIZE
    }
    fn turned(&mut self, values: &[f32]) {
        for (id, &value) in self.ids.iter().zip(values) {
            match *id {
                "touch" => self.now.touch = value * 2.0 - 1.0,
                "vibrato" => self.now.vibrato = value,
                "room" => self.now.aim = value,
                _ => {}
            }
        }
    }
    fn hear(&mut self, sound: &Sound) {
        let sum: f32 = sound.left.iter().chain(sound.right).map(|x| x * x).sum();
        let loud = 10.0 * (sum / (sound.left.len() * 2) as f32 + 1.0e-12).log10();
        // −56 dB から −14 dB までを、図の動く幅にする
        (self.now.heard, self.now.since) = (((loud + 56.0) / 42.0).clamp(0.0, 1.0), 0.0);
    }
    fn told(&mut self, which: usize, values: &[f32]) {
        for &value in values
            .iter()
            .filter(|x| which == 1 && x.is_finite() && (0.0..Played::MOST).contains(*x))
        {
            let (new, now) = (Played::unpack(value), &mut self.now);
            // 窓を開く前に弾いた分では、動かさない
            if new.count != now.played.count && (now.known || new.held) {
                now.hit(new.force);
            }
            if new.count > 0 {
                now.played = new;
            }
            now.known = true;
        }
    }
    fn touch(&mut self, touch: &Touch) {
        if touch.phase == Phase::Down {
            self.now.poke = 0.7;
            self.now.hit(0.5);
        }
    }
    fn step(&mut self, seconds: f32) -> bool {
        let mut moving = self.now.step(seconds);
        for node in &mut self.nodes {
            moving |= node.step(&self.now, seconds);
        }
        self.now.struck = false;
        moving
    }
    fn draw(&self, to: &mut Sheet) {
        let moves = Moves::default();
        self.nodes
            .iter()
            .for_each(|node| node.draw(&self.now, &moves, to));
        self.radiate(to);
    }
}

impl Scene {
    /// 楽器から出て壁で返る音と、右の壁。Room を上げるほど、返る音が濃くなり、壁が遠くなる
    fn radiate(&self, to: &mut Sheet) {
        let (now, room) = (&self.now, self.now.room.at);
        let wall = mix(646.0, 672.0, room);
        let arc = |to: &mut Sheet, x: f32, way: f32, thick: f32, shade: Shade| {
            let s = ((x - 602.0) / (wall - 602.0)).clamp(0.0, 1.0);
            let (high, deep) = (mix(16.0, 58.0, s), way * mix(4.0, 9.0, s));
            to.path(
                (0..=16)
                    .map(|i| i as f32 / 8.0 - 1.0)
                    .map(|y| at(x + deep * (1.0 - y * y) - deep, 226.0 + high * y)),
                thick,
                shade,
            );
        };
        let far = wall - 612.0;
        for i in 0..3 {
            // 止まっているときは、薄い弧だけが残る
            let s = (now.time * 0.9 + i as f32 / 3.0).fract();
            let fade = (s * 6.0).min(1.0) * (1.0 - s).min(0.3) / 0.3;
            arc(
                to,
                608.0 + far * s,
                1.0,
                1.3 + 1.7 * now.level,
                INK.times((0.22 + 0.7 * now.level) * fade),
            );
            if room > 0.0 && now.level > 0.0 {
                arc(
                    to,
                    wall - 4.0 - far * s,
                    -1.0,
                    1.3,
                    INK.times((1.3 * room).min(0.8) * now.level * fade),
                );
            }
        }
        let give = 1.2 * now.level * now.shake(47.0); // 壁も、わずかに押される
        to.line(at(wall + give, 92.0), at(wall + give, 318.0), 4.0, INK);
        for i in 0..12 {
            let y = 100.0 + i as f32 * 19.0;
            to.line(
                at(wall + give, y),
                at(wall + give + 4.0 + 10.0 * room, y - 8.0),
                1.3,
                FAINT.times(0.4 + room),
            );
        }
    }
}

/// 弦を押さえる所。a は上駒の側、b は駒の側
fn stopped(a: Point, b: Point, semitones: f32) -> Point {
    let k = (-semitones / 12.0).exp2();
    at(b.x + (a.x - b.x) * k, b.y + (a.y - b.y) * k)
}

/// 揺れる弦。灰色が揺れの幅、線がいまの形
fn string(
    now: &Now,
    a: Point,
    b: Point,
    high: f32,
    level: f32,
    stop: Option<(u8, bool)>,
    to: &mut Sheet,
) {
    let from = if stop.is_some() {
        stopped(a, b, now.stop.at)
    } else {
        a
    };
    if stop.is_some() {
        to.line(a, from, 2.2, INK);
    }
    let (x, y) = (b.x - from.x, b.y - from.y);
    let long = x.hypot(y).max(1.0);
    let on = |s: f32, off: f32| {
        at(
            from.x + x * s - y / long * off,
            from.y + y * s + x / long * off,
        )
    };
    let wide = high * ease(level.min(1.0));
    if wide > 0.1 {
        let arch = |s: f32| wide * (PI * s).sin();
        let side = |sign: f32| {
            (0..=32)
                .map(move |i| i as f32 / 32.0)
                .map(move |s| (s, sign))
        };
        let edge = side(1.0)
            .chain(side(-1.0).rev())
            .map(|(s, sign)| on(s, sign * arch(s)))
            .collect::<Vec<_>>();
        to.fill(picture::clockwise(edge), HINT.times(1.6));
    }
    let wave = |s: f32| {
        wide * (0.72 * (PI * s).sin() * (now.time * 58.0).cos()
            + 0.24 * (3.0 * PI * s).sin() * (now.time * 141.0).cos())
    };
    if wide > 0.1 {
        to.path(
            (0..=48).map(|i| i as f32 / 48.0).map(|s| on(s, wave(s))),
            2.6,
            INK,
        )
    } else {
        to.line(from, b, 2.6, INK)
    }
    if matches!(stop, Some((_, true))) && now.stop.at > 0.4 {
        to.dot(from, 5.2, INK);
        to.dot(from, 2.8, GROUND);
    }
}

/// 揺れる皮。縦向きにもなる
fn skin(now: &Now, mid: Point, r: f32, high: f32, tall: bool, to: &mut Sheet) {
    let level = ease(now.level);
    let on = |s: f32, off: f32| {
        if tall {
            at(mid.x + off, mid.y + s * r)
        } else {
            at(mid.x + s * r, mid.y + off)
        }
    };
    let arch = |s: f32| (1.0 - s * s) * high * level;
    if level > 0.01 {
        let side = |sign: f32| {
            (0..=24)
                .map(move |i| i as f32 / 12.0 - 1.0)
                .map(move |s| (s, sign))
        };
        let edge = side(1.0)
            .chain(side(-1.0).rev())
            .map(|(s, sign)| on(s, sign * arch(s)))
            .collect::<Vec<_>>();
        to.fill(picture::clockwise(edge), HINT.times(1.6));
    }
    let wave = |s: f32| {
        arch(s) * (0.8 * (now.time * 52.0).cos() + 0.35 * (TAU * s).sin() * (now.time * 83.0).cos())
    };
    to.path(
        (0..=32)
            .map(|i| i as f32 / 16.0 - 1.0)
            .map(|s| on(s, wave(s))),
        2.8,
        INK,
    );
}

/// 管の中を進む息
fn air(now: &Now, line: &[(Point, f32)], to: &mut Sheet) {
    if now.level <= 0.0 || line.len() < 8 {
        return;
    }
    const GAP: usize = 5; // 点は 6 px ごと
    let place = now.time * 26.0;
    let (first, part) = (place as usize % GAP, place.fract());
    let shade = INK.times(0.75 * now.level);
    for i in (first..line.len() - 2).step_by(GAP) {
        let ((a, r), (b, _), (c, _)) = (line[i], line[i + 1], line[i + 2]);
        let near = (i.min(line.len() - 3 - i) as f32 / 4.0).min(1.0);
        let (p, q) = (
            at(mix(a.x, b.x, part), mix(a.y, b.y, part)),
            at(mix(b.x, c.x, part), mix(b.y, c.y, part)),
        );
        let long = (q.x - p.x).hypot(q.y - p.y).max(0.1);
        let (nx, ny) = ((p.y - q.y) / long, (q.x - p.x) / long);
        // 太い所では、2 列で進む
        let lanes: &[f32] = if r > 11.0 { &[-0.42, 0.42] } else { &[0.0] };
        for lane in lanes {
            let off = lane * r + 1.2 * (now.time * 31.0 + i as f32).sin();
            to.line(
                at(p.x + nx * off, p.y + ny * off),
                at(q.x + nx * off, q.y + ny * off),
                2.2,
                shade.times(near),
            );
        }
    }
}

impl Node {
    /// まだ動いていれば true
    fn step(&mut self, now: &Now, seconds: f32) -> bool {
        let Node::Group { way, own, nodes } = self else {
            return false;
        };
        let on = |yes: bool| f32::from(u8::from(yes));
        let active = |i: usize, n: usize| now.active(n) == i;
        let mut moving = match *way {
            Way::Press { .. } | Way::Raise { .. } | Way::Strike { .. } | Way::Board { .. } => {
                own.go(on(now.played.held), 0.018, 0.002, seconds)
            }
            Way::Pad { i, n, .. } | Way::Lit { i, n, down: true } => {
                own.go(on(now.closed(i, n)), 0.022, 0.002, seconds)
            }
            Way::Lit { i, n, down: false } => {
                own.go(on(now.played.held && active(i, n)), 0.02, 0.002, seconds)
            }
            Way::Valve { i, .. } => own.go(on(now.valve(i)), 0.02, 0.002, seconds),
            Way::Slide { .. } => own.go(now.slide(), 0.045, 0.002, seconds),
            Way::Follow { from, n, .. } => {
                own.go(now.active(n) as f32 - from, 0.014, 0.002, seconds)
            }
            // 弾いた 1 つだけが鳴り、次を弾くと前の揺れは早く消える
            Way::One { i, n }
            | Way::Bar { i, n }
            | Way::Line {
                only: Some((i, n)), ..
            } => {
                let on = active(i, n);
                if on {
                    *own = Spring::new(now.level);
                }
                !on && own.go(0.0, 0.05, 0.002, seconds)
            }
            Way::Bell { i, n, .. } => {
                if now.struck && active(i, n) {
                    own.speed = 5.0 + 5.0 * now.played.force;
                }
                own.swing(0.0, 1.3, 0.6, 0.003, seconds)
            }
            _ => false,
        };
        for node in nodes {
            moving |= node.step(now, seconds);
        }
        moving
    }

    fn draw(&self, now: &Now, moves: &Moves, to: &mut Sheet) {
        let (way, own, nodes) = match self {
            Node::Shape(shape) => return shape.draw(moves, to),
            Node::Air(line) => {
                let line: Vec<_> = line.iter().map(|&(p, r)| (moves.at(p), r)).collect();
                return air(now, &line, to);
            }
            Node::Group { way, own, nodes } => (way, own.at, nodes),
        };
        let hover = now.lift.at * (1.0 + 0.45 * now.touch);
        let mut moves = moves.clone();
        match *way {
            Way::Line {
                a,
                b,
                high,
                stop,
                only,
            } => {
                let level = if only.is_some() { own } else { now.level };
                return string(now, moves.at(a), moves.at(b), high, level, stop, to);
            }
            Way::Skin { mid, r, high, tall } => return skin(now, moves.at(mid), r, high, tall, to),
            Way::Board { a, b, n, tall } => {
                // 押さえた鍵を、黒く塗る
                if own > 0.01 {
                    let i = now.active(n) as f32;
                    // 縦に並ぶ鍵盤は、下が低い
                    let (x, y) = ((b.x - a.x) / n as f32, (b.y - a.y) / n as f32);
                    let (p, q) = if tall {
                        (at(a.x, b.y - y * (i + 1.0)), at(b.x, b.y - y * i))
                    } else {
                        (at(a.x + x * i, a.y), at(a.x + x * (i + 1.0), b.y))
                    };
                    let (p, q) = (moves.at(p), moves.at(q));
                    to.fill([p, at(q.x, p.y), q, at(p.x, q.y)], INK.times(0.8 * own));
                }
                return;
            }
            Way::Shade => moves.shade *= 0.55 + 0.9 * now.level,
            Way::One { .. } => moves.shade *= own * 1.6,
            Way::Lit { .. } => moves.ink = own,
            Way::Hit { by } => moves.shift(by.x * hover, by.y * hover),
            Way::Swing { mid, side } => moves.turn(mid, side * 0.15 * hover),
            Way::Bow { by } => {
                let off =
                    now.bow.at * (1.0 + 0.45 * now.touch) - 0.12 * now.level * now.shake(37.0);
                moves.shift(by.x * off + 1.6 * now.level * now.shake(23.0), by.y * off);
            }
            Way::Finger { from, a, b } => {
                let to = stopped(a, b, now.stop.at);
                let rock = 5.0 * now.vibrato * now.level * now.shake(34.0);
                let open = ease((1.0 - now.stop.at).clamp(0.0, 1.0)); // 開放弦では、指が離れる
                moves.shift(to.x - from.x + rock, to.y - from.y - 12.0 * open);
            }
            Way::Rock { mid } => moves.turn(mid, 0.055 * now.swing.at),
            Way::Wobble { mid, by } => moves.turn(mid, by * now.swing.at),
            Way::Bell { mid, .. } => moves.turn(mid, 0.05 * own),
            Way::Tongue { mid, by } => moves.turn(mid, by * now.level * now.shake(71.0)),
            Way::Jitter { by } => moves.shift(
                0.3 * by * now.level * now.shake(67.0),
                by * now.level * now.shake(97.0),
            ),
            Way::Press { mid, by } => moves.turn(mid, by * own),
            Way::Raise { by } => moves.shift(by.x * own, by.y * own),
            // 弾いた瞬間に当たり、押さえている間は途中で止まる
            Way::Strike { mid, by } => {
                moves.turn(mid, by * now.lift.at.max(0.0) * mix(1.0, 0.45, own))
            }
            Way::Pad { by, .. } | Way::Valve { by, .. } => moves.shift(0.0, by * own),
            Way::Follow { step, .. } => moves.shift(step * own, 0.0),
            Way::Bar { .. } => moves.shift(0.0, 2.4 * own * now.shake(79.0)),
            Way::Fan { mid } => moves.squash(mid, (now.time * 5.5).cos()),
            Way::Slide { from, to } => moves.stretch(from, to, own * 9.0, false),
            Way::Squeeze { from, to } => {
                moves.stretch(to, from, 13.0 * (now.time * 1.9).sin(), false)
            }
            Way::SqueezeDown { from, to } => {
                moves.stretch(from, to, 7.0 * (now.time * 3.1).sin(), true)
            }
        }
        nodes.iter().for_each(|node| node.draw(now, &moves, to));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEYS: (u8, u8) = (49, 80);

    fn scene() -> Scene {
        Scene {
            nodes: Vec::new(),
            ids: Vec::new(),
            now: Now::new(KEYS, 7),
        }
    }

    #[test]
    fn every_release_reaches_the_picture() {
        let (mut fingers, mut scene) = (Fingers::new(KEYS), scene());
        scene.told(1, &[fingers.show()]);
        for i in 1..=200 {
            fingers.on(60, 0.5, 0);
            scene.told(1, &[fingers.show()]);
            assert!(
                scene.now.played.held && scene.now.struck,
                "{i} 回め：弾いた知らせが反映されない"
            );
            scene.now.struck = false;
            fingers.off(60, 0);
            scene.told(1, &[fingers.show()]);
            assert!(
                !scene.now.played.held,
                "{i} 回め：離した知らせが反映されない"
            );
        }
    }

    #[test]
    fn a_key_stays_down_while_another_channel_holds_it() {
        let mut fingers = Fingers::new(KEYS);
        fingers.on(60, 0.5, 0);
        fingers.on(60, 0.5, 1);
        fingers.off(60, 1);
        assert!(
            fingers.last.held,
            "ほかのチャンネルが押さえている鍵が離れた"
        );
        fingers.on(64, 0.5, 1);
        fingers.cut(Some(1), None);
        assert_eq!((fingers.last.held, fingers.last.key), (true, 60));
        fingers.cut(None, None);
        assert!(!fingers.last.held);
    }

    #[test]
    fn a_key_that_makes_no_sound_does_not_move_the_picture() {
        let mut fingers = Fingers::new(KEYS);
        let before = fingers.show();
        for key in [0, 48, 81, 127, 200] {
            fingers.on(key, 0.5, 0);
        }
        assert_eq!(fingers.show(), before);
    }

    #[test]
    fn a_steady_sound_looks_steady_with_long_buffers() {
        // 48 kHz で 4096 サンプルなら、音は 5 コマに 1 度しか届かない
        let (mut scene, tone) = (scene(), [0.1; 4096]);
        let sound = Sound {
            rate: 48_000.0,
            left: &tone,
            right: &tone,
        };
        let mut levels = Vec::new();
        for frame in 0..120 {
            if frame % 5 == 0 {
                scene.hear(&sound);
            }
            scene.step(1.0 / 60.0);
            levels.push(scene.now.level);
        }
        let (low, high) = levels[60..]
            .iter()
            .fold((1.0f32, 0.0f32), |(a, b), &x| (a.min(x), b.max(x)));
        assert!(
            high - low < 0.01,
            "同じ大きさの音なのに {low}〜{high} の間でゆれる"
        );
        (0..60).for_each(|_| _ = scene.step(1.0 / 60.0));
        assert_eq!(scene.now.level, 0.0, "音が届かなくなっても動き続ける");
    }
}
