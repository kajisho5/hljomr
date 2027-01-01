//! ブラウザ用の窓。つまみは、shared/keisan/cli/src/plugins.rs が書く volund.toml と同じにする
use grand_engine::Grand;
use keisan_engine::{BANK, Player, set::Sound};
use std::ffi::CString;
use volund::glue::{Curve, ParamInfo, PluginInfo, Reading, ReadoutInfo, UiInfo, gauge};

pub const RATE: f32 = 48_000.0;

pub enum Engine {
    Grand(Box<Grand>),
    Player(Box<Player>),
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

pub fn info(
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
