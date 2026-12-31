# Hichiriki · Embai pitch bend with fixed fingering

**HCK · I-075 · Proposed implementation 99/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the double-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "HCK"`, call `start(48000, 67, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.184608, centroid 729.428479 Hz and PCM SHA-256 `ced93832ebdf0eba254d070355a3112f6dcdf4d5ec8ac514229cf06bbc32cd69`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_hck.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Shorten both active reed blades with insertion depth. Separate their bending stiffness from the static gap caused by lip load. Retain the cone impedance at the same fingering.

**State and update order.** Store two blade deflections and an independent rest gap. For trial length L₀=12 mm use L=L₀−insert and k=k₀(L₀/L)³. Reduce the gap by 5% of nominal per mm inserted for the trial. Separate the two factors in paired freezes.

**Limiting-case test.** At zero insertion both freezes agree with the full opening law. Stiffness rises with insertion. Reject nonpositive length and negative static gaps before computing flow.

## Run the comparisons

Move insertion by −1, 0 and +1 mm at 0.8 and 1.2 times reference pressure. Repeat with either stiffness or gap fixed.

| Case | `insert_mm` | `pressure_ratio` |
| --- | --- | --- |
| HCK-01 | -1 | 0.8 |
| HCK-02 | -1 | 1.2 |
| HCK-03 | 0 | 0.8 |
| HCK-04 | 0 | 1.2 |
| HCK-05 | 1 | 0.8 |
| HCK-06 | 1 | 1.2 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`slit_mm`, `blade_Hz`, `bend_cent`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure continuous cents change and pressure at oscillation loss. Reject a bend created by quantized note switches or by changing only output gain.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument HCK
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hck
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hck -- HCK-01 48000 128 1
```

Keep HCK on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
