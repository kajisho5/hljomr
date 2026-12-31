# Sousaphone · Forward bell versus a bent path

**SUS · I-075 · Proposed implementation 59/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "SUS"`, call `start(48000, 38, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.071044, centroid 102.541332 Hz and PCM SHA-256 `f5606aa9eacd0b503b0e337d0140a2c218628653d77e2002e68c171f2adae655`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_sus.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Keep the acoustic path fixed. Evaluate the bell aperture as weighted patches with path delays to each listener. Rotate only the bell normal for the second pass.

**State and update order.** Use 16 equal-area aperture samples with signed volume flow. Evaluate propagation distances at 3 m, then sum delayed pressures and repeat at 32 patches. Rotate the aperture frame about its centre while holding the bore solution fixed.

**Limiting-case test.** Equal-distance point-source levels are angle independent. Rotation cannot affect the stored bore pressure. For co-located patches verify the total volume flow.

## Run the comparisons

At 3 m measure 0, 45 and 90 degrees in bands around 125, 500 and 2000 Hz. Repeat with a monopole of equal total radiated power.

| Case | `angle_deg` | `source` |
| --- | --- | --- |
| SUS-01 | 0 | patches |
| SUS-02 | 0 | point |
| SUS-03 | 45 | patches |
| SUS-04 | 45 | point |
| SUS-05 | 90 | patches |
| SUS-06 | 90 | point |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`band125_dB`, `band500_dB`, `band2000_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure angular contrast by band and invariance of lip motion. Reject angle-dependent source energy introduced by receiver weighting.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument SUS
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_sus
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_sus -- SUS-01 48000 128 1
```

Keep SUS on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
