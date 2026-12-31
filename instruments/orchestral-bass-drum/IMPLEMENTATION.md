# Concert bass drum · Location of a hand mute on a concert bass drum

**OBD · I-075 · Proposed implementation 79/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "OBD"`, call `start(48000, 29, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.281379, centroid 82.416003 Hz and PCM SHA-256 `58f3e5ac32d402dc39848f282380f7475657ea0f574352fabe2d5c0117d204bd`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_obd.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Couple front and rear heads by a common pressure state. Apply distributed damping over a fixed circular hand patch using actual local velocity.

**State and update order.** Keep front and rear modal states and common pressure. At 300 ms project a circular 0.08R patch onto the front velocity field. Sum weighted local damping forces after normalizing area. Fit only an output envelope for fade.

**Limiting-case test.** No contact loss before 300 ms. A fade cannot change the untreated rear state. Equal and opposite local velocities still dissipate heat within the patch.

## Run the comparisons

At 300 ms touch the centre, 0.5 or 0.85 radius using equal contact area and force. Compare a scalar output fade.

| Case | `touch_ratio` | `mute` |
| --- | --- | --- |
| OBD-01 | 0 | patch |
| OBD-02 | 0 | fade |
| OBD-03 | 0.5 | patch |
| OBD-04 | 0.5 | fade |
| OBD-05 | 0.85 | patch |
| OBD-06 | 0.85 | fade |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`hand_J`, `rear_J`, `tail_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure residual power below 100 Hz and energy removed at the patch. Reject a mute that increases stored energy with a stationary hand.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument OBD
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_obd
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_obd -- OBD-01 48000 128 1
```

Keep OBD on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
