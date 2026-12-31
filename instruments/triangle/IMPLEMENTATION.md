# Triangle · Corner compliance and free ends

**TRI · I-075 · Proposed implementation 94/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the metal path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TRI"`, call `start(48000, 88, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.337193, centroid 2642.598606 Hz and PCM SHA-256 `567443d758c1a076dfd5cfa27fa87ad750177b71feb6f2e86a819ae61a753dd4`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tri.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Use three beam segments joined at two curved corners. Keep the end gap mechanically open. Apply a local loss at the suspension point and log corner rotation.

**State and update order.** Use three beams with translation continuity at two joins. Add angular energy kθ(θ₁−θ₂)²/2 or identify rotation coordinates for rigid joins. Keep both free tips independent. Place a point dashpot at the suspension.

**Limiting-case test.** No moment or shear crosses the free gap. Equal adjacent rotations give zero elastic moment. Increasing angular stiffness approaches the rigid spectrum below the local corner mode.

## Run the comparisons

Strike each side at its centre. Move the hanger by 10 mm and compare rigid and compliant corners with the same mass.

| Case | `side` | `corner` |
| --- | --- | --- |
| TRI-01 | 1 | rigid |
| TRI-02 | 1 | elastic |
| TRI-03 | 2 | rigid |
| TRI-04 | 2 | elastic |
| TRI-05 | 3 | rigid |
| TRI-06 | 3 | elastic |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`angle_rad`, `gap_Nm`, `split_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure close-mode splitting and decay by side. Reject any moment crossing the open gap in a no-contact run.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TRI
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tri
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tri -- TRI-01 48000 128 1
```

Keep TRI on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
