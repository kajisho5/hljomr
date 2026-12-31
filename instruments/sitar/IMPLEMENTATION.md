# Sitar · A moving jawari contact and a passive string

**SIT · I-075 · Proposed implementation 4/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "SIT"`, call `start(48000, 55, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.265654, centroid 515.947438 Hz and PCM SHA-256 `39fbdb3afe1c76251e0225e27f4fd996adb3142f8f807ff9cbbb2732717dba6a`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_sit.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Sample the curved bridge at 16 stations with clearance g(x)=g0+x²/(2R). Sum unilateral forces into the speaking modes and drive a separately damped sympathetic course only through bridge velocity.

**State and update order.** Cache station gaps and two shape matrices. Form local relative displacement before multiplying by quadrature width. Project the same impulse with opposite signs onto string and bridge. Keep passive q,v even when damping increases. Reduce ΣxF/ΣF only over positive total force.

**Limiting-case test.** Halving cell width must preserve the force for uniform test penetration. Detach both passive connections and verify exact rest. Mark empty contact centres missing.

## Run the comparisons

Cross radii 40 and 80 mm with the passive course open or damped. Repeat with 32 stations and a flat noncontact control.

Use an 18 mm bridge segment and a 0.05 mm minimum gap. Place stations at cell centres and weight each force by its cell length so doubling the count does not double stiffness. Use a 1 mm pluck at 0.127 of the speaking length. Tune one passive course to the second partial, then shift it by 20 cents for a held-out test. Report the force-weighted mean station in millimetres only when contact force is positive. Compare the full model against distributed barrier contact in [Bilbao et al., section 6](https://arxiv.org/abs/1405.2589).

| Case | `radius_mm` | `course` |
| --- | --- | --- |
| SIT-01 | 40 | open |
| SIT-02 | 40 | damped |
| SIT-03 | 80 | open |
| SIT-04 | 80 | damped |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`contact_mm`, `passive_J`, `band_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure the centroid of active contact locations and 2–8 kHz decay in 50 ms bins. Reject energy in the isolated passive course or a trend reversed by mesh refinement.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument SIT
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_sit
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_sit -- SIT-01 48000 128 1
```

Keep SIT on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
