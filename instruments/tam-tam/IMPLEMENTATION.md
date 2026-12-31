# Tam-tam · Delayed spectral bloom of a suspended plate

**TTM · I-075 · Proposed implementation 93/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the plate path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TTM"`, call `start(48000, 40, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.286013, centroid 2730.060825 Hz and PCM SHA-256 `dff036032a2c29cb00edb8618c2379fbabf21024e9c73b6ed9ddcc66fc121786`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_ttm.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Split central and rim modes. Couple them through a nonlinear stretching term and apply support loss only at the suspension points. Record energy by modal band.

**State and update order.** Store central c and rim r mode groups. Start with V=k(c−r)²/2 and add β(c−r)⁴/4 in nonlinear mode. Apply equal and opposite gradients and local support loss. Scale initial mallet speed by sqrt(energy ratio).

**Limiting-case test.** A pure mode with a node at the suspension loses no energy there. With prescribed linear impulses the normalized waveform is invariant to input amplitude. Count post-lift energy only after separation.

## Run the comparisons

Use 1, 2 and 4 times initial mallet energy. Compare with linear coupling, then move the suspension to a velocity node.

| Case | `energy_ratio` | `link` |
| --- | --- | --- |
| TTM-01 | 1 | linear |
| TTM-02 | 1 | nonlinear |
| TTM-03 | 2 | linear |
| TTM-04 | 2 | nonlinear |
| TTM-05 | 4 | linear |
| TTM-06 | 4 | nonlinear |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`rim_J`, `support_J`, `bloom_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure time to peak centroid and energy entering the upper band after contact. Reject a bloom that requires a continuing noise input after lift.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TTM
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ttm
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ttm -- TTM-01 48000 128 1
```

Keep TTM on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
