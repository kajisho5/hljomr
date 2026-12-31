# Celesta · Steel plate and box after damper contact

**CEL · I-075 · Proposed implementation 67/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the metal path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "CEL"`, call `start(48000, 72, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.245111, centroid 718.395632 Hz and PCM SHA-256 `4caf6c67e3ebd7f6aeecb1ff8e30257c6e6082abe959efec9665dd52ce3b9c9f`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_cel.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Project hammer load into a plate mode and couple its area velocity to a cavity. Apply the damper to the plate only, keeping the cavity state intact.

**State and update order.** Store plate displacement, cavity pressure and mouth flow. Project one hammer impulse into the plate and couple it through signed area. At 300 ms add a plate dashpot for at300. Do not clear box compression or flow.

**Limiting-case test.** A detached box from rest has zero pressure. Pressure and flow are continuous at damper onset. A stationary plate damper cannot drain the isolated box.

## Run the comparisons

Tune the cavity to 0.95, 1 and 1.05 times the first mode. Compare sustained notes with plate damping at 300 ms and an isolated box.

| Case | `box_ratio` | `damper` |
| --- | --- | --- |
| CEL-01 | 0.95 | held |
| CEL-02 | 0.95 | at300 |
| CEL-03 | 1 | held |
| CEL-04 | 1 | at300 |
| CEL-05 | 1.05 | held |
| CEL-06 | 1.05 | at300 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`plate_J`, `box_J`, `tail_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure separate plate and box decay slopes. Reject a cavity that vanishes instantly when only the plate is stopped.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument CEL
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cel
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cel -- CEL-01 48000 128 1
```

Keep CEL on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
