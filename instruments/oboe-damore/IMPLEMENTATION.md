# Oboe d’amore · Bulb volume and exit neck

**ODA · I-075 · Proposed implementation 36/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the double-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "ODA"`, call `start(48000, 64, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.159967, centroid 481.651185 Hz and PCM SHA-256 `7f74e1caa554e508e1bac599e80b7540555154ccb4852281136c9cce0339c956`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_oda.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Connect a compliant bulb at the end of the cone to an inertive neck. Feed pressure back at the cone junction and measure outlet flow independently.

**State and update order.** Keep bulb pressure and exit flow. Integrate C ṗ=Ucone−Uexit and M U̇exit=p−RUexit. Recalculate M=ρℓ/A at each area and hold C fixed. For the plain end attach its radiation impedance at the cone directly.

**Limiting-case test.** An isolated lossless bulb frequency scales as sqrt(area ratio) at constant effective length. In plain mode no energy may accumulate in the absent bulb.

## Run the comparisons

At constant bulb volume test outlet areas 0.5, 1 and 1.5 times nominal. Compare a plain conical end matched to the first peak.

| Case | `area_ratio` | `terminal` |
| --- | --- | --- |
| ODA-01 | 0.5 | bulb |
| ODA-02 | 0.5 | plain |
| ODA-03 | 1 | bulb |
| ODA-04 | 1 | plain |
| ODA-05 | 1.5 | bulb |
| ODA-06 | 1.5 | plain |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`bulb_Pa`, `exit_m3s`, `peak_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Record the first three inlet peaks and widths. Reject a bulb attribution if changing only the radiated gain moves the measured inlet peaks.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument ODA
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_oda
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_oda -- ODA-01 48000 128 1
```

Keep ODA on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
