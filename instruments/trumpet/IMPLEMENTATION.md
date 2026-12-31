# Trumpet · Steepening in the bore versus bell brightness

**TPT · I-075 · Proposed implementation 48/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TPT"`, call `start(48000, 67, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.094253, centroid 623.642885 Hz and PCM SHA-256 `7a69e8f9acc42043ce64816f7d4a651876c484cbaae9b35fdcdd8efef8a7a2dc`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tpt.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Drive a cup and cylindrical section with a pressure-driven lip. Test bounded pressure-dependent propagation speed in the straight section before the flare. Log the wave on both sides.

**State and update order.** Keep inlet and pre-flare pressure buffers. Test c_eff=c(1+clamp(1.2p/(ρc²),−0.05,0.05)) as a bounded trial law. Move the wave using conservative fluxes and a substep respecting CFL. Compare against fourfold internal rate before the same bell filter.

**Limiting-case test.** Zero pressure recovers c. Linear transmission cannot generate new harmonics from a prescribed sine. Flag clipped speed excursions and any trend absent after refinement.

## Run the comparisons

Hold lip tension and use 1, 2 and 4 kPa. Compare linear propagation with the same bell filter and an oversampled nonlinear path.

| Case | `drive_kPa` | `speed` |
| --- | --- | --- |
| TPT-01 | 1 | linear |
| TPT-02 | 1 | nonlinear |
| TPT-03 | 2 | linear |
| TPT-04 | 2 | nonlinear |
| TPT-05 | 4 | linear |
| TPT-06 | 4 | nonlinear |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`slope_Paps`, `band_dB`, `clamp_count`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure energy above 2 kHz before and after the flare. Reject brightening caused by folded frequencies or a change present only at the output.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TPT
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tpt
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tpt -- TPT-01 48000 128 1
```

Keep TPT on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
