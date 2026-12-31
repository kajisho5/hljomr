# Clarinet · A register vent that competes with the fundamental

**CLR · I-075 · Proposed implementation 38/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the cylindrical-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "CLR"`, call `start(48000, 62, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.136346, centroid 349.666965 Hz and PCM SHA-256 `aee3b883d68ef66e0b8e258c5687c49e3e958a1e6467972e1ec6d7e8ccc39994`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_clr.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Place a shunt inertance and radiation resistance near the upstream end of a cylindrical bore. Solve vent flow and reed flow against the same returning pressure.

**State and update order.** Maintain vent flow, bore pressure and reed state. Ramp area, recompute positive inertance and resistance and solve conservation with the upstream reed. Tune the two closed-vent controls before the ramp and disable pitch compensation during it.

**Limiting-case test.** Closed-vent output is unchanged before 300 ms for all vent commands on the same bore. No branch flow at zero area. Verify a matched pre-opening pitch before comparing ratios.

## Run the comparisons

Open the vent at 300 ms to 0, 50 and 100% over 8 ms. Compare with an otherwise identical E-flat model at the same sounding pitch. Disable automatic pitch locking.

| Case | `vent_pct` | `bore` |
| --- | --- | --- |
| CLR-01 | 0 | clarinet |
| CLR-02 | 0 | eb |
| CLR-03 | 50 | clarinet |
| CLR-04 | 50 | eb |
| CLR-05 | 100 | clarinet |
| CLR-06 | 100 | eb |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`vent_m3s`, `third_dB`, `change_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Time the crossover between first and third partials and log vent power. Reject a register jump coincident only with a note-number change.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument CLR
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_clr
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_clr -- CLR-01 48000 128 1
```

Keep CLR on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
