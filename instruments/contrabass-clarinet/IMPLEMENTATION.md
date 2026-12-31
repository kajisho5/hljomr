# Contrabass clarinet · Where a long folded bore loses energy

**CCL · I-075 · Proposed implementation 41/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the cylindrical-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "CCL"`, call `start(48000, 36, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.180800, centroid 77.938275 Hz and PCM SHA-256 `6e90e625df92d0ce9ec78711e63b93224428e9d90183aa88107e9841c65df7c0`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_ccl.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Divide the tube at each bend. Assign length-dependent viscothermal attenuation to straight sections and a separate local junction loss at bends.

**State and update order.** Store one passive history per straight section and one junction loss per turn. Use amplitude exp(−aℓ sqrt(f)) at each modal frequency. In bend mode fit a single local attenuation to the first returned fundamental.

**Limiting-case test.** Splitting a uniform segment into two preserves its transfer product. An unpowered loss element never returns more energy than it receives.

## Run the comparisons

Scale distributed loss by 0.5, 1 and 2 at fixed total length. Compare with all loss moved to one bend at matched fundamental level.

| Case | `loss_scale` | `placement` |
| --- | --- | --- |
| CCL-01 | 0.5 | distributed |
| CCL-02 | 0.5 | bend |
| CCL-03 | 1 | distributed |
| CCL-04 | 1 | bend |
| CCL-05 | 2 | distributed |
| CCL-06 | 2 | bend |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`straight_J`, `bend_J`, `return_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure third, fifth and seventh powers relative to the first and early reflected pulses. Reject claims about loss location if the matched traces coincide.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument CCL
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ccl
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ccl -- CCL-01 48000 128 1
```

Keep CCL on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
