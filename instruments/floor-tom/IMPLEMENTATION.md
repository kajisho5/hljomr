# Floor tom · Floor power through three unequal legs

**FTM · I-075 · Proposed implementation 82/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "FTM"`, call `start(48000, 43, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.358999, centroid 165.987958 Hz and PCM SHA-256 `4f5e9eb2a5be909d2ddbf285a895040717823f7371131a08b28009f96260c3a0`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_ftm.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Couple shell motion at three azimuths to individual spring and dashpot supports. Sum work lost to the floor without attenuating the microphone signal directly.

**State and update order.** Track translation and two shell tilt coordinates. Project onto supports at 0,120,240 degrees. Halve stiffness at the first support in soft_one. Return each −kx−cv through its own projection, preserving three loss integrals.

**Limiting-case test.** Zero damping removes all three heat terms. Rotating symmetric supports and the strike by 120 degrees permutes losses. Softening a leg changes stiffness independently of damping.

## Run the comparisons

Scale foot damping by 0, 1 and 2, then soften only one foot. Match head tension and the same strike azimuth.

| Case | `damping_ratio` | `feet` |
| --- | --- | --- |
| FTM-01 | 0 | equal |
| FTM-02 | 0 | soft_one |
| FTM-03 | 1 | equal |
| FTM-04 | 1 | soft_one |
| FTM-05 | 2 | equal |
| FTM-06 | 2 | soft_one |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`foot1_J`, `foot2_J`, `foot3_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure low-band time to lose 20 dB and work at each leg. Reject floor dissipation with all foot dampers removed.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument FTM
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ftm
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ftm -- FTM-01 48000 128 1
```

Keep FTM on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
