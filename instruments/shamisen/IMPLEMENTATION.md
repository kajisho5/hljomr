# Shamisen · Sawari from a remote string

**SHM · I-075 · Proposed implementation 12/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "SHM"`, call `start(48000, 50, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.252628, centroid 510.051632 Hz and PCM SHA-256 `71e843203fa43fe7cb68b60c614cf845a5d48b166d7c5acc06da0a37ecca247c`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_shm.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Apply unilateral contact near the nut of the lowest string. Drive that string either directly or by the bridge on a higher-string stroke. Send bridge power into a skin mode.

**State and update order.** Store six contact flags, lower and upper modal states and membrane velocity. Evaluate the nut strip on the low course only, distribute reaction by cell length and send both string loads to the membrane. On indirect excitation log arrival before enabling any optional buzz output.

**Limiting-case test.** A locked low course cannot generate a sawari collision. On indirect drive a disconnected bridge prevents any low-course motion. Check travel time against the actual delay lengths.

## Run the comparisons

Set clearance to 0, 0.1 and 0.3 mm at constant bachi excursion. Cross first-string damping with direct and indirect excitation.

Place a 3 mm contact strip 8 mm from the nut, divide it into six cells, then twelve. Use 1 mm bachi displacement at 7.5% of string length. Tune an upper test string one octave higher and keep it mechanically separate except at the bridge. Compare early high-band energy before the first possible reflected return with 50–250 ms energy. Preserve membrane excitation when locking the lowest string. Test with the baseline scalar buzz coefficient set to zero to avoid two copies of the transient.

| Case | `clearance_mm` | `drive` |
| --- | --- | --- |
| SHM-01 | 0 | low |
| SHM-02 | 0 | upper |
| SHM-03 | 0.1 | low |
| SHM-04 | 0.1 | upper |
| SHM-05 | 0.3 | low |
| SHM-06 | 0.3 | upper |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`first_ms`, `strip_N`, `late_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Count contacts and compare high-band skin velocity with the first string locked. Reject a sawari component independent of both clearance and first-string motion.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument SHM
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_shm
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_shm -- SHM-01 48000 128 1
```

Keep SHM on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
