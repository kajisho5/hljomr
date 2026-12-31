# Vibraphone · Rotor loading versus amplitude modulation

**VIB · I-075 · Proposed implementation 75/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the rotor path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "VIB"`, call `start(48000, 65, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.221929, centroid 475.179425 Hz and PCM SHA-256 `48aa24d3eaeacfb09b15d0b945349864b561251645f1054fe0f04197a1bd3f62`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_vib.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Use projected vane area proportional to the absolute cosine of shaft angle. Vary bar-to-tube coupling reciprocally while retaining both oscillator states.

**State and update order.** Carry rotor angle, bar q,v and resonator pressure. Use openness 1−abs(cosθ) in both transformer directions. Stop at the next requested extremum after one second. At zero speed initialize at the requested angle.

**Limiting-case test.** An ideal two-sided vane repeats twice per rotation. Fixed angle gives no rotor modulation. A fully closed transformer transfers zero power.

## Run the comparisons

Run at 0, 2 and 4 revolutions/s and stop at open and closed angles. Compare an amplitude multiplier fitted to the observed envelope.

| Case | `speed_Hz` | `stop` |
| --- | --- | --- |
| VIB-01 | 0 | open |
| VIB-02 | 0 | closed |
| VIB-03 | 2 | open |
| VIB-04 | 2 | closed |
| VIB-05 | 4 | open |
| VIB-06 | 4 | closed |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`angle_rad`, `return_Pa`, `envelope_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure phase modulation and sidebands at twice shaft speed for the symmetric vane. Reject sidebands at rest or a claimed mechanical change with invariant bar motion.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument VIB
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_vib
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_vib -- VIB-01 48000 128 1
```

Keep VIB on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
