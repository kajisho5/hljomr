# Hi-hat · Pedal closure with surviving plate motion

**HHT · I-075 · Proposed implementation 8/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the plate path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "HHT"`, call `start(48000, 76, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.295446, centroid 5777.901243 Hz and PCM SHA-256 `48e00bfaa5c568a7c12950af119b488938ac27c2558e02faac62e66ec2e5e050`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_hht.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Model upper and lower cymbal edges at eight azimuths. Add tilt and pedal displacement to each gap. Store both plates’ flexural states through the first closure.

**State and update order.** Store two plate banks, pedal position, velocity and active rim set. Drive the translation through the tilt-corrected gaps until 170 ms, switch to a force boundary for the hold and then withdraw. Sum rim reactions into the actuator. Keep both plate phases on reopening.

**Limiting-case test.** No force before the first closed gap. Rotation of a level symmetric pair by a station pitch permutes loads. A stationary silent pedal control must produce no strike.

## Run the comparisons

Start at 0, 2 or 8 mm, close at 150 ms and reopen after 70 ms. Repeat at 16 azimuths and with a gain-only choke.

For a 0.17 m radius and 0.25° tilt, set the initial gap to the minimum edge separation plus R sin(tilt)(1−cos θ) at azimuth θ. Close over 20 ms. At closure use a finite 2 N pedal preload for 70 ms, then release. Sum all station reactions into the pedal force and divide the distributed contact stiffness between stations. In the silent control disable impact, preload and motion before testing a stationary gap.

| Case | `gap_mm` | `stations` |
| --- | --- | --- |
| HHT-01 | 0 | 8 |
| HHT-02 | 0 | 16 |
| HHT-03 | 2 | 8 |
| HHT-04 | 2 | 16 |
| HHT-05 | 8 | 8 |
| HHT-06 | 8 | 16 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`pedal_J`, `active_count`, `rebound_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Count distinct contact clusters and measure the reopened tail. Reject any reopen burst from motionless plates with no actuator work.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument HHT
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hht
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hht -- HHT-01 48000 128 1
```

Keep HHT on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
