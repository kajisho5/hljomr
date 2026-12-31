# Timpani · Kettle air versus membrane tension

**TMP · I-075 · Proposed implementation 71/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TMP"`, call `start(48000, 41, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.311720, centroid 154.179703 Hz and PCM SHA-256 `6ff77d1958f2b0a49c3d8eb734b3e5de771844d1dd153de2b00af887c0b22ab8`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tmp.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Use circular head modes with signed area integrals. Couple nonzero volume displacement to enclosed air and keep a separate pedal work term for changing tension.

**State and update order.** Store modal q,v and cavity pressure. Precompute signed area weights a. Take velocity into the cavity positive, use C ṗ=aᵀv and reaction −ap. Clamp p to zero only in the released case. Apply tension before the strike at 0.35R.

**Limiting-case test.** An exactly antisymmetric isolated mode has zero area weight. A vented kettle stores no compression energy. The isolated membrane follows sqrt(tension).

## Run the comparisons

At tension factors 0.8, 1 and 1.2 compare sealed and pressure-released kettles with the same off-centre strike.

| Case | `tension_ratio` | `kettle` |
| --- | --- | --- |
| TMP-01 | 0.8 | sealed |
| TMP-02 | 0.8 | vented |
| TMP-03 | 1 | sealed |
| TMP-04 | 1 | vented |
| TMP-05 | 1.2 | sealed |
| TMP-06 | 1.2 | vented |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`volume_m3s`, `air_J`, `mode_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure five peak ratios and decay rates. Reject direct uniform air loading of a mode with zero area integral in the ideal symmetric control.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TMP
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tmp
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tmp -- TMP-01 48000 128 1
```

Keep TMP on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
