# What happens after a string is set in motion?

**HLJOMR · Defensive publication I-059 · 31 December 2026 JST**

[100 instrument designs](../I-058/instruments.md) · [Source and license](../../../) · [Publication history](../) · [Verify the evidence](../#verify-the-publication-history)

Bow a violin string. The other strings can ring without being touched. A trumpet sends pressure back toward the lips. A percussionist can stop a vibrating bar by touching it. This release makes those interactions explicit in a set of open-source Rust models.

We publish the methods, code, assumptions, failed trials and measurements so others can inspect them or cite the exact work as potential prior art. The collection covers 100 instruments. The piano and violin have dedicated engines. The other 98 are single-note research models built around four shared families. Their parameters are provisional.

## Try the experiment

From the repository root, use Rust with Cargo and FFmpeg. Start at low volume. This plays six pairs of isolated notes. Each pair lasts four seconds.

```sh
cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml --example gesture | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

First listen to the steady note, then the changed one. The cello, flute and trumpet use a drop and recovery in bow or breath effort. The harp, vibraphone and cymbals demonstrate damping half a second into the second note. The [example](../../../shared/voices/examples/gesture.rs) uses the same initial conditions for both takes.

## What changed in the models?

### Six bowed instruments

The [shared bridge](../../../shared/bridge/src/lib.rs) represents each idle open string with three damped modes. For an outgoing wave w and a modal velocity y, exchange energy by setting `w′ = c w − s y` and `y′ = s w + c y`. Here `s² = 7 L/(R n)`, `c² = 1 − s²`, n is the partial number, R the internal sample rate and L a dimensionless loading control. This rotation preserves the sum of squares. The mode rotates at n times its open frequency and decays at `2.6 + 0.5 n²` per second. The returned wave reaches the bow through the bridge delay. The average of outgoing and returned waves feeds the body.

The [violin](../../../instruments/violin/src/lib.rs) uses its selected string and A4 tuning. [Five more instruments](../../../shared/voices/src/bow.rs) use the highest open string at or below the requested pitch, falling back to the lowest string. Each has its own open notes, for example [cello](../../../instruments/cello/voice.rs) and [erhu](../../../instruments/erhu/voice.rs). These five models use L = 0.23. The violin's separate waveguide was more sensitive. Of 372 violin trials, 10 failed the existing limits at L = 0.16 and two at 0.016. At 0.003 all passed. The largest absolute pitch error changed from 5.03 to 4.53 cents. We used these cases while adjusting the model. [Violin measurements](violin.csv)

### 19 plucked and keyboard instruments

The [release pulse](../../../shared/voices/src/contact.rs) replaces an instantaneous impulse. For duration N samples and sample centre t, use `12 t (N − t)/(N (2 N² + 1))` inside the contact window. Its sum is one. A [pluck](../../../shared/voices/src/struck.rs) at fractional position p and touch v lasts `(0.00011 + 0.0018 p)/(0.55 + v)` seconds. The second course, when present, starts 2 ms later. A compliant one-sided contact follows positive displacement beyond a threshold with a 3.7 kHz pole. Its change excites the buzz. On release, partial n receives additional loss of `12 + 2.4 sqrt(n) + 6 sin²(0.18 π n)` per second. The previous envelope attenuated all modes equally.

### 41 winds and reeds

The [bore model](../../../shared/voices/src/pipe.rs) returns the previous filtered pressure to the next flow calculation. With mouth level l and filtered bore output b, smooth `l b/(1 + |b|)` and multiply by a driver-specific coefficient. Subtract the result from both pressure and aperture drive. Divide modal gain and quality factor by `1 + 0.055 sqrt(f/440) (220/f0)^0.75`, using mode frequency f and nominal fundamental f0 in Hz. This is a reduced wall-loss model. Pitch is still prescribed. The oscillator cannot predict register changes from fingering or bore geometry.

For 13 brass models, a first-order filter approximates the radiation transition at `343/(π D)` Hz for assumed bell diameter D in metres. Subtract 42% of the low-pass component. The [horn](../../../instruments/horn/voice.rs) also shades the high band by 36% to approximate a hand in the bell. During development the largest absolute normalized waveform inner product at middle C rose to 0.997591 with the bell filter alone. The previous release measured 0.995440. With hand shading the largest value was 0.991188. Waveform similarity cannot establish realism. [Additional measurements](extra.csv)

### 33 struck instruments

The [struck models](../../../shared/voices/src/struck.rs) distribute the mallet impulse over the contact interval. A second damped mode exchanges velocity with the first. The angle per sample is the material's coupling rate divided by sample rate. A membrane uses a frequency ratio of 1.12 and 29 radians per second. An electric piano tine uses 1.004 and 11 radians per second. For plates the random excitation scales with the inverse square root of sample rate and of decay time above one second. This reduces excess energy in long cymbal tails. Manual damping adds up to 54 inverse seconds of modal loss. The partner mode represents a reduced interaction, not a measured second surface.

### Grand piano

The [research keyboard](../../../instruments/piano/physics/src/lib.rs) has a new optional felt loss setting. If u is the change in nonnegative compression per second, multiply the elastic force by `1 + loss u/(1 + |u|)`, with u expressed relative to 1 m/s. Loading and unloading now differ at the same compression. We compared 0 and 0.18 at two strengths on A1, C4, D6 and C7. All eight pairs differed. The RMS change ranged from −0.17 to −0.03 dB. The reference keyboard, browser and plugin defaults are unchanged. [Piano measurements](felt.csv)

## What failed?

A sweep of all 73 accepted MIDI inputs (24–96) across 98 instruments found full-scale excursions in **138 of 7,154 cases** in the earlier release. Looking only at the first 200 ms caught 125. An intermediate revision cleared the attack check but still had six late excursions on cello and tam-tam. We adjusted individual gains and excitation, then repeated the two-second test. [Results by instrument](grid.csv)

The final pre-protection sweep had **zero excursions**. We also added a continuous output safety curve above 0.90. The sweep reads the signal before that curve. This test uses maximum touch, one second held, one second released, default variation and 48 kHz. Inputs include notes outside practical playing ranges. It does not cover mixed voices or every expressive trajectory.

The separate [392 reference renders](results.csv) and [294 additional cases](extra.csv) passed the existing thresholds. Across the 455 targeted pitch estimates, maximum absolute error was 3.678 cents. Test inputs overlap. These are engineering checks on synthesized output. No blind listening study or independent calibration on real instruments was performed.

## Reproduce the measurements

Use a full Git clone with Python 3, NumPy and Rust. We used Linux, Cargo 1.101.0 and NumPy 2.3.5. Review historical code before running it. Run in Bash at the root of this revision. The full sweep processes over a billion samples across both versions.

```sh
set -eo pipefail
export OPENBLAS_NUM_THREADS=1
out=$(mktemp -d)
mkdir "$out/old"
git archive db521bcbc9157935c93c837ee5ac26fa8cf42ce0 instruments shared/voices | tar -x -C "$out/old"
mkdir -p "$out/old/shared/voices/examples"
sed 's/v.raw_sample()/f64::from(v.sample())/' shared/voices/examples/grid.rs > "$out/old/shared/voices/examples/grid.rs"
cargo run --manifest-path "$out/old/shared/voices/Cargo.toml" --release --locked --offline --example grid > "$out/old.csv"
(
  cd shared/voices
  cargo run --release --locked --offline --example grid > "$out/new.csv"
  python3 grid.py "$out/old.csv" "$out/new.csv" > "$out/grid.csv"
  cargo run --release --locked --offline -- probe | python3 measure.py > "$out/results.csv"
  python3 compare.py target/release/hljomr-voices > "$out/extra.csv"
)
(cd instruments/violin && cargo run --release --locked --offline --example probe | python3 measure.py > "$out/violin.csv")
(cd instruments/piano/physics && cargo run --release --locked --offline --example felt | python3 examples/felt.py > "$out/felt.csv")
for name in grid results extra violin felt; do cmp "$out/$name.csv" "docs/disclosure/I-059/$name.csv"; done
```

Floating-point results can vary with the toolchain. The older version had no output guard, so the historical sweep uses its public sample method. The [new sweep](../../../shared/voices/examples/grid.rs) calls the pre-protection method.

## What the public record establishes

The [earlier signed release](https://github.com/kajisho5/hljomr/commit/db521bcbc9157935c93c837ee5ac26fa8cf42ce0) covered I-054 through I-058. Its [Rekor entry](https://rekor.sigstore.dev/api/v1/log/entries?logIndex=4661725101) records a signature at 04:32:37 UTC on 31 December 2026. That signature applies only to those earlier records. Verify this release against its [own manifest](../I-059.sha256) and the [main-branch workflow](https://github.com/kajisho5/hljomr/actions/workflows/research.yml).

Each timestamp applies to its signed contents. A public disclosure can help establish prior art. Whether a patent claim is affected depends on what was disclosed, the applicable date, the claim and the jurisdiction. This project does not guarantee rejection of a patent or establish freedom to operate.
