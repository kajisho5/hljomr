# Baritone horn · Bore impedance at equal player work

**BRH · I-075 · Proposed implementation 57/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "BRH"`, call `start(48000, 50, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.071048, centroid 188.406758 Hz and PCM SHA-256 `6cbbd1d268f4faba05cebbd573d6bb08485985b43e8ad0c252d7e0f0947f7af5`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_brh.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Vary cylindrical radius while keeping bell opening fixed. Compute input work as the integral of mouth pressure times flow. Save the pressure returned to the lips.

**State and update order.** Cache Z=ρc/A using the squared diameter factor. Keep the bell fixed. Integrate positive mouth work over the same note duration, then bisect drive on a fresh state for the work-matched run. Retain the MIDI 72 bass trombone trace separately.

**Limiting-case test.** At fixed medium Z scales as inverse diameter squared. Reject a work match outside 1% or an unbracketed solution. Do not fit output gain.

## Run the comparisons

Use diameter factors 0.95, 1 and 1.05. Compare equal pressure and equal work trials with bass trombone at MIDI 72 as a digital control.

| Case | `diameter_ratio` | `match` |
| --- | --- | --- |
| BRH-01 | 0.95 | pressure |
| BRH-02 | 0.95 | work |
| BRH-03 | 1 | pressure |
| BRH-04 | 1 | work |
| BRH-05 | 1.05 | pressure |
| BRH-06 | 1.05 | work |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`inlet_Zrel`, `mouth_J`, `return_Pa`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure inlet impedance and high-to-low radiation ratio. Reject a bore distinction that disappears once equal input work and receiver gain are enforced.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument BRH
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_brh
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_brh -- BRH-01 48000 128 1
```

Keep BRH on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
