# Oud · A fretless stop moving across two strings

**OUD · I-075 · Proposed implementation 27/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "OUD"`, call `start(48000, 50, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.362234, centroid 311.383338 Hz and PCM SHA-256 `d1c68b0a2aa601086d4d8a1d6f1ab4be150977ac9351ab8f83f11788d3290bf4`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_oud.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Move the reflecting point continuously and apply velocity loss over a finite finger patch. Keep the two effective lengths separate during a slide.

**State and update order.** Store two moving reflection coordinates and a velocity field. Map each delayed ramp u to L0·2^(−rise·u/12). Interpolate velocity over a 4 mm patch and scatter the dissipative force using the transpose of the same weights.

**Limiting-case test.** In the symmetric control simultaneous fingers give zero pitch difference. Constant geometry has zero boundary work. Patch heat stays nonnegative.

## Run the comparisons

Rise by 1, 2 and 3 semitones in 200 ms. Compare simultaneous fingers with a 6 ms lag and a pitch-only slide.

| Case | `rise_st` | `lag_ms` |
| --- | --- | --- |
| OUD-01 | 1 | 0 |
| OUD-02 | 1 | 6 |
| OUD-03 | 2 | 0 |
| OUD-04 | 2 | 6 |
| OUD-05 | 3 | 0 |
| OUD-06 | 3 | 6 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`length_mm`, `difference_cent`, `patch_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Record differential instantaneous frequency and high-mode decay. Reject unexplained phase resets at fractional sample crossings.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument OUD
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_oud
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_oud -- OUD-01 48000 128 1
```

Keep OUD on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
