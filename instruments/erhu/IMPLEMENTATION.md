# Erhu · Reversal of the bow between the strings

**ERH · I-075 · Proposed implementation 5/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the bow path](../../shared/voices/src/bow.rs) at `StringPair::tick`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "ERH"`, call `start(48000, 62, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.405995, centroid 1426.813625 Hz and PCM SHA-256 `5419dde08f8253302485084755d45096d025be868eeee22541e532bb7247781d`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_erh.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** A signed hair displacement x selects the D or A string through positive parts of x−g and −x−g. Couple both bridge forces to a skin mode and retain its velocity through zero.

**State and update order.** Store D and A incident waves and skin q,v. Compute N_D=500 max(x−g,0) and N_A=500 max(−x−g,0) in metres. Solve friction only at positive N, propagate both strings, sum bridge forces once and broadcast the same skin return.

**Limiting-case test.** For the linear control recover gaps of 3 and 12 ms within one sample. At either endpoint only one load reaches 0.425 N. Fail on any positive minimum of both loads.

## Run the comparisons

Reverse ±1 mm in 20 and 80 ms with g = 0.15 mm. Repeat with the skin return disconnected and a constant total-force crossfade.

For a first load calibration use 500 N/m effective transverse stiffness and gaps of 0.15 mm on both sides. Let the signed displacement move linearly from +1 to −1 mm during the crossing. The analytical no-contact interval is 15% of the crossing time before endpoint smoothing. Report commanded load and actual slipping intervals separately. Repeat with the 785 Hz body mode replaced by a rigid termination and with the same radiated filter retained.

| Case | `cross_ms` | `skin` |
| --- | --- | --- |
| ERH-01 | 20 | live |
| ERH-02 | 20 | fixed |
| ERH-03 | 80 | live |
| ERH-04 | 80 | fixed |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`gap_ms`, `overlap_N`, `old_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Record the interval of zero normal load and old-string energy 100 ms later. Reject simultaneous positive loads at positive clearance.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument ERH
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_erh
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_erh -- ERH-01 48000 128 1
```

Keep ERH on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
