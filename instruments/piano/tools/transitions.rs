//! EXP-PNO-09 through 11. Sample numbers refer to the start of each independent 48 kHz take.
#[derive(Clone, Copy)]
pub enum InputEvent {
    Midi([u8; 3]),
    Bypass(bool),
}
use InputEvent::*;
pub const BYPASS_ID: u32 = 1; // nocturne-lab/volund.lock
pub const FRAMES: usize = 32768;
pub const PROBE_FRAMES: usize = 8192;
pub const VELOCITIES: [u8; 4] = [24, 52, 87, 120];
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
    let cut2 = (ACTION, Midi([0xb1, 120, 0]));
    let lift2 = (ACTION, off2.1);
    let cc123 = (ACTION, Midi([0xb0, 123, 0]));
    add("empty_channel", vec![down, on, off, cut2, again, release]);
    add("notes_off", vec![down, on, cc123]);
    add("repeat_cut", vec![down, on, off, cut, (11017, cut.1)]);
    // Channel 1 struck last and released. Channel 0 no longer owns the string.
    add("new_owner", vec![down, on, on2, off, (6007, off2.1), cut]);
    add(
        "new_owner_control",
        vec![down, on, on2, off, (6007, off2.1)],
    );
    // Cut the most recent striker while the first finger is still down.
    add("transfer", vec![down, on, on2, cut2, later]);
    add("transfer_control", vec![down, on, on2, lift2, later]);
    add(
        "transfer_cut",
        vec![down, on, on2, cut2, later, (15017, cut.1)],
    );
    // The second hammer has not started moving yet. The first string must ring.
    add(
        "pending",
        vec![down, on, (ACTION - 171, on2.1), cut2, later],
    );
    add("pending_control", vec![down, on, later]);
    // A different pitch keeps its pending hammer even when channel 0 is cut.
    let other = (ACTION - 171, Midi([0x91, 72, 80]));
    add("other_key", vec![down, on, off, other, cut]);
    add("other_key_control", vec![down, on, off, other, lift]);
    // VST3 delivers controllers first at a tie. Match this order in CLAP.
    add(
        "same_frame",
        vec![down, on, off, cut, (ACTION, on.1), later],
    );
    add("same_control", vec![down, on, off, (ACTION, on.1), later]);
    for (key, name, control) in [(36, "low", "low_control"), (108, "high", "high_control")] {
        let hit = (257, Midi([0x90, key, 85]));
        let leave = (4871, Midi([0x80, key, 0]));
        add(name, vec![down, hit, leave, cut]);
        add(control, vec![down, hit, leave]);
    }
    // Channel 1 has no fingers down at ACTION. Its earlier sound still matters.
    let bass = (901, Midi([0x91, 43, 82]));
    let bass_off = (3901, Midi([0x81, 43, 0]));
    let last = (16383, cut2.1);
    add("released", vec![down, on, bass, bass_off, off, cut]);
    add("last", vec![down, on, bass, bass_off, off, cut, last]);
    add("dry_last", vec![on, bass, bass_off, off, cut, last]);
    add(
        "during",
        vec![down, on, off, cut, (ACTION + 73, on.1), later],
    );
    add("during_control", vec![down, (ACTION + 73, on.1), later]);
    add(
        "three",
        vec![
            down,
            on,
            bass,
            (2121, Midi([0x9f, 67, 76])),
            bass_off,
            off,
            (5801, Midi([0x8f, 67, 0])),
            cut,
            last,
            (24577, Midi([0xbf, 120, 0])),
        ],
    );
    // Same key, different channels, both released. The latest striker cuts first.
    add(
        "overlap",
        vec![down, on, on2, off, (6007, off2.1), cut2, (16383, cut.1)],
    );
    add("pending_only", vec![down, (ACTION - 171, on.1), cut]);
    // EXP25. A cancelled secondary hammer has no release tail of its own.
    let cancel = (ACTION - 30, Midi([0x81, 72, 0]));
    add("cancel_before_cut", vec![down, on, off, other, cancel, cut]);
    add(
        "cancel_after_tail",
        vec![down, on, bass, bass_off, off, other, cancel, cut, last],
    );
    all
}

pub fn save(format: &str, name: &str, size: usize, samples: &[f32]) {
    assert_eq!(samples.len(), FRAMES);
    let bytes: Vec<_> = samples.iter().flat_map(|x| x.to_le_bytes()).collect();
    std::fs::write(format!("results/{format}-{size}-{name}.f32"), bytes).unwrap();
}
