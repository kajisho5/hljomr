# Ride cymbal · Cup and bow as a joined plate

**RDC · I-075 · Proposed implementation 92/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the plate path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "RDC"`, call `start(48000, 63, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.344528, centroid 2573.434531 Hz and PCM SHA-256 `ba50224f0307d85ce3ca7afa649c03670ff3f6d70c81d3add30c49404c2c9261`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_rdc.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Assign different curvature and thickness to the cup and outer bow. Enforce common displacement and slope at their boundary with matched bending moment and shear.

**State and update order.** Use a trial interface at 0.3R with shared deflection and rotation degrees of freedom. Assemble both plate blocks onto these indices, accumulate boundary shear and moment with opposite normals. Fix total mass before projecting the strike.

**Limiting-case test.** Interface reactions sum to zero without a boundary load. Identical material, curvature and thickness on the two sides recover the unsplit plate under mesh refinement.

## Run the comparisons

Strike at 15, 55 and 85% radius with fixed force history. Compare a uniform plate with the same total mass.

| Case | `radius_pct` | `plate` |
| --- | --- | --- |
| RDC-01 | 15 | joined |
| RDC-02 | 15 | uniform |
| RDC-03 | 55 | joined |
| RDC-04 | 55 | uniform |
| RDC-05 | 85 | joined |
| RDC-06 | 85 | uniform |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`shear_N`, `moment_Nm`, `cup_ratio`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure cup-to-bow velocity ratio over 0–20 and 200–500 ms. Reject a distinct cup resonance if its energy is introduced solely by the observation weights.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument RDC
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_rdc
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_rdc -- RDC-01 48000 128 1
```

Keep RDC on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
