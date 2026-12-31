# Marimba · Quarter-wave tube after a bar strike

**MRB · I-075 · Proposed implementation 74/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the wood path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "MRB"`, call `start(48000, 57, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.184285, centroid 221.331672 Hz and PCM SHA-256 `466ec405566cc0f39a3b3f11e56ae55ec2534b5878e80c18f492e56cdfbf415f`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_mrb.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Link a bar antinode to a closed-end tube through area velocity and opposing pressure. Include a radiation load at the mouth and log energy crossing the gap.

**State and update order.** Keep an antinode coordinate and a closed-end line. Map bar velocity to the mouth by an effective area transformer and apply the opposing pressure force once. Include radiation at the mouth, preserving the same strike on tube removal.

**Limiting-case test.** A lossless isolated tube gives f=c/(4L). Removing the transformer leaves zero tube work and identical bare bar output for all length labels.

## Run the comparisons

Use tube lengths 0.95, 1 and 1.05 times c/(4f1), then remove the tube. Keep strike point and impulse constant.

| Case | `length_ratio` | `tube` |
| --- | --- | --- |
| MRB-01 | 0.95 | attached |
| MRB-02 | 0.95 | removed |
| MRB-03 | 1 | attached |
| MRB-04 | 1 | removed |
| MRB-05 | 1.05 | attached |
| MRB-06 | 1.05 | removed |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`tube_Hz`, `gap_J`, `bar_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure early bass level and bar decay separately. Reject a tube that adds output indefinitely without taking energy from the bar.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument MRB
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_mrb
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_mrb -- MRB-01 48000 128 1
```

Keep MRB on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
