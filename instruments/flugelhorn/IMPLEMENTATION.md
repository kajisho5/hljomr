# Flugelhorn · Deep cup versus long flare

**FLH · I-075 · Proposed implementation 51/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "FLH"`, call `start(48000, 62, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.113812, centroid 450.585371 Hz and PCM SHA-256 `49bde8cecd679625434c87bd3cf229c44d57626b6389c7430c10640a24480699`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_flh.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Give the cup a compliance and throat inertance. Specify the taper in segments with fixed inlet and bell diameters. Couple cup return to the lip.

**State and update order.** Keep cup pressure and throat flow. Change C with cup volume, then solve throat momentum against the first conical section. Fit the cylinder length by bracketing the lowest resonance with fixed lip parameters. Save fitted lengths before playing.

**Limiting-case test.** Reject negative length or a failed tuning bracket. With identical injected volume and a blocked throat pressure change is inversely proportional to cup volume.

## Run the comparisons

Use 50, 70 and 90% conical length with cup volume factors 0.8 and 1.2. Readjust cylindrical length to keep fundamental pitch fixed.

| Case | `taper_pct` | `cup_ratio` |
| --- | --- | --- |
| FLH-01 | 50 | 0.8 |
| FLH-02 | 50 | 1.2 |
| FLH-03 | 70 | 0.8 |
| FLH-04 | 70 | 1.2 |
| FLH-05 | 90 | 0.8 |
| FLH-06 | 90 | 1.2 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`cup_Pa`, `throat_m3s`, `length_mm`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure the ratio of power above and below 1 kHz and mouthpiece pressure. Reject a cup effect found only as a fixed treble cut.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument FLH
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_flh
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_flh -- FLH-01 48000 128 1
```

Keep FLH on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
