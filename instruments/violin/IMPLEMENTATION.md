# Violin · Bow transfer with a common bridge

**VLN · I-075 · Proposed implementation 11/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [Violin](src/lib.rs) at `Violin::new`, `sample` and `render`. Preserve [the stroke probe](examples/probe.rs) and [372 archived strokes](../../docs/disclosure/I-059/violin.csv). Exercise the D and A endpoints separately. Build the new paired junction locally since mixing two public renders would apply independent loads to independent bridges.

[Original plan](PLAN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `instruments/violin/examples/i075_vln.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Resolve one bow load into N cos²θ and N sin²θ on A and D. Solve each stick or slip state from its incident waves after subtracting one common bridge velocity. Retain both wave histories.

**State and update order.** Keep independent delay heads and hair slip per active course plus a single bridge bank. Evaluate N_A=N cos²θ and N_D=N−N_A, read both incident pairs, solve each friction junction against one return velocity and commit both outgoing pairs together. Apply loading only to otherwise passive courses.

**Limiting-case test.** At midpoint both loads are 0.325 N. Maximum absolute sum error stays within roundoff. With the return disconnected the isolated endpoint agrees with its single-course control.

## Run the comparisons

Transfer 0.65 N at 0.32 m/s in 20, 80 and 200 ms. Reverse direction at mid-transfer and compare independent bodies with the same force split.

Use the archived D4 and A4 string constants and 35 mm contact distance. Begin on A4 and start transfer to D4 at 250 ms, reaching π/2 at the end of the crossing. Use a separate sign-reversing velocity trial with a 5 ms linear transition centred at mid-transfer. Integrate N₁+N₂−N and also take its maximum absolute value so cancellation cannot hide overloading. Run both the existing 0.003 passive loading and a zero-loading case. Do not add a passive copy of a string which is already being bowed.

| Case | `cross_ms` | `loading` |
| --- | --- | --- |
| VLN-01 | 20 | 0 |
| VLN-02 | 20 | 0.003 |
| VLN-03 | 80 | 0 |
| VLN-04 | 80 | 0.003 |
| VLN-05 | 200 | 0 |
| VLN-06 | 200 | 0.003 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`force_error_N`, `bow_J`, `slip_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Track onset delay and old-string energy for 100 ms after lift. Reject any total load above N or a second application of the same bridge return.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument VLN
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path instruments/violin/Cargo.toml --example i075_vln
cargo run --release --locked --offline --manifest-path instruments/violin/Cargo.toml --example i075_vln -- VLN-01 48000 128 1
```

Keep VLN on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
