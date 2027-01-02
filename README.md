<h1><picture><source media="(prefers-color-scheme: dark)" srcset="site/files/logo-dark.svg"><img src="site/files/logo.svg" alt="HLJOMR" height="72"></picture></h1>

**English** · [日本語](README.ja.md)

**100 musical instruments calculated from physics, in Rust. No recordings.**

[Play them in your browser](https://hljomr.seventh-well.com/) · [Instruments](#the-100-instruments) · [Quick start](#quick-start) · [How it works](#how-it-works) · [Measurements](#measurements) · [Research](docs/disclosure/) · [Cite](#cite)

HLJOMR computes the sound of an instrument while you play it. A felt hammer presses on a string, a bow grips and slips, a drumhead moves the air around it. The program works out that motion and turns it into sound. The source contains no samples of real instruments and reads none while playing.

That means the cause of a sound stays adjustable. Move the bow closer to the bridge, make the hammer harder or the drum smaller, and the tone follows.

- **100 playable instruments**, from grand piano and cello to koto and talking drum. They play chords and respond to how hard you play.
- **A web page and plugin projects.** The same Rust code runs in the browser and builds as CLAP, VST3 and AU.
- **Open measurements.** Each numbered study publishes its method, code, results, failures and what is still unknown.
- **Apache 2.0** for the original code, documents and measurements.

> [!NOTE]
> This is research in progress. The models use design values, not measurements of one particular instrument, and no formal listening test has been done. [What is not known yet](#what-is-not-known-yet) lists the limits.

## Quick start

### Hear it without installing anything

Open [hljomr.seventh-well.com](https://hljomr.seventh-well.com/), choose an instrument and play with the mouse, a touch screen or the computer keyboard.

### Render a WAV file

You need [Rust](https://rustup.rs/) and nothing else. Start with your speakers turned down.

```sh
cargo install --git https://github.com/kajisho5/hljomr hljomr

# List all 100 instruments and their keys
hljomr list

# One note after another
hljomr play koto koto.wav --notes "62 67 69"

# A chord
hljomr play piano chord.wav --notes "48+60+64+67"
```

Notes are MIDI numbers. 60 is middle C. For exact timing, write a score and pass it with `--score`. Each line has a time in seconds, an event, a key and a strength from 1 to 127.

```text
0   on  60 100
1.5 off 60
3   end
```

### Hear the difference

Play the same middle C on a flute and on a clarinet.

```sh
hljomr play flute flute.wav --notes 60
hljomr play clarinet clarinet.wav --notes 60
```

Listen for the breath at the start of the flute note. The clarinet sounds hollow, because its odd harmonics are stronger than the even ones. The earlier [single-note models](shared/voices/) let you make the same comparison with a simulated air jet and reed.

### Change a sound

`hljomr source cello` links to the files behind a sound. To change one, use a copy of the repository. This builds the command again with your change:

```sh
git clone https://github.com/kajisho5/hljomr.git
cd hljomr
cargo run --release --manifest-path shared/keisan/cli/Cargo.toml -- play cello cello.wav --notes 48
```

### Build a plugin

Plugins are built with [VOLUND](https://github.com/kajisho5/volund), a plugin framework in Rust. It needs Rust 1.91 or later. If something is missing, `volund doctor` shows the command that installs it.

```sh
cargo install --git https://github.com/kajisho5/volund

# In your copy of the repository, write a project for the cello
# Without a name it writes all 99
hljomr plugins cello

# Build it and put it where your DAW looks
cd plugins/keisan/cello
volund forge --install
```

The grand piano has [its own project](instruments/piano/keisan-grand/). In the [I-080 builds](docs/disclosure/I-080/), one plugin took about 1.5 MB on Windows and 2.9 MB on macOS for Intel and Apple silicon together. They were tested in a small plugin host, not yet in a DAW.

An older piano plugin, [Nocturne Response 0.1.0](https://github.com/kajisho5/hljomr/releases/tag/nocturne-response-v0.1.0), can be downloaded ready to use for Windows, macOS and Linux.

### Work on it with an AI agent

The physical modeling skill lets an agent find the nearest instrument, render it, change the source and check the result. In Claude Code:

```text
/plugin marketplace add kajisho5/hljomr
/plugin install hljomr@hljomr
```

In other agents that read [Agent Skills](https://agentskills.io/), with Node.js, run `npx skills add kajisho5/hljomr`. Agents without skills can start from [llms.txt](llms.txt).

## The 100 instruments

Select a name to open its folder with the design, the settings and the implementation plan. The [catalog](instruments/) adds IDs and links to each document.

- **Bowed strings (6)**: [Violin](instruments/violin/) · [Viola](instruments/viola/) · [Cello](instruments/cello/) · [Double bass](instruments/double-bass/) · [Viola da gamba](instruments/viola-da-gamba/) · [Erhu](instruments/erhu/)
- **Plucked strings and guitars (13)**: [Concert harp](instruments/harp/) · [Classical guitar](instruments/classical-guitar/) · [Steel-string acoustic guitar](instruments/acoustic-guitar/) · [Electric guitar](instruments/electric-guitar/) · [Electric bass](instruments/electric-bass/) · [Ukulele](instruments/ukulele/) · [Mandolin](instruments/mandolin/) · [Banjo](instruments/banjo/) · [Lute](instruments/lute/) · [Oud](instruments/oud/) · [Sitar](instruments/sitar/) · [Bouzouki](instruments/bouzouki/) · [Concert zither](instruments/zither/)
- **Woodwinds (18)**: [Piccolo](instruments/piccolo/) · [Flute](instruments/flute/) · [Alto flute](instruments/alto-flute/) · [Bass flute](instruments/bass-flute/) · [Recorder](instruments/recorder/) · [Oboe](instruments/oboe/) · [Oboe d’amore](instruments/oboe-damore/) · [English horn](instruments/english-horn/) · [Clarinet](instruments/clarinet/) · [E-flat clarinet](instruments/eb-clarinet/) · [Bass clarinet](instruments/bass-clarinet/) · [Contrabass clarinet](instruments/contrabass-clarinet/) · [Bassoon](instruments/bassoon/) · [Contrabassoon](instruments/contrabassoon/) · [Soprano saxophone](instruments/soprano-saxophone/) · [Alto saxophone](instruments/alto-saxophone/) · [Tenor saxophone](instruments/tenor-saxophone/) · [Baritone saxophone](instruments/baritone-saxophone/)
- **Brass (13)**: [Trumpet](instruments/trumpet/) · [Piccolo trumpet](instruments/piccolo-trumpet/) · [Cornet](instruments/cornet/) · [Flugelhorn](instruments/flugelhorn/) · [French horn](instruments/horn/) · [Tenor trombone](instruments/trombone/) · [Alto trombone](instruments/alto-trombone/) · [Bass trombone](instruments/bass-trombone/) · [Euphonium](instruments/euphonium/) · [Baritone horn](instruments/baritone-horn/) · [Tuba](instruments/tuba/) · [Sousaphone](instruments/sousaphone/) · [Wagner tuba](instruments/wagner-tuba/)
- **Keyboards and free reeds (12)**: [Piano](instruments/piano/) · [Harpsichord](instruments/harpsichord/) · [Clavichord](instruments/clavichord/) · [Pipe organ](instruments/pipe-organ/) · [Reed organ](instruments/reed-organ/) · [Electric piano](instruments/electric-piano/) · [Clavinet](instruments/clavinet/) · [Celesta](instruments/celesta/) · [Accordion](instruments/accordion/) · [Bandoneon](instruments/bandoneon/) · [Harmonica](instruments/harmonica/) · [Melodica](instruments/melodica/)
- **Tuned percussion (8)**: [Timpani](instruments/timpani/) · [Glockenspiel](instruments/glockenspiel/) · [Xylophone](instruments/xylophone/) · [Marimba](instruments/marimba/) · [Vibraphone](instruments/vibraphone/) · [Tubular bells](instruments/tubular-bells/) · [Steelpan](instruments/steelpan/) · [Handpan](instruments/handpan/)
- **Drums and membranes (13)**: [Concert bass drum](instruments/orchestral-bass-drum/) · [Kick drum](instruments/bass-drum/) · [Snare drum](instruments/snare-drum/) · [Tom-tom](instruments/tom-tom/) · [Floor tom](instruments/floor-tom/) · [Rototom](instruments/rototom/) · [Conga](instruments/conga/) · [Bongos](instruments/bongos/) · [Djembe](instruments/djembe/) · [Tabla](instruments/tabla/) · [Frame drum](instruments/frame-drum/) · [Tambourine](instruments/tambourine/) · [Talking drum](instruments/talking-drum/)
- **Cymbals and auxiliary percussion (8)**: [Clash cymbals](instruments/cymbals/) · [Crash cymbal](instruments/crash-cymbal/) · [Ride cymbal](instruments/ride-cymbal/) · [Hi-hat](instruments/hi-hat/) · [Tam-tam](instruments/tam-tam/) · [Triangle](instruments/triangle/) · [Castanets](instruments/castanets/) · [Wood block](instruments/wood-block/)
- **Japanese instruments (9)**: [Koto](instruments/koto/) · [Shamisen](instruments/shamisen/) · [Biwa](instruments/biwa/) · [Shakuhachi](instruments/shakuhachi/) · [Shinobue](instruments/shinobue/) · [Shō](instruments/sho/) · [Hichiriki](instruments/hichiriki/) · [Taiko](instruments/taiko/) · [Kotsuzumi](instruments/tsuzumi/)

The [nine ensemble plans](ensembles/) group them into an orchestra, a big band, a string quartet and other line-ups. They are plans. Playing a full ensemble is still open work.

## How it works

### What keeps the sound going decides the method

| The player | What is calculated | Code |
| --- | --- | --- |
| Strikes a piano key | Felt hammer, one to three coupled strings per key, soundboard, dampers and pedals | [keisan-grand](instruments/piano/keisan-grand/engine/src/) |
| Plucks a koto | 13 strings, movable bridges, wooden body, the hand that presses behind the bridge | [keisan-koto](instruments/koto/keisan-koto/engine/src/) |
| Plucks another string | The partials of a stiff string, from the place and width of the pluck, with coupling to the body | [modal.rs](shared/keisan/src/modal.rs) |
| Strikes a bar, skin or plate | Its modes of vibration, from the strike position and contact time | [modal.rs](shared/keisan/src/modal.rs) |
| Plays one of the 14 instruments a listener preferred in this form | The contact while it lasts: finger or plectrum, bow hair, or beater | [pluck](shared/keisan-pluck/src/), [bow](shared/keisan-bow/src/), [strike](shared/keisan-strike/src/) |
| Bows or blows another instrument | One period of the bow, reed, lip or air jet, calculated beforehand and then played with breath, noise and vibrato | [cycle.rs](shared/keisan/src/cycle.rs) |

The settings of each instrument are one short file, `instruments/<name>/keisan.rs`.

### From contact to sound

Newer research versions solve the contact itself while you play: every blow of the hammer, every release of a finger and every slip of the bow.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/disclosure/I-087/figures/hammer.dark.svg"><img src="docs/disclosure/I-087/figures/hammer.light.svg" width="400" alt="The hammer meets a moving string. The felt is compressed, pushes back, and the string carries the wave away."></picture>

The felt pushes back harder the more it is compressed, and it loses energy on the way. With compression $`\delta`$, stiffness $`K`$, exponent $`p`$ and loss time $`\tau_f`$, the force on the string is

```math
F = \max\left(0,\; K\left[\delta^{\,p} + \tau_f\,\frac{d(\delta^{\,p})}{dt}\right]\right)
```

The string is already moving when the hammer arrives, so a repeated note does not start the same way twice. A soft blow leaves the felt soft and the tone dark. A strong blow makes it stiff and the tone bright. Nothing switches between recorded layers.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/disclosure/I-087/figures/bow.dark.svg"><img src="docs/disclosure/I-087/figures/bow.light.svg" width="400" alt="The bow hair grips the string, pulls it along and lets go once per period. A model of the player listens and corrects the pitch."></picture>

A bowed string alternates between sticking and slipping. Too little force and it whistles, too much and it scratches. The program tracks the friction at the contact point and a model of the player keeps the pitch steady.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/disclosure/I-087/figures/pluck.dark.svg"><img src="docs/disclosure/I-087/figures/pluck.light.svg" width="400" alt="A finger pulls the string aside and lets it slip. The bridge passes the motion to the body, which moves the air."></picture>

A fingertip lets go slowly and softens the sound. A plectrum lets go at once and keeps it bright. The body then decides which frequencies reach the air.

All equations, symbols, working ranges and alternatives are in [I-087](docs/disclosure/I-087/). The same material is written as a [paper](docs/disclosure/I-088/) with a [PDF](docs/disclosure/I-088/paper.en.pdf).

### Which version am I hearing?

| Version | Instruments | State |
| --- | --- | --- |
| Playable models: [piano](docs/disclosure/I-076/), [99 others](docs/disclosure/I-077/), [koto](docs/disclosure/I-083/), [14 chosen by ear](docs/disclosure/I-096/) | 100 | The sound of the web page and the plugins |
| [Contact models](docs/disclosure/I-089/): [piano](instruments/piano/keisan-grand-strike/engine/), [plucked](shared/keisan-pluck/), [bowed](shared/keisan-bow/), [drums, bars and cymbals](docs/disclosure/I-091/), [winds](docs/disclosure/I-093/), [electric and clavichord strings](docs/disclosure/I-094/) | 99 | Fourteen are now playable. The others are experimental, and replace a playable model only after someone has compared them by ear |
| [Single-note models](shared/voices/) and [violin](instruments/violin/) | 99 | Earlier work. They simulate feedback inside the instrument, one note at a time |
| [Piano research engines](README.en.md) | 1 | Earlier work on tone, tuning, microphones and performance |

To hear an experimental version, save the score above as `score.txt` and run:

```sh
cargo run --release --locked --manifest-path shared/keisan-bow/Cargo.toml -- cello score.txt cello.wav
```

## Measurements

The project compares its output with published measurements where they exist, and with physical limits where they do not.

<img src="docs/disclosure/I-089/figures/felt.en.png" width="720" alt="Line charts. Harder felt raises the highest strong partial of the piano toward the values published for real pianos.">

| Question | Result | Study |
| --- | --- | --- |
| Do all plugins build and run on Windows and macOS? | 100 of 100 built. Their peak levels matched Linux within 0.002 dB | [I-080](docs/disclosure/I-080/) |
| Does a loud middle C on the piano reach high enough? | Partials reach 6.8 kHz, up from 4.4 kHz. A real piano reaches about 7 kHz | [I-089](docs/disclosure/I-089/) |
| Does a piano note last long enough? | 1.34 s to fall by 20 dB, averaged over seven keys, up from 0.88 s. A measured upright took 2.4 s. **Still too short** | [I-089](docs/disclosure/I-089/) |
| Does the bowed string settle into regular slips? | At least 94 % of the keys in all six instruments at every strength tested. The worst case was 48 % before | [I-089](docs/disclosure/I-089/) |
| Does an automatic classifier recognise the piano better? | No. Its score for “piano” went from 0.58 to 0.54 after the changes above. **Better measurements did not raise it** | [I-089](docs/disclosure/I-089/) |

### How far can it go without anyone listening?

The contact models were built and corrected by an AI agent using measurements alone, before anyone had heard them. That made an experiment possible. [I-090](docs/disclosure/I-090/) records in advance which version the measurements favour for 28 pairs, and later records do the same for other instruments. One person has now listened to 59 pairs without knowing which was which. **The measurements agreed with 17 of the 28 clear choices, no better than their stated confidence.** The ear found faults that the numbers had missed, such as a piano hammer that was too hard. See [I-095](docs/disclosure/I-095/).

## What is not known yet

- **Realism.** No one has tested whether listeners take these sounds for real instruments.
- **Calibration.** Dimensions and materials are typical values. No model is fitted to one real instrument.
- **DAWs.** The plugins were checked in a separate host. They have not been tested in a digital audio workstation.
- **Simplifications.** Winds and brass in the playable set replay a calculated period, so they do not overblow or squeak. Most drums and bars simplify the contact and the air.
- **Ensembles.** One plugin that holds all 100 instruments does not exist.

Each study ends with its own list of failures and open questions.

## Repository map

| Path | Contents |
| --- | --- |
| [`instruments/`](instruments/) | One folder per instrument: design, plan and settings. The piano, violin and koto also have engines |
| [`shared/keisan/`](shared/keisan/) | Engine of the playable models, plugin generator and moving instrument diagrams |
| [`shared/keisan-pluck/`](shared/keisan-pluck/), [`shared/keisan-bow/`](shared/keisan-bow/) , [`keisan-strike/`](shared/keisan-strike/) | Contact models, used by 14 instruments |
| [`shared/voices/`](shared/voices/) | Earlier single-note models |
| [`shared/microphones/`](shared/microphones/), [`shared/human-acoustics/`](shared/human-acoustics/) | Microphones and people in the room |
| [`ensembles/`](ensembles/) | Nine line-ups |
| [`docs/acoustics/`](docs/acoustics/) | Short explanations of the physics |
| [`docs/disclosure/`](docs/disclosure/) | Numbered studies with data, programs and file fingerprints |
| [`agent/`](agent/) | The skill and script for AI agents |
| [`site/`](site/) | The web page |

To run the tests of the playable models:

```sh
cd shared/keisan && cargo test --release --locked
```

## Research and verification

Every study has a number, a fixed date and a list of SHA-256 fingerprints. Published studies are never edited. A correction gets a new number and says what was wrong. You can [check the whole history](docs/disclosure/#verify-the-publication-history) with Git and Python.

The methods are published openly so that anyone can read, use and build on them, and so that they are on record as prior work. The comparisons with patents in the [United States](docs/disclosure/I-074/prior-art.md) and [Japan](docs/disclosure/I-078/prior-art-jp.md) describe technical differences. They are not legal advice.

Good places to start:

- [I-087](docs/disclosure/I-087/): equations for struck, plucked and bowed strings
- [I-091](docs/disclosure/I-091/): equations for drums, bars, cymbals, steelpan and electric piano
- [I-093](docs/disclosure/I-093/): equations for reeds, brass, free reeds, flutes and organ
- [I-102](docs/disclosure/I-102/): neighbouring keys evened out in loudness, with the cancellations inside the body worked out
- [I-101](docs/disclosure/I-101/): the blowing of saxophones and clarinets chosen key by key, with the start of the note in view
- [I-099](docs/disclosure/I-099/): notes of wind instruments started and stopped by the tongue
- [I-098](docs/disclosure/I-098/): an organ blown by a steady wind, and where a wind instrument changes register
- [I-097](docs/disclosure/I-097/): why reed notes jump to another register, and how to make it rarer
- [I-095](docs/disclosure/I-095/): a person's answers against the predictions of I-090, I-091 and I-094
- [I-094](docs/disclosure/I-094/): equations for electric guitar, electric bass, clavinet and clavichord
- [I-089](docs/disclosure/I-089/): what the measurements found wrong and how it was corrected
- [I-077](docs/disclosure/I-077/): how 99 instruments share one engine
- [I-074](docs/disclosure/I-074/) and [I-075](docs/disclosure/I-075/): experimental designs and implementation plans for all 100
- [Piano research notes](README.en.md): the earlier piano, experiment by experiment

Many detailed experiment logs are in Japanese.

## Cite

To cite the playable models or the full set, use the [I-084 archive](https://doi.org/10.5281/zenodo.25855448), DOI `10.5281/zenodo.25855448`. [CITATION.cff](CITATION.cff) has the details. To cite a later study, give its number and the commit.

Earlier work has its own DOIs: [each of the 100 single-note models](docs/disclosure/I-073/) with [BibTeX](docs/disclosure/I-073/instruments.bib), their [collection](https://doi.org/10.5281/zenodo.25823373), the [piano model](https://doi.org/10.5281/zenodo.25824796) and [Nocturne Response 0.1.0](https://doi.org/10.5281/zenodo.25822864).

## License

The original code, documentation and measurements are available under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE) and the [third-party notices](instruments/piano/licenses/) for attribution and exceptions.

The name comes from the Old Norse *hljómr*, meaning sound or melody.
