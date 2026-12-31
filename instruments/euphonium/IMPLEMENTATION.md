# Euphonium · Compensation length under valve combinations

**EUP · I-075 · Proposed implementation 56/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "EUP"`, call `start(48000, 48, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.088686, centroid 175.461556 Hz and PCM SHA-256 `dbbdd98f63223397d05b6b451a41e4bb665a2eb9fca9995ef4ffefc1e1f7492b`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_eup.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** For a target drop n compute required extra length L(2^(n/12)−1). Subtract the sum of single-valve extensions and route the remainder through the compensating branch.

**State and update order.** Parse the valve set, sum individual extensions and compute the residual against the total semitone target. Insert only the scaled residual in the compensation route. Log both length-derived and measured resonance errors.

**Limiting-case test.** Every single valve needs zero correction. Full compensation recovers the analytic target in an ideal uniform tube. Combined positive drops have a positive residual.

## Run the comparisons

Combine drops of 1, 2 and 5 semitones and test zero, half and full residual lengths. Leave single valves unchanged.

| Case | `drops` | `correction` |
| --- | --- | --- |
| EUP-01 | 1 | 0 |
| EUP-02 | 1 | 0.5 |
| EUP-03 | 1 | 1 |
| EUP-04 | 2 | 0 |
| EUP-05 | 2 | 0.5 |
| EUP-06 | 2 | 1 |
| EUP-07 | 5 | 0 |
| EUP-08 | 5 | 0.5 |
| EUP-09 | 5 | 1 |
| EUP-10 | 1+2 | 0 |
| EUP-11 | 1+2 | 0.5 |
| EUP-12 | 1+2 | 1 |
| EUP-13 | 1+5 | 0 |
| EUP-14 | 1+5 | 0.5 |
| EUP-15 | 1+5 | 1 |
| EUP-16 | 2+5 | 0 |
| EUP-17 | 2+5 | 0.5 |
| EUP-18 | 2+5 | 1 |
| EUP-19 | 1+2+5 | 0 |
| EUP-20 | 1+2+5 | 0.5 |
| EUP-21 | 1+2+5 | 1 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`extra_mm`, `residual_mm`, `error_cent`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Report cents for every combination before and after lip feedback. Reject correction of a single-valve case whose residual length is zero.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument EUP
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_eup
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_eup -- EUP-01 48000 128 1
```

Keep EUP on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
