# Double bass · Switching from arco to pizzicato under load

**DBS · I-075 · Proposed implementation 17/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the bow path](../../shared/voices/src/bow.rs) at `StringPair::tick`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "DBS"`, call `start(48000, 33, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.282978, centroid 165.239534 Hz and PCM SHA-256 `a805c492d0c8708e5bf349b352ba12ed6bb6fcfe7cdb56954e38b66e3c94f02d`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_dbs.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Carry one E1 displacement field across release. Switch the bow constraint to a finite finger contact at L/8. Record finger work separately from the stored energy.

**State and update order.** Persist both wave buffers and finger compression. End bow load at 400 ms, introduce finger at 460 ms on the moving field and withdraw over 5 ms. Separate stored energy at lift from new positive work at L/8.

**Limiting-case test.** A zero-strength pluck in transfer matches bow release through the entire decay. Reversing a fresh pluck in a linear string inverts displacement with equal energy.

## Run the comparisons

Compare bow-only, pluck-only and a pluck 60 ms after bow lift. Match positive bridge energy over the first 100 ms and reverse pluck direction.

| Case | `gesture` | `direction` |
| --- | --- | --- |
| DBS-01 | bow | -1 |
| DBS-02 | bow | 1 |
| DBS-03 | pluck | -1 |
| DBS-04 | pluck | 1 |
| DBS-05 | transfer | -1 |
| DBS-06 | transfer | 1 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`lift_mps`, `finger_J`, `p3_peak_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure peak times of partials 2–5 and the immediate bridge velocity. Reject a transition that zeroes a still moving string.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument DBS
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_dbs
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_dbs -- DBS-01 48000 128 1
```

Keep DBS on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
