# Wagner tuba · Horn mouthpiece on a widening body

**WGT · I-075 · Proposed implementation 60/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "WGT"`, call `start(48000, 51, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.085993, centroid 198.851719 Hz and PCM SHA-256 `329a09b7f1886518c5ec15a0a87472b46b4b2857ed472a92687c9e8cf632dbb5`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_wgt.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Connect the narrow shank to a wider taper through a throat inertance. Store pressure on both sides and keep the flare law fixed when changing the throat.

**State and update order.** Track two throat pressures and through-flow U. With fixed effective length set M=ρℓ/A and integrate M U̇=pin−pout−RU. Couple equal and opposite flow to shank and taper, then sweep lip stiffness between measured peaks.

**Limiting-case test.** Inertance times area is constant. With equal pressures and zero initial flow the throat remains at rest. Count dissipation once as RU²dt.

## Run the comparisons

Change throat area by factors 0.8, 1 and 1.2. Compare against a horn with matched inlet resonance and sweep lip tension to the next peak.

| Case | `area_ratio` | `body` |
| --- | --- | --- |
| WGT-01 | 0.8 | wagner |
| WGT-02 | 0.8 | horn |
| WGT-03 | 1 | wagner |
| WGT-04 | 1 | horn |
| WGT-05 | 1.2 | wagner |
| WGT-06 | 1.2 | horn |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`throat_Mrel`, `drop_Pa`, `transition_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure inlet peak ratio and transition pressure. Reject a distinct register effect if the same transition follows from an output filter alone.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument WGT
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_wgt
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_wgt -- WGT-01 48000 128 1
```

Keep WGT on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
