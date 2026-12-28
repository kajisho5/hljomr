//! EXP-PNO-09. Sample numbers refer to the start of each independent 48 kHz take.
#[derive(Clone, Copy)]
pub enum InputEvent {
    Midi([u8; 3]),
    Bypass(bool),
}
use InputEvent::*;
pub const BYPASS_ID: u32 = 1; // nocturne-lab/volund.lock
pub const FRAMES: usize = 32768;
pub const ACTION: usize = 8192;
pub const BLOCKS: [usize; 2] = [64, 97]; // action on a boundary and inside a block

pub struct Take {
    pub name: &'static str,
    pub events: Vec<(usize, InputEvent)>,
    pub reset: bool,
}

pub fn takes() -> Vec<Take> {
    let down = (0, Midi([0xb0, 64, 127]));
    let on = (257, Midi([0x90, 60, 85]));
    let off = (4871, Midi([0x80, 60, 0]));
    let cut = (ACTION, Midi([0xb0, 120, 0]));
    let calm = (ACTION, Midi([0xb0, 121, 0]));
    let up = (ACTION, Midi([0xb0, 64, 0]));
    let lift = (ACTION, off.1);
    let later = (12517, off.1);
    let bypass = (ACTION, Bypass(true));
    let back = (13903, Bypass(false));
    let again = (18013, on.1);
    let release = (22031, off.1);
    let pedal2 = (563, Midi([0xb1, 64, 64]));
    let on2 = (3331, Midi([0x91, 60, 71]));
    let off2 = (12517, Midi([0x81, 60, 0]));
    let clear = (9551, Midi([0xb0, 121, 0]));
    let mut all = Vec::new();
    let mut add = |name, events| {
        all.push(Take {
            name,
            events,
            reset: name == "reset",
        })
    };
    add("cut", vec![down, on, off, cut, again, release]);
    add("uncut", vec![down, on, off, again, release]);
    add("tail", vec![down, on, off, cut]);
    add("held_cut", vec![down, on, cut]);
    add("lift", vec![down, on, lift]);
    add("calm", vec![down, on, calm, later]);
    add("up", vec![down, on, up, later]);
    add("up_lift", vec![down, on, up, lift]);
    // Same string. Drop the dominant pedal after the cut to expose channel 1.
    add("shared", vec![down, on, pedal2, on2, cut, clear, off2]);
    add(
        "shared_lift",
        vec![down, on, pedal2, on2, lift, clear, off2],
    );
    add("shared_held", vec![down, on, pedal2, on2, lift, clear]);
    add("shared_dry", vec![down, on, on2, lift, clear, off2]);
    add(
        "bypass_up",
        vec![down, on, off, bypass, (10811, up.1), back, again, release],
    );
    add(
        "bypass_down",
        vec![down, on, off, bypass, back, again, release],
    );
    add("reset", vec![down, on, again, release]);
    add("fresh", vec![again, release]);
    add("fresh_down", vec![down, again, release]);
    all
}

pub fn save(format: &str, name: &str, size: usize, samples: &[f32]) {
    assert_eq!(samples.len(), FRAMES);
    let bytes: Vec<_> = samples.iter().flat_map(|x| x.to_le_bytes()).collect();
    std::fs::write(format!("results/{format}-{size}-{name}.f32"), bytes).unwrap();
}
