# Piccolo · Jet path versus short-pipe end correction

**PIC · I-075 · Proposed implementation 30/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the jet path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "PIC"`, call `start(48000, 84, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.163029, centroid 1142.585602 Hz and PCM SHA-256 `5c022a154d3c2ea08e643cb129779a78003b978c1e4fe0213865feb6e17602ad`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_pic.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Keep the lip-to-edge projection fixed. Compute travel time from the inclined path and separately adjust the radiating end correction for exposed area.

**State and update order.** Store the jet history and radiation end mass. Start at projected distance 6 mm, compute inclined distance d/cosθ. In path mode shorten the projection to keep travel fixed. In area mode keep exposed area fixed. Sweep speed 10 to 45 m/s and back.

**Limiting-case test.** Opposite angles have equal geometric delay at equal speed. All branches agree at zero angle. End mass stays fixed in the area control.

## Run the comparisons

Change incidence by −10, 0 and +10 degrees on a two-second speed ramp. Repeat at equal path length and then at equal opening area.

| Case | `tilt_deg` | `constraint` |
| --- | --- | --- |
| PIC-01 | -10 | free |
| PIC-02 | -10 | path |
| PIC-03 | -10 | area |
| PIC-04 | 0 | free |
| PIC-05 | 0 | path |
| PIC-06 | 0 | area |
| PIC-07 | 10 | free |
| PIC-08 | 10 | path |
| PIC-09 | 10 | area |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`delay_us`, `end_mm`, `f1_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Track speed at the first sustained upper resonance and the mouth pressure phase. Reject signed angular asymmetry in a symmetric path-only control.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument PIC
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_pic
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_pic -- PIC-01 48000 128 1
```

Keep PIC on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
