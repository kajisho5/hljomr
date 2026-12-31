# Kotsuzumi · Cord squeeze before and after impact

**TZM · I-075 · Proposed implementation 3/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TZM"`, call `start(48000, 63, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.443105, centroid 480.977918 Hz and PCM SHA-256 `717126180dd2024b7c35a996a02ad01d68b1b3fd17df2dcd06449fb418d529db`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tzm.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Use two skin modes, two air compliances and a neck inertance. Apply one change of cord length to both tensions and log the work done against the current skin deflection.

**State and update order.** Keep two skin displacements, velocities, pressures and neck flow U. Take both skin velocities positive outwards. Set C₁ṗ₁=−A₁v₁−U, C₂ṗ₂=−A₂v₂+U and M U̇=p₁−p₂−RU. Apply pA to each skin. Change both modal stiffnesses before the work sum. Start with 100 ms of pre-roll.

**Limiting-case test.** Blocking sets U to zero from rest. With mechanical return also disconnected the rear stays at rest. A static 12% stiffness increase scales an isolated frequency by sqrt(1.12).

## Run the comparisons

Ramp tension by 12% over 30 ms starting −50, 0 or +50 ms relative to impact. Repeat with the neck blocked and with a matched output pitch glide.

Start with front and back modes at 320 and 350 Hz, effective areas 25 cm² each, and two 150 mL half volumes. Represent the waist by an effective length of 40 mm and area of 2 cm². Use opposite outward normals consistently. Evaluate changing tension as a multiplier of stiffness, logging ½q²Δk for each mode. Hold the squeeze for 120 ms, then undo it in 30 ms. Repeat with static higher tension before impact. A pure shift of the recorded waveform cannot reproduce the differential pressure trace.

| Case | `squeeze_ms` | `neck` |
| --- | --- | --- |
| TZM-01 | -50 | open |
| TZM-02 | -50 | blocked |
| TZM-03 | 0 | open |
| TZM-04 | 0 | blocked |
| TZM-05 | 50 | open |
| TZM-06 | 50 | blocked |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`front_Hz`, `rear_rms_mps`, `cord_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Compare pitch during the first 100 ms and the rear-to-front velocity ratio. Reject a rear response when both mechanical and air links are removed.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TZM
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tzm
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tzm -- TZM-01 48000 128 1
```

Keep TZM on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
