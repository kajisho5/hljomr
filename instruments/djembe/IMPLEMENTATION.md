# Djembe · Bass through the throat versus slap at the rim

**DJM · I-075 · Proposed implementation 86/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "DJM"`, call `start(48000, 52, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.413033, centroid 357.190465 Hz and PCM SHA-256 `0d3305f834bcb442b64d5115f2796b71081c81bcf4b603ecb7fceb358561934d`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_djm.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Connect the head to a bowl compliance and a neck inertance with radiation at the foot. Give the hand a finite contact patch and preserve signed volume velocity.

**State and update order.** Track bowl pressure and throat flow. Project a patch of radius 0.05R onto head modes. Integrate C ṗ=Σaᵢvᵢ−U, M U̇=p−RU. For a blocked foot start with U=0 and retain cavity compression.

**Limiting-case test.** A blocked foot has zero transmitted flow. A symmetric centre strike has zero projection on antisymmetric modes. Check equal integrated impulse at each radius.

## Run the comparisons

At equal impulse compare radial fractions 0, 0.5 and 0.9. Repeat with the foot open and blocked and with equal contact area.

| Case | `radius_ratio` | `foot` |
| --- | --- | --- |
| DJM-01 | 0 | open |
| DJM-02 | 0 | blocked |
| DJM-03 | 0.5 | open |
| DJM-04 | 0.5 | blocked |
| DJM-05 | 0.9 | open |
| DJM-06 | 0.9 | blocked |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`air_J`, `foot_m3s`, `slap_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure sub-200 Hz power and higher modes. Reject a throat explanation when only the hand contact spectrum changed.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument DJM
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_djm
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_djm -- DJM-01 48000 128 1
```

Keep DJM on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
