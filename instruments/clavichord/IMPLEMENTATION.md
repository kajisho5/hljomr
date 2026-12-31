# Clavichord · Bebung with a tangent still touching

**CVD · I-075 · Proposed implementation 62/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "CVD"`, call `start(48000, 60, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.350110, centroid 510.043543 Hz and PCM SHA-256 `d6b076c3bc9d546a249c60ecbdc101410ee0c95c8277c9545285308308d19fb9`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_cvd.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Model the tangent as a moving end that supports compression only. Derive tension from extension and track the damped length on its far side.

**State and update order.** Track both spans, unilateral tangent compression and damped-side loss. Compute total extension by summing the two inclined paths, update tension by EAΔL/L₀ and debit tangent work. In pitch mode hold the boundary fixed and modulate observation only.

**Limiting-case test.** Lifted tangent carries no tension reaction. Equal geometric extension gives equal static pitch. An output-only bend leaves mechanical energy unchanged.

## Run the comparisons

Add 0.1, 0.3 and 0.5 mm of travel 150 ms after contact. Release slowly and compare an imposed vibrato at fixed length.

| Case | `extra_mm` | `drive` |
| --- | --- | --- |
| CVD-01 | 0.1 | tangent |
| CVD-02 | 0.1 | pitch |
| CVD-03 | 0.3 | tangent |
| CVD-04 | 0.3 | pitch |
| CVD-05 | 0.5 | tangent |
| CVD-06 | 0.5 | pitch |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`tangent_N`, `bend_cent`, `damped_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure cents per millimetre and the instant of separation. Reject continued pressure control of pitch after the tangent has lost contact.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument CVD
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cvd
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cvd -- CVD-01 48000 128 1
```

Keep CVD on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
