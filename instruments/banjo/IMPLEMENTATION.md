# Banjo · Rocking of a two-foot bridge

**BNJ · I-075 · Proposed implementation 25/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "BNJ"`, call `start(48000, 59, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.328575, centroid 706.968023 Hz and PCM SHA-256 `5c99ea6c5520274b9a4babedda6bf4dd67e31bc9fd8d6aed1f3cf3634ccd0213`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_bnj.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Project two foot forces onto a circular head. Split equal translation from opposite rocking motion and return the local velocities to each foot.

**State and update order.** Keep centre translation, roll angle and paired membrane modes. For half spacing a=15 mm use F=F₁+F₂, torque=a(F₂−F₁), return v∓aω to the two feet. Scale head frequencies by sqrt(tension ratio).

**Limiting-case test.** Equal loads produce no torque and opposite loads no resultant. The sum of foot powers equals translational plus rotational power.

## Run the comparisons

Use open G3 and head tension factors 0.8, 1 and 1.2. Compare symmetric and antisymmetric loads at the same total input work.

| Case | `tension_ratio` | `load` |
| --- | --- | --- |
| BNJ-01 | 0.8 | even |
| BNJ-02 | 0.8 | odd |
| BNJ-03 | 1 | even |
| BNJ-04 | 1 | odd |
| BNJ-05 | 1.2 | even |
| BNJ-06 | 1.2 | odd |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`net_N`, `torque_Nm`, `head_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure head resonance and decay of G3. Reject a net translation of a perfectly symmetric head driven only by an antisymmetric pair.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument BNJ
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bnj
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bnj -- BNJ-01 48000 128 1
```

Keep BNJ on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
