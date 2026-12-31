# Frame drum · Grip orientation and split membrane modes

**FRD · I-075 · Proposed implementation 87/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "FRD"`, call `start(48000, 50, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.413958, centroid 242.049783 Hz and PCM SHA-256 `59ae62976bd7f9ed617b3d7fc84defba5d89d401f56dd8f890fbf37ddaf42e04`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_frd.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Represent a compliant frame with an angular sector carrying higher support stiffness and loss. Project both orientations of each degenerate mode onto it.

**State and update order.** Keep sine and cosine partners per azimuthal order. Integrate stiffness and damping outer products over the grip sector. Rotate the sector by 45 degrees and optionally rotate the strike and receiver with it. Preserve cross terms.

**Limiting-case test.** Zero arc gives a degenerate pair in the ideal symmetric frame. Rigid rotation of all local coordinates preserves eigenvalues and the relative response.

## Run the comparisons

Use grip arcs 0, 30 and 60 degrees. Rotate the grip while holding the strike fixed, then rotate both equally.

| Case | `arc_deg` | `rotation` |
| --- | --- | --- |
| FRD-01 | 0 | grip |
| FRD-02 | 0 | both |
| FRD-03 | 30 | grip |
| FRD-04 | 30 | both |
| FRD-05 | 60 | grip |
| FRD-06 | 60 | both |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`split_Hz`, `grip_J`, `decay_s`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure split peak interval and beat depth. Reject a change in eigenfrequencies under a common rotation of an otherwise circular system.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument FRD
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_frd
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_frd -- FRD-01 48000 128 1
```

Keep FRD on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
