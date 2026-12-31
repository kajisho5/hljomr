# Kick drum · Buried beater versus free rebound

**KCK · I-075 · Proposed implementation 80/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "KCK"`, call `start(48000, 33, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.411364, centroid 128.542779 Hz and PCM SHA-256 `48284859bbb8f90aef4823d5c8dfa487ade514fd4cbf55af535a60be9d941687`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_kck.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Retain beater mass, return spring and pedal force after first impact. Compute contact against the moving batter head and track transfer to the resonant head.

**State and update order.** Store mass, return spring displacement and contact bit. Set the incoming velocity once. For retained trials apply force for 150 ms from first compression then allow separation. Free ignores hold. Integrate signed pedal displacement work.

**Limiting-case test.** In free mode all hold labels agree. Zero hold agrees with free at matched state. After separation the contact force vanishes even if the return spring is loaded.

## Run the comparisons

Match impact speed and hold at 0, 5 and 10 N for 150 ms before release. Compare a single impulse and a freely rebounding beater.

| Case | `hold_N` | `beater` |
| --- | --- | --- |
| KCK-01 | 0 | retained |
| KCK-02 | 0 | free |
| KCK-03 | 5 | retained |
| KCK-04 | 5 | free |
| KCK-05 | 10 | retained |
| KCK-06 | 10 | free |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`contacts_count`, `pedal_J`, `rear_peak_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure second impact time, rear-head peak and pressure decay. Reject repeated impulses when the beater remains continuously in compression.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument KCK
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_kck
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_kck -- KCK-01 48000 128 1
```

Keep KCK on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
