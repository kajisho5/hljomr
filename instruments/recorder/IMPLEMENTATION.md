# Recorder · Window jet and leaking thumb hole

**REC · I-075 · Proposed implementation 34/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the jet path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "REC"`, call `start(48000, 74, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.161946, centroid 676.155997 Hz and PCM SHA-256 `e1bdc5d71ec640f94b678920f6e688f6dddda78753c97eb3e50c442afec2120a`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_rec.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Let channel height set jet area. Compute convection time independently from window length. Use a lossy side branch for the thumb vent.

**State and update order.** Keep windway flow and thumb chimney velocity. Compute flow from channel area and jet speed, transport it across an independent 5 mm window, then solve the vent impedance as a shunt. Bypass the closed branch before dividing by area.

**Limiting-case test.** A sealed thumb leaks zero flow. Equal jet speed keeps convection time fixed while doubling height doubles source flow.

## Run the comparisons

Cross windway heights 0.6, 0.9 and 1.2 mm with closed and half-area vents. Sweep pressure up and down, then match jet speed across heights.

| Case | `height_mm` | `vent_ratio` |
| --- | --- | --- |
| REC-01 | 0.6 | 0 |
| REC-02 | 0.6 | 0.5 |
| REC-03 | 0.9 | 0 |
| REC-04 | 0.9 | 0.5 |
| REC-05 | 1.2 | 0 |
| REC-06 | 1.2 | 0.5 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`jet_m3s`, `vent_m3s`, `onset_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure starting pressure and second-to-first power. Reject a vent effect when the side branch has zero admittance.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument REC
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_rec
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_rec -- REC-01 48000 128 1
```

Keep REC on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
