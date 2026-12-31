# Alto flute · Wide jet versus wide-bore loss

**AFL · I-075 · Proposed implementation 32/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the jet path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "AFL"`, call `start(48000, 62, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.175457, centroid 323.056423 Hz and PCM SHA-256 `9b3b791096710a40cb8b6e903363332d60d5c14666d75cebaf5fd3987ba17012`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_afl.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** At G3 use jet thickness to scale edge displacement. Apply a separate wall-loss term proportional to the square root of frequency and inversely to bore radius.

**State and update order.** Cache mode losses and jet delay. Set U=Q/(wh) using fixed width w and normalize edge offset by h/2. Add σwall=a sqrt(f)/radius to each decay rate, logging heat per mode. Switch only a to zero for the paired run.

**Limiting-case test.** Doubling height at fixed flow halves speed. At equal radius the added decay rate doubles from f to 4f. No wall heat when a is zero.

## Run the comparisons

Cross 0.75, 1 and 1.25 times nominal flow with two jet widths at equal flow. Remove the wall term without moving the edge.

| Case | `flow_ratio` | `height_mm` |
| --- | --- | --- |
| AFL-01 | 0.75 | 0.6 |
| AFL-02 | 0.75 | 1.2 |
| AFL-03 | 1 | 0.6 |
| AFL-04 | 1 | 1.2 |
| AFL-05 | 1.25 | 0.6 |
| AFL-06 | 1.25 | 1.2 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`speed_mps`, `wall_J`, `edge_ratio`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Record time to 90% steady amplitude and the third-to-first peak ratio. Reject a wall-loss effect found only in an output equalizer.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument AFL
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_afl
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_afl -- AFL-01 48000 128 1
```

Keep AFL on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
