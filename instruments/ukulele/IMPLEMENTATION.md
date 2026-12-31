# Ukulele · Re-entrant tuning and energy into open strings

**UKE · I-075 · Proposed implementation 23/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "UKE"`, call `start(48000, 69, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.236969, centroid 535.685469 Hz and PCM SHA-256 `0dc6e61edc9c1d3d104b983f240733b618cfef88fdb95a2c90632d7513d005a0`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_uke.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Keep scale and tension fixed. Quadruple fourth-string line density for the low G variant. Recompute characteristic impedance as well as pitch.

**State and update order.** Store four string impedances and travelling waves. Recompute c=sqrt(T/μ) and Z=T/c. Scale pluck displacement by the square root of target over trial energy, then solve a bridge velocity with the three passive ports present or detached.

**Limiting-case test.** Quadrupled density halves f and doubles Z. Isolated passive courses remain at exact rest. Confirm C4, E4 and A4 individually before summing.

## Run the comparisons

Pluck G4 and G3 with equal initial energy. Compare bridge return enabled and disabled while C4, E4 and A4 are free.

| Case | `density_ratio` | `return` |
| --- | --- | --- |
| UKE-01 | 1 | off |
| UKE-02 | 1 | on |
| UKE-03 | 4 | off |
| UKE-04 | 4 | on |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`g_Hz`, `Z_kgps`, `passive_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure one-second energy in each untouched string. Reject passive energy without bridge input or unchanged impedance after the density change.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument UKE
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_uke
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_uke -- UKE-01 48000 128 1
```

Keep UKE on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
