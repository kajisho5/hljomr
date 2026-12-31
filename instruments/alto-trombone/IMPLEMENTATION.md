# Alto trombone · The same slide error on a shorter bore

**ATB · I-075 · Proposed implementation 54/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "ATB"`, call `start(48000, 60, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.090800, centroid 403.654164 Hz and PCM SHA-256 `5e9ac1a82835023e606415f999b6b56d6240cc5af0f7bd2fbbc6d3079076175e`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_atb.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Add twice the signed slide-position error to the alto length. For each resonance compare the local slope with the ideal tube prediction −1200 log₂(1+2x/L).

**State and update order.** Hold the impedance geometry and evaluate peaks at three slide offsets. Track each by continuity from the central peak, compute cents relative to its own centre and use a centred difference over 6 mm. Repeat with tenor length.

**Limiting-case test.** For the uniform tube the slope tends to −2400/(L ln 2) cents per metre. Zero offset gives zero shift for every mode. Reject jumps to an adjacent peak.

## Run the comparisons

Offset the slide by −3, 0 and +3 mm at resonances 3, 5 and 7. Repeat on a tenor with the same absolute offset.

| Case | `offset_mm` | `mode` |
| --- | --- | --- |
| ATB-01 | -3 | 3 |
| ATB-02 | -3 | 5 |
| ATB-03 | -3 | 7 |
| ATB-04 | 0 | 3 |
| ATB-05 | 0 | 5 |
| ATB-06 | 0 | 7 |
| ATB-07 | 3 | 3 |
| ATB-08 | 3 | 5 |
| ATB-09 | 3 | 7 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`peak_Hz`, `slope_centpmm`, `error_cent`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure cents per millimetre and the remaining lip-induced correction. Reject a length-only model giving equal slopes at different acoustic lengths.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument ATB
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_atb
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_atb -- ATB-01 48000 128 1
```

Keep ATB on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
