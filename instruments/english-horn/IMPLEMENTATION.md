# English horn · Bocal length versus bulb loading

**EHN · I-075 · Proposed implementation 37/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the double-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "EHN"`, call `start(48000, 60, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.163805, centroid 357.045301 Hz and PCM SHA-256 `b333d40e2a0e40989f23e38e60dfc3d4d7ac2015d0860bf1442e07980dfeea8c`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_ehn.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Cascade a narrow bocal, a cone and a bulb with a finite exit. Keep the upstream reflection trace separate from the far-field pressure.

**State and update order.** Separate delay lines for bocal and cone from terminal compliance. Store pressure at the first junction and exit. First adjust only the bocal, then remove the same signed length from the cone and compare first returns.

**Limiting-case test.** A 10 mm extension delays a reflection from the bocal end by 0.020/c seconds. Compensated total geometric transit is unchanged.

## Run the comparisons

Use bocal offsets −10, 0 and +10 mm. Compare bulb and open terminals, then compensate the main cone for total length.

| Case | `bocal_delta_mm` | `outlet` |
| --- | --- | --- |
| EHN-01 | -10 | bulb |
| EHN-02 | -10 | open |
| EHN-03 | 0 | bulb |
| EHN-04 | 0 | open |
| EHN-05 | 10 | bulb |
| EHN-06 | 10 | open |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`junction_ms`, `exit_Pa`, `peak2_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure first-to-second inlet peak spacing and reflection arrival time. Reject a local bocal effect that is entirely explained by path length.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument EHN
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ehn
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ehn -- EHN-01 48000 128 1
```

Keep EHN on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
