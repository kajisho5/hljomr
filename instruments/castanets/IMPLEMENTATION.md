# Castanets · Return collision of hinged shells

**CST · I-075 · Proposed implementation 95/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the wood path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "CST"`, call `start(48000, 78, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.431303, centroid 1261.007581 Hz and PCM SHA-256 `699349ff1a200ead8eea79b9b9bcdb37d2cfc0b41ab88bf11c09c1295c30ae71`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_cst.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Give each shell a rotational inertia and a local bending mode. Constrain the cord in tension only. Resolve rim closure and reopening from relative normal speed.

**State and update order.** Keep two shell angles and local flexure. Apply cord tension k max(length−rest,0) and detect the first inward rim crossing. Use normal restitution 0.4 in the first two cases, zero with the taut cord in dead. Integrate away from contact before rearming.

**Limiting-case test.** A slack cord cannot push. A dead collision has zero immediate separating speed before subsequent spring forces. Count no second strike until actual reopening.

## Run the comparisons

Start at 5, 15 and 25 degrees with equal angular speed. Compare a slack cord, a taut cord and a fully dissipative rim.

| Case | `angle_deg` | `cord` |
| --- | --- | --- |
| CST-01 | 5 | slack |
| CST-02 | 5 | taut |
| CST-03 | 5 | dead |
| CST-04 | 15 | slack |
| CST-05 | 15 | taut |
| CST-06 | 15 | dead |
| CST-07 | 25 | slack |
| CST-08 | 25 | taut |
| CST-09 | 25 | dead |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`closure_ms`, `cord_J`, `rebound_count`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure time to the second collision and its impulse ratio. Reject a repeated strike with no separating motion or positive available work.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument CST
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cst
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cst -- CST-01 48000 128 1
```

Keep CST on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
