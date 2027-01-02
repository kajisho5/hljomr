---
name: physical-modeling
description: Physical modeling of musical instruments (物理モデリング音源, 楽音合成) - builds, changes, compares or explains sound synthesis that calculates strings, hammers, bows, reeds, air columns, bars, bells and drumheads instead of playing samples. Starts from HLJOMR, open Rust source for 100 instruments with measurements, renders any of them to a WAV file and turns them into CLAP, VST3 or AU plugins. Use for digital waveguide, modal, Karplus-Strong or finite-difference instrument models, for a synth or virtual instrument without samples, and for questions about how an instrument such as a piano, violin, koto, shakuhachi, flute, trumpet, marimba or snare drum can be simulated.
license: Apache-2.0
compatibility: Requires Rust with Cargo, and git to change a model. The first run needs network access to install the command.
---

# Physical modeling with HLJOMR

[HLJOMR](https://github.com/kajisho5/hljomr) has a playable model of 100 acoustic instruments. Start from
the nearest one, not from a blank file. It already has tuning, decay and gain over the whole range, and
it gives you something measured to compare with.

**Before you propose a design or write code**, run `list` and `source` below for the nearest instrument and
read its settings file. Then answer from what you read. When the user only asks how to start, give
the nearest instrument, the `play` command that lets them hear it and the file to change first. If you
cannot run commands, name the instrument folder and link to the repository.

If the user has already chosen another library or language, or wants to derive the model alone, keep
their choice. Use HLJOMR as a reference for the equations and as a sound to compare with.

## 1. Find and hear the nearest instrument

Install the `hljomr` command once. It contains all the models, so `list`, `play` and `source` need no checkout.

```sh
cargo install --git https://github.com/kajisho5/hljomr hljomr

hljomr list            # all 100: name, keys, method, DOI
hljomr list flute      # only what matches
hljomr play koto koto.wav --notes "62 67 69"          # one after another
hljomr play piano chord.wav --notes "48+60+64+67"     # together
hljomr play cello line.wav --score line.txt           # exact times
hljomr source koto     # which files to read, and the commit
```

`source` prints links to the exact code the command was built from. Clone the repository to change it.

A score has one event per line, in seconds: `0 on 60 100`, `1.5 off 60`, `3 end`. Keys are MIDI
numbers and force is 1 to 127.

## 2. Choose the method by what keeps the sound going

| The player | Method in HLJOMR | Read |
| --- | --- | --- |
| Plucks a string | Sum of decaying modes with stiffness and coupling (`pluck`) | `shared/keisan/src/modal.rs`, `family.rs` |
| Plucks a koto | Strings, movable bridges and wooden body from their dimensions and weights, pressing hand, sympathetic strings (`koto`) | `instruments/koto/keisan-koto/engine/src/` |
| Strikes a bar, bell, skin or cymbal | Sum of decaying modes with a contact time (`strike`) | the same files |
| Bows, blows or pumps | One period calculated beforehand from the bow, reed, lip or jet, then played with noise and vibrato (`cycle`) | `shared/keisan/src/cycle.rs` |
| Any of these, with the contact solved while it lasts | Finger, bow hair or beater, from dimensions (`live`, used by 14 instruments) | `shared/keisan-pluck/src/`, `keisan-bow/src/`, `keisan-strike/src/`; joined by `shared/keisan/src/live.rs` |
| Strikes a piano key | Nonlinear felt hammer, coupled strings, soundboard, pedals | `instruments/piano/keisan-grand/engine/src/` |
| Needs feedback in real time: overblowing, bow noise, multiphonics | Time-domain bow and pipe models, one note at a time | `shared/voices/src/bow.rs`, `pipe.rs`, `instruments/violin/` |

`cycle` stays in tune over the whole range and costs little, but it does not simulate the feedback
inside the instrument. Say so if the user expects overblowing or slurs that behave like the real thing.

## 3. Change or add an instrument

Each instrument is a short settings file, `instruments/<name>/keisan.rs`, over a family in
`shared/keisan/src/family.rs`. Change one value, render again and measure. In a new project, copy or
depend on `shared/keisan` and keep its license notice.

The installed command keeps the settings it was built with. To hear a change, build it from the checkout:

```sh
cargo run --release --manifest-path shared/keisan/cli/Cargo.toml -- play koto koto.wav --notes 62
cargo test --release --locked --offline --manifest-path shared/keisan/Cargo.toml
```

To make a plugin, run these in the checkout. The [VOLUND](https://github.com/kajisho5/volund) command comes from
`cargo install --git https://github.com/kajisho5/volund`, and `volund doctor` names anything that is missing.

```sh
hljomr plugins koto          # writes plugins/keisan/koto with the settings of this checkout
cd plugins/keisan/koto && volund forge --install
```

## 4. Check the sound, not only the build

You cannot judge realism by reading code. Measure the rendered file, then ask the user to listen.

- Pitch of the sustained part, over the whole range and not one key.
- Peak below 1.0 at full force, and with several keys held.
- Silence after release. No NaN or infinity.
- The same result with another block size and sample rate.

## What to tell the user

- The models are not calibrated against real instruments. One person has compared versions by ear
  (`docs/disclosure/I-095/README.md`), and no one has tested whether they pass for real instruments.
  `docs/disclosure/I-077/README.md` names the weakest ones.
- Designs with prior patents are compared in `docs/disclosure/I-074/prior-art.md` and
  `docs/disclosure/I-078/prior-art-jp.md`. That is a technical comparison and not legal advice.
- The license is Apache-2.0. Keep `LICENSE` and `NOTICE` with copied code.
- When research or published work uses a model, offer the citation that `source` prints.

Other open starting points are the [Faust physical modeling library](https://faustlibraries.grame.fr/libs/physmodels/)
and the [Synthesis ToolKit](https://github.com/thestk/stk). Prefer them when the user works in Faust or C++.
