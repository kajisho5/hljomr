# Steelpan · Transfer between neighbouring pan notes

**STP · I-075 · Proposed implementation 77/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the metal path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "STP"`, call `start(48000, 64, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.317675, centroid 557.245150 Hz and PCM SHA-256 `c54b900b3909945babb566dc4dfbb19e489ec73d7150f2415caa025005a776dd`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_stp.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Use two tuned patches with a shared boundary spring proportional to common edge length. Apply opposite forces at the local velocities and track each patch independently.

**State and update order.** Keep two patch modes with boundary displacements y₁,y₂. Set k to edge length times stiffness density and scale by coupling. Apply −k(y₁−y₂) and its opposite through the local shapes. Exchange collocated impulse and velocity probes.

**Limiting-case test.** Disconnected receiver remains silent. Equal edge displacements store no spring energy. Reciprocal linear impulse responses agree after exchanging the ports.

## Run the comparisons

Strike a centre and an edge. Use zero, nominal and double coupling, then exchange source and receiver for small impulses.

| Case | `position` | `coupling_ratio` |
| --- | --- | --- |
| STP-01 | centre | 0 |
| STP-02 | centre | 1 |
| STP-03 | centre | 2 |
| STP-04 | edge | 0 |
| STP-05 | edge | 1 |
| STP-06 | edge | 2 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`source_J`, `receiver_J`, `link_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure neighbour energy and low-level reciprocity. Reject energy in a disconnected patch after a purely local strike.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument STP
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_stp
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_stp -- STP-01 48000 128 1
```

Keep STP on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
