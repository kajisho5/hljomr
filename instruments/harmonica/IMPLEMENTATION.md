# Harmonica · Bend from two opposing reeds

**HCA · I-075 · Proposed implementation 6/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the free-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "HCA"`, call `start(48000, 67, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.175461, centroid 672.991859 Hz and PCM SHA-256 `925b7cf37a7c0ca0e24fc50e59c544cd4c64282545b354286867b640d0f9709f`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_hca.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Couple blow and draw tongues of opposite opening polarity to one oral compliance C=V/(ρc²). Integrate each tongue velocity even when its port closes.

**State and update order.** Store pressure, duct flow and two signed tongue states. Apply the same pressure drop with opposite tongue normals. Recompute nonnegative apertures and signed flows, then sum into oral continuity. Hold a locked tongue at rest opening. For a moving volume keep compression Vp/(ρc²) as state and account for wall displacement.

**Limiting-case test.** No tongue velocity at the locked port. Swapping the complete labels preserves total flow. Report a negative fitted leak as an unmatched control. Volume units are mL.

## Run the comparisons

Sweep oral volume 30–90–30 mL over 2 s under a fixed draw. Lock each tongue in turn and repeat at the same mean flow.

Choose test resonances 392 and 440 Hz with Q values 20 and 25, aperture areas 0.8 mm² at rest and opposite opening directions. Use −600 Pa for the draw trial. Connect the oral compliance through a 25 mm duct of 20 mm² area. To match mean flow in the locked-tongue control adjust a parallel static leak and report its conductance. Plot pressure against tongue velocity for each cycle. If the leak cannot match the flow, report the comparison as unmatched.

| Case | `lock` | `volume` |
| --- | --- | --- |
| HCA-01 | none | cycle |
| HCA-02 | none | fixed60 |
| HCA-03 | low | cycle |
| HCA-04 | low | fixed60 |
| HCA-05 | high | cycle |
| HCA-06 | high | fixed60 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`low_mps`, `high_mps`, `mean_m3s`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Plot both tongue spectra and pitch against cavity pressure. Reject a bend reproduced by changing only the target oscillator frequency.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument HCA
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hca
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hca -- HCA-01 48000 128 1
```

Keep HCA on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
