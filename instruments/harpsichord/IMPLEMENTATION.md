# Harpsichord · A jack that must clear the string on return

**HPS · I-075 · Proposed implementation 61/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "HPS"`, call `start(48000, 60, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.320121, centroid 900.283470 Hz and PCM SHA-256 `7e60a12c90ee5021f6f1e0483d3c295447bf322d286db84c5f39122de4b7d34a`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_hps.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Track jack height, tongue angle and plectrum deflection. Release at the geometric crossing. Allow backward rotation only during descent and log the spring return.

**State and update order.** Store jack height, tongue rotation and plectrum bend. Raise until the tip clears the string, latch a release edge and lower at 400 ms. Permit reverse rotation only on descent, then rearm below the string.

**Limiting-case test.** A free, fully clearing return cannot pluck twice in one cycle. Locked mode keeps zero tongue rotation. Rearming without a new crossing produces no impulse.

## Run the comparisons

At constant jack speed use half, nominal and double plectrum stiffness. Lower the key at 400 ms with the tongue free and then locked.

| Case | `stiffness_ratio` | `tongue` |
| --- | --- | --- |
| HPS-01 | 0.5 | free |
| HPS-02 | 0.5 | locked |
| HPS-03 | 1 | free |
| HPS-04 | 1 | locked |
| HPS-05 | 2 | free |
| HPS-06 | 2 | locked |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`pluck_count`, `return_J`, `angle_deg`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure release displacement and return impulse relative to the first. Reject a second pluck from a freely clearing tongue or missing double strike with an obstructed return.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument HPS
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hps
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hps -- HPS-01 48000 128 1
```

Keep HPS on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
