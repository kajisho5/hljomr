//! A picture of the product's own in place of the standard window. The product hands over one [`Piece`] that fills the window, and where
//! the handles of its knobs run. The handles, their numbers, typing, the keys and the wheel work as on the standard screen

use crate::glue::{ParamInfo, PluginInfo};
use crate::runtime::wire::News;
use crate::view::font::{self, Type};
use crate::view::line::{Area, Point, at};
use crate::view::motion::{Spring, ease, mix};
use crate::view::parts::Typing;
use crate::view::piece::{Key, Piece, Touch};
use crate::view::screen::{Act, Screen};
use crate::view::sheet::{ALARM, DARK, FAINT, GROUND, INK, LIGHT, NAME, SOFT, Sheet, Side, THIN, UNIT, VALUE};
use std::f32::consts::TAU;

/// What `Effect::STAGE` opens
pub struct Stage {
    /// Width and height of the window at 100 %. The row of the product's name is the top 58
    pub size: (f32, f32),
    /// One for each knob, except Bypass
    pub spots: Vec<Spot>,
    /// Counts places from the top left of the window. It hears the sound going out if there is a `[[readout]]` for it
    pub piece: Box<dyn Piece>,
}

/// Where the handle of one knob runs
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// `id` in `volund.toml`, or `volund.output`
    pub id: &'static str,
    /// The place of the handle at the smallest and at the largest value
    pub from: Point,
    pub to: Point,
    /// The line under the letters of the name. The number is 27 below
    pub label: Point,
    pub side: Side,
    /// The track is a wave that gets higher with the value
    pub waves: bool,
}

const NEAR: f32 = 13.0; // how far from the track it can still be grabbed
const DIAL: f32 = 7.0; // the radius of the handle
const NUMBER: Type = Type { size: 26.0, ..VALUE };
const WIDE: f32 = 96.0; // the room for the name and the number

impl Spot {
    /// The rectangle of the name and the number
    pub(crate) fn words(&self) -> Area {
        let x = match self.side {
            Side::Left => self.label.x,
            Side::Middle => self.label.x - WIDE * 0.5,
            Side::Right => self.label.x - WIDE,
        };
        Area { x0: x, y0: self.label.y - 14.0, x1: x + WIDE, y1: self.label.y + 32.0 }
    }
    fn track(&self) -> Area {
        let mut area = Area::EMPTY;
        area.add(self.from);
        area.add(self.to);
        area.grown(NEAR)
    }
    /// Everything that belongs to the knob
    pub(crate) fn area(&self) -> Area {
        let (a, b) = (self.words(), self.track());
        Area { x0: a.x0.min(b.x0), y0: a.y0.min(b.y0), x1: a.x1.max(b.x1), y1: a.y1.max(b.y1) }
    }
    pub(crate) fn has(&self, p: Point) -> bool {
        self.words().has(p) || self.track().has(p)
    }
    /// The value at that place (0 to 1)
    pub(crate) fn at(&self, p: Point) -> f64 {
        self.along(self.from, p).clamp(0.0, 1.0)
    }
    /// How far it is from `a` to `b` along the track. 1 is all of it
    pub(crate) fn along(&self, a: Point, b: Point) -> f64 {
        let (x, y) = (self.to.x - self.from.x, self.to.y - self.from.y);
        f64::from(((b.x - a.x) * x + (b.y - a.y) * y) / (x * x + y * y).max(1.0))
    }
    /// A place on the track
    fn on(&self, value: f32, s: f32) -> Point {
        let (x, y) = (mix(self.from.x, self.to.x, s), mix(self.from.y, self.to.y, s));
        at(x, if self.waves { y - 9.0 * value * (s * 4.0 * TAU).sin() } else { y })
    }
}

/// How one handle is moving
#[derive(Clone, Copy, Debug)]
pub(crate) struct Slide {
    zero: f32,
    end: Spring,
    slow: Spring, // follows behind. The difference becomes the sharp tip
    more: Spring, // 1 while it is held
}

impl Slide {
    pub(crate) fn new(value: f32, zero: f32) -> Self {
        Slide { zero, end: Spring::new(value), slow: Spring::new(value), more: Spring::new(0.0) }
    }
    /// true if the picture changes
    pub(crate) fn step(&mut self, value: f32, held: bool, seconds: f32) -> bool {
        let a = self.end.go(value, 0.016, 0.0004, seconds);
        let b = self.slow.go(value, 0.085, 0.0004, seconds);
        let c = self.more.swing(f32::from(held), 4.0, 0.08, 0.004, seconds);
        a || b || c
    }
    /// Close to 0, it catches
    pub(crate) fn snapped(&self, exact: f64) -> f64 {
        let zero = f64::from(self.zero);
        if self.zero > 0.0 && (exact - zero).abs() < 0.03 { zero } else { exact }
    }

    pub(crate) fn draw(&self, spot: &Spot, info: &ParamInfo, value: f64, typing: Option<&Typing>, focus: bool, to: &mut Sheet) {
        let (end, slow) = (self.end.at.clamp(0.0, 1.0), self.slow.at.clamp(0.0, 1.0));
        let on = |s: f32| spot.on(end, s);
        let steps = if spot.waves { 72 } else { 1 };
        to.path((0..=steps).map(|i| on(i as f32 / steps as f32)), THIN, FAINT);
        if self.zero > 0.0 {
            // A mark at 0, across the track
            let (mid, far) = (on(self.zero), on(self.zero + 0.01));
            let (x, y) = (far.x - mid.x, far.y - mid.y);
            let long = x.hypot(y).max(1.0e-3);
            let (x, y) = (x / long * 4.5, y / long * 4.5);
            to.line(at(mid.x - y, mid.y + x), at(mid.x + y, mid.y - x), THIN, FAINT);
        }
        let thick = mix(3.2, 5.0, self.more.at);
        let sharp = |s: f32| {
            let far = (end - slow).abs();
            if far < 0.004 || (end - self.zero) * (slow - self.zero) < 0.0 { 1.0 } else { 1.0 - 0.8 * ease(1.0 - ((s - end).abs() / far).min(1.0)) }
        };
        if (end - self.zero).abs() > 0.002 {
            to.taper((0..=32).map(|i| mix(self.zero, end, i as f32 / 32.0)).map(|s| (on(s), thick * sharp(s))), INK);
        }
        let r = DIAL + 2.5 * self.more.at;
        to.dot(on(end), r + 1.2, INK);
        to.dot(on(end), (r - 1.3).max(0.0), GROUND);
        // The name and the number
        let (p, words) = (spot.label, spot.words());
        if focus {
            to.line(at(words.x0 - 8.0, p.y - 10.0), at(words.x0 - 8.0, p.y + 26.0), 3.0, INK);
        }
        to.fitted(info.name, p, NAME, SOFT, spot.side, WIDE);
        let y = p.y + 27.0;
        let shown = info.format(value);
        let shown = typing.map_or(shown.as_str(), |typing| typing.text.as_str());
        let split = shown.find(|c: char| !(c.is_ascii_digit() || "+-.".contains(c))).filter(|&i| i > 0 && typing.is_none());
        let (number, unit) = split.map_or((shown, ""), |i| shown.split_at(i));
        let unit = unit.trim();
        let gap = if unit.is_empty() { 0.0 } else { 4.0 + font::width(unit, UNIT) };
        let wide = font::width(number, NUMBER).min(WIDE - gap);
        let x = match spot.side {
            Side::Left => p.x,
            Side::Middle => p.x - (wide + gap) * 0.5,
            Side::Right => p.x - wide - gap,
        };
        to.fitted(number, at(x, y), NUMBER, INK, Side::Left, WIDE - gap);
        to.text(unit, at(x + wide + 4.0, y), UNIT, SOFT, Side::Left);
        if let Some(typing) = typing {
            let shade = if typing.wrong { ALARM } else { INK };
            to.line(at(x + wide + 2.5, y - 20.0), at(x + wide + 2.5, y + 2.0), 1.6, shade);
            to.line(at(words.x0, y + 7.0), at(words.x0 + 48.0, y + 7.0), 2.4, shade);
        }
    }
}

/// A window without an OS window, for the checks and the pictures of a stage. Not used in a product
#[doc(hidden)]
pub struct Preview {
    screen: Screen,
    values: Vec<f64>,
    pixels: Vec<u32>,
}

impl Preview {
    pub fn new(info: &'static PluginInfo, stage: Stage, dark: bool, zoom: f32) -> Self {
        let values: Vec<f64> = info.params.iter().map(ParamInfo::default_host).collect();
        let mut screen = Screen::new(info, Some(stage), if dark { DARK } else { LIGHT }, zoom, &values);
        screen.name("Default", false);
        let pixels = vec![0; screen.width * screen.height];
        Preview { screen, values, pixels }
    }
    pub fn size(&self) -> (usize, usize) {
        (self.screen.width, self.screen.height)
    }
    /// The sound going out, and what the product showed, for each slot
    pub fn hear(&mut self, sound: [Vec<f32>; 2], rate: f32, shown: Vec<Vec<f32>>) {
        self.screen.hear(&News { rate, late: 0, sound: [[Vec::new(), Vec::new()], sound], shown });
    }
    pub fn step(&mut self, seconds: f32) {
        self.screen.step(&self.values, seconds);
    }
    /// Moves the values as a host would
    pub fn touch(&mut self, touch: &Touch) {
        let mut acts = Vec::new();
        self.screen.touch(touch, &mut acts);
        self.follow(&acts);
    }
    pub fn key(&mut self, key: Key) -> bool {
        let mut acts = Vec::new();
        let used = self.screen.key(key, false, &mut acts);
        self.follow(&acts);
        used
    }
    fn follow(&mut self, acts: &[Act]) {
        for act in acts {
            if let Act::Turn(param, to) = *act {
                self.values[param] = to;
            }
        }
    }
    /// The value of that knob, from 0 to 1
    pub fn value(&self, id: &str) -> Option<f64> {
        let info = self.screen.face.info();
        info.params.iter().position(|p| p.id == id).map(|i| self.values[i])
    }
    /// Each is 0x00RRGGBB. The second is how many tiles had to be painted again
    pub fn paint(&mut self) -> (&[u32], usize) {
        let count = self.screen.paint_into(&mut self.pixels);
        (&self.pixels, count)
    }
}
