# Tuba · Pedal-note capture versus an imposed subharmonic

**TUB · I-075 · Proposed implementation 58/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TUB"`, call `start(48000, 36, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.052148, centroid 84.547584 Hz and PCM SHA-256 `9122edd1e93de0589a1096cc182830908f8ec3a4544766020c9dc105756193d0`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tub.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Allow a compliant lip to couple to the whole bore. Reduce lip tension without injecting an oscillator at half the second resonance.

**State and update order.** Keep compliant lip displacement and cup pressure. Initialize the tip at the signed offset, reduce stiffness to 0.7 of initial over 2 s and run two pressure triangles. Track the lowest sustained period and input power without a subharmonic source.

**Limiting-case test.** Unpowered, exactly resting control remains silent. A low peak present only for one perturbation is insufficient to classify robust pedal capture.

## Run the comparisons

Use cup volumes 0.8, 1 and 1.2 times nominal. Sweep pressure twice in each direction and restart with a different initial lip perturbation.

| Case | `cup_ratio` | `seed_um` |
| --- | --- | --- |
| TUB-01 | 0.8 | -1 |
| TUB-02 | 0.8 | 1 |
| TUB-03 | 1 | -1 |
| TUB-04 | 1 | 1 |
| TUB-05 | 1.2 | -1 |
| TUB-06 | 1.2 | 1 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`lip_Hz`, `pedal_Hz`, `onset_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure the pressure interval with ten stable periods near half the second resonance. Reject a pitch that remains locked after the bore return is disconnected.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TUB
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tub
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tub -- TUB-01 48000 128 1
```

Keep TUB on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
