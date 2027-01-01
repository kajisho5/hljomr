//! 試験と動画のための窓。つまみは、shared/keisan/cli/src/plugins.rs が書く volund.toml と同じにする
use grand_engine::Grand;
use keisan_engine::{BANK, Player, set::Sound};
use keisan_window::{Fingers, open};
use std::ffi::CString;
use volund::glue::{Curve, ParamInfo, PluginInfo, Reading, ReadoutInfo, UiInfo, gauge};
use volund::view::stage::Preview;

pub const RATE: f32 = 48_000.0;

pub enum Engine {
    Grand(Box<Grand>),
    Player(Box<Player>),
}

/// 1 つの楽器と、その窓
pub struct Seat {
    pub engine: Engine,
    pub fingers: Fingers,
    pub window: Preview,
    pub keys: (u8, u8),
}

pub fn names() -> Vec<&'static str> {
    BANK.iter()
        .map(|(name, _)| *name)
        .chain(["piano"])
        .collect()
}
/// 弓や息のように、押さえている間だけ鳴る楽器か
pub fn is_held(name: &str) -> bool {
    BANK.iter()
        .any(|(id, set)| *id == name && matches!(set.sound, Sound::Cycle(_)))
}

/// 楽器ごとに違う、4 つめのつまみ
pub fn extra(name: &str) -> (&'static str, &'static str, f64) {
    match name {
        "piano" => ("resonance", "Resonance", 0.0),
        _ if is_held(name) => ("vibrato", "Vibrato", 0.0),
        _ => ("ring", "Ring", 10.0),
    }
}

fn picture(name: &str) -> &'static str {
    let path = format!("{}/pictures/{name}.svg", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|why| panic!("{path}: {why}"))
        .leak()
}

fn info(
    title: &str,
    (extra, label, least): (&'static str, &'static str, f64),
    usual: f32,
) -> &'static PluginInfo {
    let knob = |n, id, name, unit, (min, max, default): (f64, f64, f64), slot| ParamInfo {
        n,
        id,
        name,
        help: "",
        unit,
        min,
        max,
        default,
        k: 1.0,
        smooth_ms: 20.0,
        curve: Curve::Lin,
        automate: true,
        restart: false,
        min_label: None,
        max_label: None,
        steps: &[],
        slot,
        look: None,
    };
    let extra = knob(
        4,
        extra,
        label,
        "%",
        (least, 200.0, f64::from(usual) * 100.0),
        Some(1),
    );
    let bypass = ParamInfo {
        curve: Curve::Step,
        steps: &["Off", "On"],
        ..knob(1, "volund.bypass", "Bypass", "", (0.0, 1.0, 0.0), None)
    };
    let params = vec![
        bypass,
        knob(2, "volund.output", "Output", "dB", (-24.0, 24.0, 0.0), None),
        knob(3, "touch", "Touch", "%", (-100.0, 100.0, 0.0), Some(0)),
        extra,
        knob(5, "room", "Room", "%", (0.0, 200.0, 60.0), Some(2)),
    ];
    Box::leak(Box::new(PluginInfo {
        id: c"com.example.window",
        name: CString::new(title).unwrap_or_default().leak_as_static(),
        version: c"0",
        summary: c"",
        vendor: c"",
        url: c"",
        features: &[],
        vst3_features: "",
        au_type: c"aumu",
        au_subtype: c"Test",
        au_maker: c"Test",
        vst3_id: [1; 16],
        params: params.leak(),
        readouts: &[
            ReadoutInfo {
                id: "sound",
                name: "Sound",
                unit: "",
                reading: Reading::Output,
                look: &gauge::PEAK,
            },
            ReadoutInfo {
                id: "played",
                name: "Played",
                unit: "",
                reading: Reading::Value {
                    slot: 0,
                    min: 0.0,
                    max: 2_097_152.0,
                },
                look: &gauge::TRACE,
            },
        ],
        actions: &[],
        saved: &[],
        pages: &[],
        auto_pages: true,
        mono: false,
        stereo: true,
        sidechain: false,
        notes: true,
        mpe: false,
        sends: false,
        instrument: true,
        silent: false,
        live_bypass: false,
        replay: true,
        ui: UiInfo::STANDARD,
        sounds: &[],
    }))
}
trait Leak {
    fn leak_as_static(self) -> &'static std::ffi::CStr;
}
impl Leak for CString {
    fn leak_as_static(self) -> &'static std::ffi::CStr {
        Box::leak(self.into_boxed_c_str())
    }
}

impl Seat {
    pub fn new(name: &str, dark: bool, zoom: f32) -> Self {
        let (engine, title, keys, usual) = if name == "piano" {
            let mut grand = Box::new(Grand::default());
            grand.prepare(f64::from(RATE));
            (grand.room, grand.resonance) = (0.6, 1.0);
            (Engine::Grand(grand), "Keisan Grand", (21, 108), 1.0)
        } else {
            let (_, set) = BANK
                .iter()
                .find(|(id, _)| *id == name)
                .unwrap_or_else(|| panic!("その楽器はない：{name}"));
            let mut player = Box::new(Player::new(set));
            player.prepare(f64::from(RATE));
            (Engine::Player(player), set.name, set.keys, set.usual())
        };
        let window = Preview::new(
            info(title, extra(name), usual),
            open(picture(name), keys),
            dark,
            zoom,
        );
        Seat {
            engine,
            fingers: Fingers::new(keys),
            window,
            keys,
        }
    }
    pub fn on(&mut self, key: u8, force: f32) {
        self.fingers.on(key, force, 0);
        match &mut self.engine {
            Engine::Grand(grand) => grand.note_on(key, force, 1.0),
            Engine::Player(player) => player.on(key, force, 1.0, 0),
        }
    }
    pub fn off(&mut self, key: u8) {
        self.fingers.off(key, 0);
        match &mut self.engine {
            Engine::Grand(grand) => grand.note_off(key),
            Engine::Player(player) => player.off(key, 0),
        }
    }
    /// 1 コマ分の音を計算して、窓へ送る
    pub fn frame(&mut self, samples: usize) -> [Vec<f32>; 2] {
        let mut out = [Vec::with_capacity(samples), Vec::with_capacity(samples)];
        let mut shown = Vec::new();
        while out[0].len() < samples {
            let n = (samples - out[0].len()).min(32);
            let mut y = [[0.0; 32]; 2];
            match &mut self.engine {
                Engine::Grand(grand) => grand.next(n, &mut y),
                Engine::Player(player) => player.next(n, &mut y),
            }
            out.iter_mut()
                .zip(&y)
                .for_each(|(out, y)| out.extend(&y[..n]));
            shown.push(self.fingers.show());
        }
        self.window.hear(out.clone(), RATE, vec![shown]);
        self.window.step(samples as f32 / RATE);
        out
    }
}
