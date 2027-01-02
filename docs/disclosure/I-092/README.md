# One Rust command to hear, find and build the instruments

**HLJOMR, defensive publication I-092, 1 January 2027 JST**

[日本語](README.ja.md) · [Program](../../../shared/keisan/cli/) · [Agent skill](../../../agent/skills/physical-modeling/SKILL.md) · [Manifest](../I-092.sha256) · [Verify the evidence](../#verify-the-publication-history)

Until now a reader needed Python as well as Rust to render a sound or to write a plugin project. Two Python scripts did that work, and one of them started a Rust program for the sound. This study replaces both with one command in Rust. No sound changes.

```sh
cargo install --git https://github.com/kajisho5/hljomr hljomr
hljomr list
hljomr play koto koto.wav --notes "62 67 69"
```

## How it works

- The settings of 99 instruments, the piano and the table of DOIs are compiled into the command. `list` and `play` therefore need no copy of the repository, no recording and no network after the installation.
- `play` turns notes or a score into events, sorts them by time, and runs the model in blocks of 32 samples at 48 kHz. An event falls on its own sample. The output is a WAV file with two channels of 32-bit floating point numbers.
- `source` prints links to the files behind a sound, at the commit the command was built from, and the citation. If the `git` command is missing during the build, the commit is read from the `.git` folder.
- `plugins` writes one plugin project per instrument for the checkout around the current folder, then `HLJOMR_HOME`, then a clone in `~/.cache/hljomr`. An installed command may hold older settings than that checkout. It therefore builds the command of the checkout and lets it write the projects. The clone is brought up to date on each run. Without a network the existing clone is used, with a message. `HLJOMR_HOME` may be a relative path.
- Paths in the plugin projects are relative and use `/` on every system. A file is written only when its content changes, so a repeated run does not start a new build.

| Before | Now |
| --- | --- |
| `python3 agent/skills/physical-modeling/scripts/hljomr.py` from [I-081](../I-081/) | `hljomr list`, `play`, `source` |
| `python3 shared/keisan/plugins.py` from [I-077](../I-077/) | `hljomr plugins` |

Earlier records still name the two scripts. They remain in the commits of those records.

## Checks

| Compared with the Python scripts | Result |
| --- | --- |
| List of 100 instruments | same text |
| Plugin projects of 99 instruments | same files |
| WAV files of 100 instruments, one note and then the lowest and highest key together | same bytes |
| An edited copy of the repository, seen from an installed command | the projects follow the edited copy |
| Scores with a bend (shakuhachi) and with a pedal (piano) | same bytes |

Four tests cover the list, the scores, both engines and the links in the plugin projects. Faulty input gives a message with the line number. The Python script passed a score on without checking its words.

## Other ways to do it

The models can also be built into a desktop program, a library with a C interface, a web page, a server, or a plugin that holds all instruments. A command can read MIDI files, MusicXML or live MIDI, and write FLAC, several channels or a stream. Settings can be compiled in, read from files while running, or sent by another program.

## Limits

- The comparison ran on Linux with Rust 1.100.1. The workflow for Windows and macOS uses `hljomr plugins` and not `play`.
- The installed command keeps the settings from its installation. To hear a changed file, run the command from the checkout as the main README shows.
- Scores are plain text. MIDI files cannot be read.
- The tools that seal and check these research records are still written in Python. They are not needed to use the instruments.

## Reproduce

```sh
cargo test --release --locked --manifest-path shared/keisan/cli/Cargo.toml
```

To undo this study, revert its commit. Code is under Apache-2.0.
