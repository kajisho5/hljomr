# Shinobue · Partial coverage during a register change

**SHB · I-075 · Proposed implementation 98/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the jet path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "SHB"`, call `start(48000, 76, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.183533, centroid 802.072921 Hz and PCM SHA-256 `1c9df28e5808ce8def92c118911c96d12c8992c26479f4cfbf73e944edf6a1ed`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_shb.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Represent a finger hole as a short side tube with an area-dependent outlet. Preserve the bore state across coverage changes and track the jet separately.

**State and update order.** Maintain hole chimney flow and bore history separately from the jet delay. Sweep jet speed between 10 and 40 m/s over 2 s in the selected direction. For the paired fixed-speed trial ramp uncovered area at 25 m/s with stored pressure preserved.

**Limiting-case test.** Sealed hole passes no flow. A constant-speed finger gesture leaves jet convection delay unchanged. Track aperture work when changing inertance with nonzero flow.

## Run the comparisons

Test zero, half and full uncovered area during identical rising and falling breath-speed sweeps. Compare constant speed with a moving finger.

| Case | `open_pct` | `ramp` |
| --- | --- | --- |
| SHB-01 | 0 | up |
| SHB-02 | 0 | down |
| SHB-03 | 50 | up |
| SHB-04 | 50 | down |
| SHB-05 | 100 | up |
| SHB-06 | 100 | down |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`hole_m3s`, `register_Hz`, `switch_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure speed at the lower-to-upper transition and return. Reject a transition caused by a fingering table change without a corresponding change of impedance.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument SHB
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_shb
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_shb -- SHB-01 48000 128 1
```

Keep SHB on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
