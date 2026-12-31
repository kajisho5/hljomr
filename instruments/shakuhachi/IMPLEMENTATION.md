# Shakuhachi · Separating meri angle from head coverage

**SKH · I-075 · Proposed implementation 14/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the jet path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "SKH"`, call `start(48000, 62, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.240821, centroid 442.135612 Hz and PCM SHA-256 `b72ca6e9a6a275385a2a43795296b064a31e5cb477032552270320c9e599d699`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_skh.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Map head tilt to two independent controls, effective opening area and jet offset at the edge. Apply the area to mouth-end impedance and the offset to the jet splitting law.

**State and update order.** Keep delayed jet displacement and bore waves across each tilt reversal. For normalized tilt u from 0 to 1 use area fraction 0.70+0.30u and offset u−0.5 half-widths. Freeze inactive factors at u=0.5. Compute the four-path contrast on identical time windows.

**Limiting-case test.** All four geometries agree at neutral tilt. The fixed branch has no tilt input. On a synthetic additive observable the four-term interaction is exactly zero.

## Run the comparisons

Sweep −10 to +10 degrees. Test area alone from 70 to 100%, offset alone over ±0.5 jet widths, both, and neither. Keep the same supply pressure.

Use nominal edge distance 10 mm, area 80 mm² and jet half-width 0.5 mm. Map tilt linearly to the stated area and offset intervals. For each measured observable y form y_both − y_area − y_offset + y_fixed at equal tilt. Compute the contrast separately on the two branches. Estimate breath power from the residual after masking fitted partials. Check whether the sign survives halving the ramp speed before associating it with posture.

| Case | `path` | `sweep_s` |
| --- | --- | --- |
| SKH-01 | fixed | 2 |
| SKH-02 | fixed | 4 |
| SKH-03 | area | 2 |
| SKH-04 | area | 4 |
| SKH-05 | offset | 2 |
| SKH-06 | offset | 4 |
| SKH-07 | both | 2 |
| SKH-08 | both | 4 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`jet_mm`, `pitch_cent`, `residual_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure cents and residual nonharmonic power on the return sweep. Reject a pitch change produced solely by an imposed note-number bend.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument SKH
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_skh
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_skh -- SKH-01 48000 128 1
```

Keep SKH on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
