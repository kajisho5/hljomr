# Tom-tom · Changing head tension versus beating

**TOM · I-075 · Proposed implementation 81/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TOM"`, call `start(48000, 50, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.460223, centroid 256.813965 Hz and PCM SHA-256 `34e724e249fcc8be92a792a508f090d238e5bc86d1537f750457d6087c47d5a5`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tom.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Integrate two membrane states coupled by air. Add a tension increment proportional to the area integral of squared slope and store the corresponding quartic energy.

**State and update order.** Keep two head coordinates and pressure. For slope Gram matrix G form s=qᵀGq. Store αs²/4 and apply −αsGq to each head independently. Initialize impact speed proportional to sqrt(energy). Pair each run with α=0.

**Limiting-case test.** Finite-difference the potential and compare with the restoring force. At α=0 and linear forcing, doubling amplitude leaves modal peak frequencies unchanged.

## Run the comparisons

Test rear-to-front tensions 0.8, 1 and 1.2 at two impact energies. Repeat with geometric stiffening off but both heads still active.

| Case | `rear_ratio` | `energy_ratio` |
| --- | --- | --- |
| TOM-01 | 0.8 | 1 |
| TOM-02 | 0.8 | 4 |
| TOM-03 | 1 | 1 |
| TOM-04 | 1 | 4 |
| TOM-05 | 1.2 | 1 |
| TOM-06 | 1.2 | 4 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`front_Hz`, `rear_Hz`, `stretch_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Compare the strongest peak in the first 30 ms and after 200 ms with modal phase slopes. Reject apparent pitch glide caused by a swap in peak dominance.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TOM
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tom
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tom -- TOM-01 48000 128 1
```

Keep TOM on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
