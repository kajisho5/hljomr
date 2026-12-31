# Reed organ · A suction reservoir driven by feet

**ROR · I-075 · Proposed implementation 64/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the free-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "ROR"`, call `start(48000, 60, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.163897, centroid 295.752659 Hz and PCM SHA-256 `176a6037c623aef612e5e332c13f8a822be6d4cd05d083278ac904c868bc26ee`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_ror.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Treat the reservoir as a negative gauge pressure state. Pump out volume in pulses and admit air through individually opening reed valves. Clip reverse flow only at the check valve.

**State and update order.** Store reservoir gauge pressure, admitted flows and pump phase. Set C ṗ=ΣUin−max(0,Ustroke), using raised positive half-sines for strokes. Compare against a constant measured mean suction while preserving bidirectional reed flow.

**Limiting-case test.** A sealed chamber with a known extracted volume gives Δp=−ΔV/C. Doubling compliance halves that change. Check-valve backflow stays zero.

## Run the comparisons

Use one and two pump strokes/s with half, nominal and double reservoir compliance. Repeat with constant suction of equal mean magnitude.

| Case | `pump_Hz` | `compliance_ratio` |
| --- | --- | --- |
| ROR-01 | 1 | 0.5 |
| ROR-02 | 1 | 1 |
| ROR-03 | 1 | 2 |
| ROR-04 | 2 | 0.5 |
| ROR-05 | 2 | 1 |
| ROR-06 | 2 | 2 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`mean_Pa`, `ripple_Pa`, `pump_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure pressure ripple and envelope depth at the pumping frequency. Reject pump modulation when the check valve isolates a fixed pressure supply.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument ROR
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ror
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ror -- ROR-01 48000 128 1
```

Keep ROR on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
