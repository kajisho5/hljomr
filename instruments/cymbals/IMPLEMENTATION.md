# Clash cymbals · Travelling contact along two cymbal rims

**CYM · I-075 · Proposed implementation 90/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the plate path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "CYM"`, call `start(48000, 62, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.198400, centroid 4025.231299 Hz and PCM SHA-256 `e72b2dd38233e82964bc2215730878e204223fabe2f9fd35fc5b79e6b97a99b7`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_cym.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Use 16 opposing rim points on tilted flexible plates. Resolve normal approach locally and distribute each reaction through the plate modes with reversed sign on the other plate.

**State and update order.** Keep paired plate modes and a bit per azimuth. Advance both surfaces to a common instant and sum equal-width contact loads. Compute centroid vector ΣF(cosθ,sinθ)/ΣF before extracting angles. Mask angle near zero vector magnitude.

**Limiting-case test.** Axial symmetry gives a zero centroid vector. Mirroring across the chosen axis negates the transverse component only. At zero load report the centroid missing.

## Run the comparisons

Keep relative momentum fixed and vary tilt by 0, 5 and 15 degrees. Mirror the tilt, then double rim resolution.

| Case | `tilt_deg` | `stations` |
| --- | --- | --- |
| CYM-01 | -15 | 16 |
| CYM-02 | -15 | 32 |
| CYM-03 | -5 | 16 |
| CYM-04 | -5 | 32 |
| CYM-05 | 0 | 16 |
| CYM-06 | 0 | 32 |
| CYM-07 | 5 | 16 |
| CYM-08 | 5 | 32 |
| CYM-09 | 15 | 16 |
| CYM-10 | 15 | 32 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`centre_x_rel`, `centre_y_rel`, `treble_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure angular motion of the contact centroid and first 100 ms treble share. Reject finite centroid drift in a symmetric axial collision or identical drift direction after mirroring.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument CYM
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cym
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cym -- CYM-01 48000 128 1
```

Keep CYM on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
