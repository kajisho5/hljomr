# One hundred instrument diagrams that move with the sound

**HLJOMR · Defensive publication I-079 · 31 December 2026 JST**

[Window code](../../../shared/keisan/window/) · [Design (Japanese)](../../../shared/keisan/window/DESIGN.md) · [Pictures](../../../shared/keisan/window/pictures/) · [Window measurements](windows.csv) · [Plugin builds](builds.csv) · [Manifest](../I-079.sha256) · [Verify the evidence](../#verify-the-publication-history)

[I-076](../I-076/) and [I-077](../I-077/) calculated 100 instruments. Their plugins used the standard VOLUND window. In this study each plugin gets a side view or section of its own instrument. The picture is the control surface, and it moves with the sound that leaves the plugin and with the notes being played.

The sound engines are unchanged.

## Try it

Run this from the repository root with Rust and Python 3. It writes images and sound to temporary folders and leaves the repository untouched.

```sh
set -eo pipefail
out=$(mktemp -d)
(cd shared/keisan/window && cargo build --release --locked --offline --example film)
python3 docs/disclosure/I-079/measure.py shared/keisan/window/target/release/examples/film "$out"
cmp "$out/windows.csv" docs/disclosure/I-079/windows.csv
```

We used Linux on x86-64 and Rust 1.100.1. Another processor or toolchain can round differently, so the final comparison may report changes.

To build the plugins, run `python3 shared/keisan/plugins.py`, then `volund forge` inside a project in `plugins/keisan`. Keisan Grand builds from [its own folder](../../../instruments/piano/keisan-grand/).

## How a picture becomes a window

[draw.js](../../../shared/keisan/window/draw.js) draws all 100 pictures and writes each as an SVG made only of straight segments. Two attributes carry the behaviour.

- `data-m` marks a group that moves and names the way it moves, with its numbers.
- `data-k` marks a knob: its parameter, the two ends of its line and the place of its name.

[picture.rs](../../../shared/keisan/window/src/picture.rs) reads this file when the window opens. A small addition to VOLUND, [stage.rs](../../../instruments/piano/private-core/src/view/stage.rs), lets one picture fill the window and puts ordinary VOLUND knobs on it at the marked places. Dragging, fine adjustment, typed values, reset and automation are the existing code. A product that does not define `Effect::STAGE` keeps its old window.

### What drives the motion

| Input | How it arrives | What it moves |
| --- | --- | --- |
| Loudness of the output | The audio blocks VOLUND already sends to a meter. −56 dB to −14 dB maps to 0 to 1 | Width of a vibrating string or skin, grey shade, air, sound arcs |
| Last key, force, held or not, count | One number from the audio thread, exact in a 32-bit float: key + 128 × force + 2¹⁴ × held + 2¹⁵ × count | Stopping finger, struck bar, pressed key, holes, valves, slide, hammer, bow, plectrum |
| Knob values | The window itself | Height of a tool, vibrato of the finger, distance of the wall |

The count runs from 1 to 63 and skips 0, which means that nothing has been played. Keys are counted per channel in the same way as the sound engine counts them. After a release the picture returns to the highest key still held.

A level is held for 0.2 s after the last block and then fades, because a host may send audio only once per buffer. Every moving part is a spring or a first-order follower. The window asks for another frame only while something is moving.

### Kinds of motion

- A string shows the area it sweeps and one line inside it. Its ends are the bridge and the stopping finger.
- Bows rest on the string while a key is held. Plectra, sticks, hands and hammers strike and return.
- A keyboard section moves the key, the hammer or jack and the damper together.
- Skins bulge, cymbals tilt, and only the bar or tube nearest to the played key darkens.
- Short marks travel along the centre line of a wind instrument. Holes and valves close, a trombone slide extends and an accordion bellows opens and closes.
- Arcs travel to a wall and back. The Room knob moves the wall away and strengthens the returning arcs.
- Pressing the picture outside a knob shakes it. No parameter changes and no sound is made.

The picture explains the instrument. It is not a view of the simulation state. String width comes from loudness and the visible oscillation is slowed down. Holes and valves follow a simple pattern per semitone and are **not a fingering chart**. With a chord, one key is shown.

## What was measured

[windows.csv](windows.csv) records one window per instrument while its own engine plays for 3.2 seconds at 60 frames per second. Every eighth frame is kept and hashed.

| Check | Result |
| --- | --- |
| Motion | All 100 windows change while they sound. At least 23 of the 24 kept frames differ in every window |
| Rest | None of the 100 repaints before the first note. The violin, snare drum, clarinet, marimba and harp windows were also tested after the sound had ended and stop repainting |
| Knobs | All four knobs of all 100 windows reach both ends when dragged |
| Window tests | 9 passed |
| VOLUND's own tests with this addition | 576 passed, 9 ignored, on a copy of VOLUND `335d1e1`. The copy in this repository does not include those tests |
| An existing product, Nocturne Response | Its light and dark window images are identical with and without the addition. Its CLAP file grows from 1,585,664 to 1,614,368 bytes |
| Real window | The Accordion, Alto Saxophone, Bass Drum and Keisan Grand CLAP files were opened in a small X11 host, played, and their Room knobs dragged with a pointer. The Touch knob of the piano was dragged as well. The pictures moved and the host received the new values. The longest frame took 12.1 ms while other builds used the same computer |
| Plugin builds | 100 CLAP and 100 VST3 files on Linux x86-64, 1,512,896 to 1,611,096 bytes each. One set of 100 totals 156,261,704 bytes. The 99 plugins of I-077 grew by 103,592 to 165,032 bytes each |
| VOLUND quick checks | 0 failed for all 100. 76 plugins passed 12 checks and 24 passed 11. The remaining 11 or 12 checks were not run because they need a release record, another format or features these plugins do not have |
| Separate host | All 100 VST3 files played a note in pedalboard 0.9.26 and repeated it exactly after a reset. For the 99 instruments of I-077 the peak level equals the published value |

## What failed along the way

- The first version sent the note count as six bits that wrapped to 0. After every 64th note the picture stayed in the held position.
- It ignored MIDI channels, so releasing a key on one channel lifted a bow that another channel still held.
- It reacted to keys outside the range of the instrument, which make no sound.
- It halved the level on every frame without new audio. With a 4,096-sample buffer a steady note appeared to pulse between 0.45 and 0.76 of full motion.
- A struck bar stayed grey after its sound had ended.

A review found the first four before publication. Each of the five has a test that fails with the old behaviour restored.

- The program that films the windows first showed Vibrato at 100% for nine instruments whose plugins start at 0%. The sound was right. The label now comes from the engine setting.
- pedalboard 0.9.26 could not open the plugin window on Linux. It stopped with an X11 `BadWindow` error for window 0. The build from before this study fails in the same way, so we used our own host for the check.

## What remains uncertain

- Windows, macOS and digital audio workstations are untested. The VST3 window has not been opened in a host.
- No one has yet tested how easy the windows are to use. Some Touch lines are short, which makes coarse dragging imprecise. Shift-dragging and typed values are available.
- The pictures are simplified drawings. They were not checked by players or makers of the instruments. The pressed key on small drawn keyboards is approximate.
- Colours follow the VOLUND light and dark themes. The pictures have no text description beyond the names and values of the knobs.

## Prior work

Animated instrument pictures, level meters and controls placed on an illustration are established in music software. No patent or product search was performed for this study. We publish this combination, its code and its limits. We make no claim of novelty, patentability or freedom to operate.

## Rights and rollback

The new code and drawings are covered by the repository's [Apache License 2.0](../../../LICENSE). The addition to VOLUND is in [private-core](../../../instruments/piano/private-core/), with its [notices](../../../NOTICE). Built plugins, video and audio are not included.

To return to the standard window, remove `STAGE` and `Fingers` from `shared/keisan/plugin.rs` and `instruments/piano/keisan-grand/src/lib.rs`, and the `sound` and `played` readouts from the two product settings. The sound does not depend on them.
