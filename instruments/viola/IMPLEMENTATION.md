# Viola · Air mode versus bow capture

**VLA · I-075 · Proposed implementation 16/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the bow path](../../shared/voices/src/bow.rs) at `StringPair::tick`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "VLA"`, call `start(48000, 55, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.392993, centroid 535.701090 Hz and PCM SHA-256 `6d1e15f2ee424f9a717aa5ecdbb1560ba2ee1e1c0d7cac6a88b5c64ad37abb6c`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_vla.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** On a 370 mm C string combine bridge mobility with a separate cavity mode. Split outgoing body radiation from the velocity fed to the bow solver.

**State and update order.** Keep cavity q,v and a ring of five period estimates. Feed cavity velocity back through a switch before evaluating stick demand. Sum radiated components after writing string waves. Timestamp each positive-going bridge crossing by linear interpolation.

**Limiting-case test.** Muting feedback makes bow events invariant to cavity tuning. Uncaptured notes must have no capture time. Five 10 ms periods followed by an outlier still count the first capture.

## Run the comparisons

Use 0.25 m/s at 0.3, 0.6 and 0.9 N. Shift only the cavity frequency ±8% and repeat with its feedback muted but its radiated output retained.

| Case | `load_N` | `air_ratio` |
| --- | --- | --- |
| VLA-01 | 0.3 | 0.92 |
| VLA-02 | 0.3 | 1 |
| VLA-03 | 0.3 | 1.08 |
| VLA-04 | 0.6 | 0.92 |
| VLA-05 | 0.6 | 1 |
| VLA-06 | 0.6 | 1.08 |
| VLA-07 | 0.9 | 0.92 |
| VLA-08 | 0.9 | 1 |
| VLA-09 | 0.9 | 1.08 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`capture_ms`, `return_mps`, `air_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure time to five consecutive periods within 2% of their median. Reject a cavity-dependent capture time when only the output mix changed.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument VLA
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_vla
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_vla -- VLA-01 48000 128 1
```

Keep VLA on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
