<h1><picture><source media="(prefers-color-scheme: dark)" srcset="site/files/logo-dark.svg"><img src="site/files/logo.svg" alt="HLJOMR" height="72"></picture></h1>

**[Play all 100 instruments in your browser](https://hljomr.seventh-well.com/)**

[日本語](README.ja.md) · [Instrument catalog](instruments/) · [Piano research](README.en.md) · [Apache 2.0](LICENSE)

[Implementation plans for all 100 instruments](docs/disclosure/I-075/) · [642 proposed test cases](docs/disclosure/I-075/cases.csv)

[100 experimental designs](docs/disclosure/I-074/) · [Prior work and patent review](docs/disclosure/I-074/prior-art.md)

HLJOMR is an open-source project that explores how musical instruments make sound. Its Rust models calculate how a string vibrates, how air moves through a pipe, or how a drumhead responds to a strike. You can change the way a note starts and hear how that changes its tone.

The collection covers **100 instruments**. The grand piano and violin have dedicated engines. The other 98 are early models that play one note at a time. They generate sound without a library of instrument recordings.

## Build on it with an AI agent

Every instrument also has a [playable model](docs/disclosure/I-077/) that handles chords and can be built as a plugin. The physical modeling skill lets an agent list the 100 instruments, render any of them to a WAV file and find the source to change. It loads when you ask for work on an instrument model.

In Claude Code:

```text
/plugin marketplace add kajisho5/hljomr
/plugin install hljomr@hljomr
```

In other agents that read [Agent Skills](https://agentskills.io/), with Node.js:

```sh
npx skills add kajisho5/hljomr
```

You can also run [the script](agent/skills/physical-modeling/scripts/hljomr.py) yourself. It needs Python and Rust. Agents without skills can start from [llms.txt](llms.txt).

```sh
python3 agent/skills/physical-modeling/scripts/hljomr.py play koto koto.wav --notes "62 67 69"
```

## Play the grand piano

Download [Nocturne Response 0.1.0](https://github.com/kajisho5/hljomr/releases/tag/nocturne-response-v0.1.0) for Windows, macOS or Linux. Compare Stage and Player to hear what early reflections add. The [Mac signing notes](instruments/piano/nocturne-response/MAC-SIGNING.md) distinguish the public download from the notarized 0.2.0 research build.

## Cite the research

To cite the playable models or the full set, use the [I-084 archive](https://doi.org/10.5281/zenodo.25855448). Each instrument also has its own DOI for its earlier model. Find the [100 model citations](docs/disclosure/I-073/), download [BibTeX](docs/disclosure/I-073/instruments.bib) or browse the [source files and measurements](docs/disclosure/I-067/instruments.md). Those earlier models are also archived together as the [I-067 collection](https://doi.org/10.5281/zenodo.25823373).

For piano, cite the [physical model](https://doi.org/10.5281/zenodo.25824796) for the research code or [Nocturne Response 0.1.0](https://doi.org/10.5281/zenodo.25822864) for the released plugin. [Experiments 1762–1891](docs/disclosure/I-067/) describe how the two relate.

## Hear the difference

Try a flute and a clarinet playing the same middle C. Listen for the breath at the start of the flute note and the stronger odd harmonics in the clarinet.

Install [Rust with Cargo](https://rustup.rs/) and [FFmpeg with ffplay](https://ffmpeg.org/download.html). In a terminal, run these commands. Start with your speakers or headphones turned down.

```sh
git clone https://github.com/kajisho5/hljomr.git
cd hljomr/shared/voices
cargo run --release --locked --offline -- flute 60 0.61 | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
cargo run --release --locked --offline -- clarinet 60 0.61 | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

Each command plays two seconds of sound. The first build takes longer. The number 60 selects middle C. The last number sets how strongly the note is played, from 0 to 1. Try changing it to 0.35 or 0.85.

[Choose another instrument](instruments/) · [Playback and troubleshooting](shared/voices/)

## What you can explore

| Model | What to listen for |
| --- | --- |
| [Grand piano](instruments/piano/) | How a hammer strike sets other strings ringing through a shared soundboard, and how the pedals change the decay. |
| [Violin](instruments/violin/) | How moving the bow closer to the bridge changes the tone of the same A. |
| [98 single-note instruments](shared/voices/) | How a pluck, a breath or a strike shapes the first moments of a note and the sound that follows. |
| [Microphones](shared/microphones/) and [people in the room](shared/human-acoustics/) | How microphone direction, distance and a nearby person can affect what reaches a listener. |

The [nine ensemble plans](ensembles/) describe possible groups of players. Full ensemble playback and a plugin containing all 100 instruments are still open projects. The repository contains source code and local listening examples. The piano listening room is access-restricted.

## How we check the sound

Our [defensive publication](docs/disclosure/I-059/) documents 100 instrument models, their assumptions and reproducible tests. In a two-second sweep of 7,154 single notes across 98 instruments, full-scale excursions fell from 138 cases to zero before output protection. The sweep includes pitches outside some instruments’ playing ranges. A separate set covers 686 reference and comparison cases. We check for silence, excessive peaks and changes in tone. For strings and winds, we also measure pitch. These checks help catch errors. They cannot tell us whether a listener would mistake the result for a real instrument.

Follow an instrument from its [design to its code and measurements](docs/disclosure/I-058/instruments.md). You can [verify a published version](docs/disclosure/#verify-the-publication-history) with Git and Python.

The [research record](docs/disclosure/) ties each study to its code, test conditions and results. Many detailed experiment logs are in Japanese. The [English piano notes](README.en.md) explain how the piano changed over time.

## License

The original code, documentation and measurements are available under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE) and [third-party notices](instruments/piano/licenses/) for attribution and exceptions.

The name HLJOMR comes from the Old Norse *hljómr*, meaning sound or melody.
