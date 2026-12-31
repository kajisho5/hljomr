# Accordion · Reversing bellows without a retrigger

**ACC · I-075 · Proposed implementation 68/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the free-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "ACC"`, call `start(48000, 65, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.200915, centroid 493.948264 Hz and PCM SHA-256 `930ae2aa9a581bf397ee9ab642aa062c781d319af48d4bcd3467bf3d99a9b641`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_acc.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Drive opposite reed valves from signed bellows pressure. Retain tongue displacement and velocity after the valve shuts. Use separate valve and reed time constants.

**State and update order.** Store paired reed coordinates, flow and valve openings. Drive pressure from +600 to −600 Pa at 400 ms. Apply a 5 ms valve relaxation toward the upstream command while integrating both tongues. Reset is a diagnostic branch with discarded energy logged. Closed locks the draw valve.

**Limiting-case test.** Carry mode retains displacement and velocity through zero pressure. Draw flow vanishes under a locked draw valve. A reset cannot be credited as physical decay.

## Run the comparisons

Reverse pressure over 20, 100 and 300 ms on a held key. Compare a reset-on-zero model and a valve locked shut on one side.

| Case | `reverse_ms` | `state` |
| --- | --- | --- |
| ACC-01 | 20 | carry |
| ACC-02 | 20 | reset |
| ACC-03 | 20 | closed |
| ACC-04 | 100 | carry |
| ACC-05 | 100 | reset |
| ACC-06 | 100 | closed |
| ACC-07 | 300 | carry |
| ACC-08 | 300 | reset |
| ACC-09 | 300 | closed |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`push_J`, `draw_J`, `cross_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Record envelope crossing time and minimum power between directions. Reject a new attack injected at exactly zero pressure and zero stored energy.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument ACC
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_acc
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_acc -- ACC-01 48000 128 1
```

Keep ACC on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
