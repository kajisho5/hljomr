# Soprano saxophone · Reconstructing the missing cone apex

**SSX · I-075 · Proposed implementation 44/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the single-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "SSX"`, call `start(48000, 70, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.142206, centroid 546.103586 Hz and PCM SHA-256 `f0881231449f6b75c0a872a81677b44d66fa71039fdb058e5be0f4c038fb78f5`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_ssx.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Replace the cut-off apex by an equivalent compliance at the mouthpiece. Determine its effect on the first two resonances before introducing reed nonlinearity.

**State and update order.** Derive the missing cone volume as πr²h/3. Add pressure storage at the cut plane. Sweep a low-level impulse response first and extract the first two impedance peaks. Fit length against the lower peak only, then enable the reed.

**Limiting-case test.** At the same volume impulse pressure change scales inversely with volume. The upper peak must remain outside the tuning objective.

## Run the comparisons

Set volume to 90, 100 and 110% of the missing cone volume. Open the octave vent and retune length only to match the lower note.

| Case | `volume_pct` | `vent` |
| --- | --- | --- |
| SSX-01 | 90 | closed |
| SSX-02 | 90 | open |
| SSX-03 | 100 | closed |
| SSX-04 | 100 | open |
| SSX-05 | 110 | closed |
| SSX-06 | 110 | open |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`apex_ml`, `low_Hz`, `high_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure octave error in cents and input phase. Reject a volume effect deduced only from shifting the requested pitch.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument SSX
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ssx
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ssx -- SSX-01 48000 128 1
```

Keep SSX on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
