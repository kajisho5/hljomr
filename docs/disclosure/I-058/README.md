# What can someone reproduce from HLJOMR?

31 December 2026 (JST) · I-058 · [100 instruments](instruments.md) · [Research records](../)

A reader can start with an instrument, find the code that produced a result and repeat the calculation. This study adds a historical index and verification tools. It introduces no change to the sound engines.

## Which version shows what?

| Study | Evidence | Scope |
| --- | --- | --- |
| [I-054](https://github.com/kajisho5/hljomr/pull/59) | Plans for 100 instruments | 98 were proposals at this point. A proposed experiment does not show a working implementation. |
| [I-055](https://github.com/kajisho5/hljomr/pull/60) | First working versions of the 98 single-note models | Four reference renders per instrument. |
| [I-056](https://github.com/kajisho5/hljomr/pull/61) | Revised brass and double bass models | Four reference renders and three additional inputs per instrument. The technical descriptions below refer to this version. |
| [I-057](https://github.com/kajisho5/hljomr/pull/62) | English guides | No change to the synthesis methods. |

[GitHub event records](events.json) list PR creation and merge times in UTC. [Access observations](access.json) record separate requests made on 31 December 2026 without a GitHub login. All four manifest responses matched the local files. These observations establish what we retrieved during this check. They cannot date earlier access or show that a PR had its final contents when it opened.

## One example you can follow

Look up **DBS** in the [index](instruments.md). The [earlier setup](https://github.com/kajisho5/hljomr/blob/6041ecd70b62c20c524746058b3d3c8af25e6283/instruments/double-bass/voice.rs) places the bow at 0.145 of the string length and uses a friction scale of 2.90. The [revision](https://github.com/kajisho5/hljomr/blob/937b7847b89ff01b567269220287773675413a49/instruments/double-bass/voice.rs) uses 0.157 and 3.12. These are model parameters.

At 48 kHz, play MIDI 30 at strength 0.61. The revised model measures −0.438 cents relative to equal temperament. Find the row beginning with `double-bass,DBS,bow,down` in the additional measurements. This pitch result says little about the realism of the bow noise. The note was used during development.

## How the sound travels

The [index](instruments.md) links each plan to the applicable Rust implementation, settings and measurement rows. All equations here summarize the code at I-056. The descriptions were written for I-058.

- **Bowed strings.** Two returning waves meet at a fractional bow position. At twice the sample rate, subtract both incoming velocities from the tracked bow velocity. For the five shared models, switch to slip when the absolute mismatch exceeds 0.76 times the tracked load, or 0.36 if already slipping. During sticking, add the mismatch to both outgoing waves. During slipping, use speed-dependent friction with a small noise term. The separate violin engine includes string impedance and stopping position.
- **Plucked strings.** For partial n, fundamental f and stiffness B, use `n f sqrt((1+B n²)/(1+B))`. Weight by `sin(π n p)/n` at pluck position p. A pickup adds a second spatial weighting. A second course can enter 2 ms later. Stop at 36 modes or 43% of sample rate. Higher modes decay faster.
- **Winds and free reeds.** A prescribed pitch drives a pressure-dependent oscillator. Apply a jet, reed or lip flow curve, remove steady flow, then excite up to 14 harmonic resonances and a broad formant. A cylindrical reed reduces even-mode gain to 8%. These approximations do not predict fingering transitions.
- **Brass.** With oscillator output x and scaled displacement z, lip flow uses `max(0, opening/1000 + z) (1 + 0.8x + 0.5x²)`. For mode frequency divided by cup frequency r, multiply its gain by `0.55 + 1.10/(1 + (2.3(r − 1/r))²)`. Several timbres remain close. The parameters were chosen by experiment.
- **Struck instruments.** Contact width in seconds is `0.001 contact_ms/(0.35 + touch)`. Attenuate each mode at frequency f by `1/(1 + (width f)²)`. Apply material-dependent decay and a transient pitch sweep. The material labels select reduced models.
- **Piano.** The bridge receives signed contributions from string modes. Contact coefficients distribute the reaction across soundboard modes. Halving coupling halves the contact terms while retaining string tuning. With zero coupling, striking MIDI 60 leaves the octave string at rest in the cited test.
- **Microphones and people.** The [room model](https://github.com/kajisho5/hljomr/blob/937b7847b89ff01b567269220287773675413a49/shared/microphones/capture.js#L37-L61) evaluates reflected paths for the walls, floor, ceiling and lid. Distance and sound speed determine delay. The [person model](https://github.com/kajisho5/hljomr/blob/937b7847b89ff01b567269220287773675413a49/shared/human-acoustics/src/lib.rs#L207-L249) separates direct transmission from three scattering paths. Each path has two travel distances and three gain bands. These are separate experiments with uncalibrated coefficients.

## Repeat the measurements

Run in Bash from a full clone. This extracts a specific historical version in a temporary directory. Review that source before running it. The numerical checks need Cargo, Python with NumPy and Node.js. The commands keep the results locally.

```sh
set -eo pipefail
export OPENBLAS_NUM_THREADS=1
dir=$(mktemp -d)
git archive 937b7847b89ff01b567269220287773675413a49 | tar -x -C "$dir"
cd "$dir"
sha256sum --quiet -c docs/disclosure/I-056.sha256
(
  cd shared/voices
  cargo run --release --locked --offline -- probe | python3 measure.py > "$dir/reference.csv"
  python3 compare.py target/release/hljomr-voices > "$dir/extra.csv"
  cmp "$dir/reference.csv" ../../docs/disclosure/I-056/results.csv
  cmp "$dir/extra.csv" ../../docs/disclosure/I-056/extra.csv
)
(
  cd instruments/violin
  cargo run --release --locked --offline --example probe | python3 measure.py > "$dir/strokes.csv"
  cmp "$dir/strokes.csv" results.csv
)
cargo test --release --locked --offline --manifest-path instruments/piano/physics/Cargo.toml --lib coupling
cargo test --release --locked --offline --manifest-path instruments/piano/physics/Cargo.toml --lib uncoupled_keyboard
cargo test --release --locked --offline --manifest-path shared/human-acoustics/Cargo.toml
for file in shared/microphones/*.test.js; do node "$file"; done
```

On Linux with Cargo 1.101.0 and NumPy 2.3.5 the archived version reproduced all three CSVs byte for byte (392 reference, 294 additional, 372 violin rows). Two piano coupling checks, seven human acoustics tests and 23 microphone tests passed. Different math libraries or compilers can change low-order digits. The additional renders include a final fade. Avoid comparing their tail levels directly with the reference set.

## Publication checks

The previous gate allowed a JSON input change without a report. It also accepted a blank report. The [new tests](../../../tools/test_disclosure.py) cover these cases and simulate a record edited and then restored on the main line. The [verification guide](../#verify-the-publication-history) explains how to check historical files and signed manifests. A signature created now cannot establish that a technical detail was public before its recorded release.
