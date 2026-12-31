# Crash cymbal · Transfer to high modes after a crash

**CRC · I-075 · Proposed implementation 91/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the plate path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "CRC"`, call `start(48000, 65, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.226723, centroid 4772.920197 Hz and PCM SHA-256 `761f7e8c0378d69d523c5457fad398f468df925e113b4f681269c18ad062267d`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_crc.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Couple low flexural modes to higher modes through a shared stretching energy proportional to the squared sum of weighted modal displacements squared. Derive each reaction from the same potential.

**State and update order.** Store low and high banks and s=Σaᵢqᵢ². From potential κs²/4 apply −κsaᵢqᵢ and account for the cross energy once. Seed both banks through the mallet shape, never through a continuing noise source. Record lift time.

**Limiting-case test.** Check the gradient numerically. This diagonal law cannot excite an exactly zero high bank from rest after lift. Reject a claimed spontaneous onset without initial projection or another documented coupling.

## Run the comparisons

Strike at 1, 2 and 4 m/s with geometric coupling on and off. Remove sustained random forcing and compare at doubled integration rate.

| Case | `strike_mps` | `geometry` |
| --- | --- | --- |
| CRC-01 | 1 | linear |
| CRC-02 | 1 | stretch |
| CRC-03 | 2 | linear |
| CRC-04 | 2 | stretch |
| CRC-05 | 4 | linear |
| CRC-06 | 4 | stretch |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`low_J`, `high_J`, `peak5k_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure time to peak above 5 kHz and low-mode energy lost. Reject late treble growth with no source of work or an effect dominated by aliasing.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument CRC
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_crc
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_crc -- CRC-01 48000 128 1
```

Keep CRC on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
