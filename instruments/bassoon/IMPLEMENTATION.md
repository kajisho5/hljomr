# Bassoon · Bocal and boot reflections in isolation

**BSN · I-075 · Proposed implementation 42/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the double-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "BSN"`, call `start(48000, 48, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.177483, centroid 192.146876 Hz and PCM SHA-256 `effb45b0ecd9c16a6b73707cb18985a53cf9385f95441519946104a89ffcbad4`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_bsn.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Retain three pressure probes at the reed, bocal exit and boot. Use area changes to determine scattering, with total delay held fixed when a junction is matched.

**State and update order.** Keep three pressure histories and two independent scattering matrices. For each enabled step use pressure reflection (Z₂−Z₁)/(Z₂+Z₁). Replace disabled steps with transparent power-normalized transmission at unchanged delay. Tag reflected pulses before the reed is coupled.

**Limiting-case test.** Equal impedance yields zero local reflection. A disabled step contributes no early echo. Check the four-case difference before attributing a feature to both junctions.

## Run the comparisons

Cross bocal and boot reflections independently on and off at the lowest test fingering. Repeat the four cases at slow and fast pressure ramps.

| Case | `reflect` | `rise_ms` |
| --- | --- | --- |
| BSN-01 | none | 10 |
| BSN-02 | none | 100 |
| BSN-03 | bocal | 10 |
| BSN-04 | bocal | 100 |
| BSN-05 | boot | 10 |
| BSN-06 | boot | 100 |
| BSN-07 | both | 10 |
| BSN-08 | both | 100 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`bocal_Pa`, `boot_Pa`, `first_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure onset threshold and the relative arrival times of two returns. Reject a bocal or boot label if the corresponding reflection persists at matched impedance.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument BSN
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bsn
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bsn -- BSN-01 48000 128 1
```

Keep BSN on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
