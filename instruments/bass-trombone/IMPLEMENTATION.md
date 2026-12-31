# Bass trombone · Independently moving two valve paths

**BTB · I-075 · Proposed implementation 55/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "BTB"`, call `start(48000, 46, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.074927, centroid 174.294510 Hz and PCM SHA-256 `78b5685316b4accc94cf831b8a0e5319517ce93c6606343707eb082bdd8249a6`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_btb.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Store travelling pressure in both bypasses. During a valve transition use aperture-weighted branch flows and account for energy trapped when a port closes.

**State and update order.** Store two bypass delay pairs, valve areas and trapped compression separately. For both valves overlap the ramps by 15 ms. Solve the open junction at equal pressure and seal closed branches without flushing their internal waves.

**Limiting-case test.** Order has no effect with zero or one active valve. A closed port transfers zero power. Reopening cannot release more energy than stored plus new work.

## Run the comparisons

Compare neither, either alone and both valves, then reverse valve order with 15 ms overlap. Match the longest configuration to a straight extension.

| Case | `valves` | `first` |
| --- | --- | --- |
| BTB-01 | none | a |
| BTB-02 | none | b |
| BTB-03 | a | a |
| BTB-04 | a | b |
| BTB-05 | b | a |
| BTB-06 | b | b |
| BTB-07 | both | a |
| BTB-08 | both | b |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`a_J`, `b_J`, `out_m3s`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure the first three resonances and the switching transient. Reject residual pressure in a never-excited branch or energy created on reopening.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument BTB
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_btb
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_btb -- BTB-01 48000 128 1
```

Keep BTB on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
