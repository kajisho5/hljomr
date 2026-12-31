# Concert zither · Separating melody and accompaniment paths

**ZTH · I-075 · Proposed implementation 29/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "ZTH"`, call `start(48000, 64, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.296673, centroid 878.941504 Hz and PCM SHA-256 `17922268c95175c68f4594e2811d5b747456096b0d5bb1fce0551d1e8e791c12`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_zth.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Attach a stopped melody string and open accompaniment strings to distinct points on one board. Use the same mode shapes for force injection and velocity return.

**State and update order.** Store two board modes and a test bank at unison, fifth and octave. Build a port matrix B, accumulate BF into modal forces and read Bᵀv. Swap columns for the melody and unison together in both operations.

**Limiting-case test.** For arbitrary test loads verify vᵀBF=(Bᵀv)ᵀF. A zero matrix keeps every unplucked string quiet. Swapping twice restores the original response.

## Run the comparisons

Pluck one melody note with all accompaniment muted, only its unison open or all open. Swap two bridge locations without changing tuning.

| Case | `bank` | `ports` |
| --- | --- | --- |
| ZTH-01 | muted | original |
| ZTH-02 | muted | swapped |
| ZTH-03 | unison | original |
| ZTH-04 | unison | swapped |
| ZTH-05 | all | original |
| ZTH-06 | all | swapped |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`melody_J`, `unison_J`, `other_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure energy received by individual strings and melody decay. Reject a silent-bank response that survives disconnection of every bridge port.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument ZTH
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_zth
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_zth -- ZTH-01 48000 128 1
```

Keep ZTH on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
