# Clavinet · Rubber contact and yarn muting

**CLV · I-075 · Proposed implementation 66/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "CLV"`, call `start(48000, 57, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.355727, centroid 557.064266 Hz and PCM SHA-256 `4328dfbdd4094b716bfd42f9666087f6d94c64f349177494cdc6aedb5b4568c6`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_clv.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Track compression between rubber tip, string and anvil. Constrain the speaking segment only while the contact is closed. Apply localized yarn damping to the returning segment.

**State and update order.** Keep rubber deflection, anvil gap and returning-span velocity. Solve nonnegative compression on the two sides of the string. Insert a speaking constraint only after closure. Apply yarn loss to the far span until and after release.

**Limiting-case test.** Yarn-off produces zero yarn heat. Separation removes anvil force. A motionless contacted patch dissipates no power.

## Run the comparisons

Cross tip stiffness factors 0.5, 1 and 2 with yarn present or removed. Use the same stroke and release after 300 ms.

| Case | `tip_ratio` | `yarn` |
| --- | --- | --- |
| CLV-01 | 0.5 | off |
| CLV-02 | 0.5 | on |
| CLV-03 | 1 | off |
| CLV-04 | 1 | on |
| CLV-05 | 2 | off |
| CLV-06 | 2 | on |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`closed_ms`, `yarn_J`, `tail_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure time to full contact and first 100 ms energy after release. Reject damping of the sounding segment before it reaches the yarn.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument CLV
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_clv
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_clv -- CLV-01 48000 128 1
```

Keep CLV on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
