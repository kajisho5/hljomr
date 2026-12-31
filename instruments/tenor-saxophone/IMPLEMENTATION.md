# Tenor saxophone · Neck taper and lower-lip damping

**TSX · I-075 · Proposed implementation 46/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the single-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TSX"`, call `start(48000, 58, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.150859, centroid 276.723586 Hz and PCM SHA-256 `1a25ae42e4afddda54c676e12508fd52595de77574110dd367576a46a8d127bf`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tsx.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Partition the neck into three equal-length conical sections. Put lip friction in the reed equation and log energy there separately from neck reflection loss.

**State and update order.** Construct three sections of equal length from four radii. Preserve separate incident waves at both internal joins. Add −b v to reed force, accumulating b v²dt independently from neck scattering. Reverse the pressure ramp without resetting the reed.

**Limiting-case test.** In a uniform neck each internal reflection vanishes. For a prescribed tip velocity history doubled b doubles the separately integrated lip loss.

## Run the comparisons

Hold low fingering and scale lip damping by 1, 1.5 and 2. Compare a uniform neck at matched first resonance and a downward pressure ramp.

| Case | `damping_ratio` | `neck` |
| --- | --- | --- |
| TSX-01 | 1 | taper |
| TSX-02 | 1 | uniform |
| TSX-03 | 1.5 | taper |
| TSX-04 | 1.5 | uniform |
| TSX-05 | 2 | taper |
| TSX-06 | 2 | uniform |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`lip_J`, `neck_J`, `reflection_ratio`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure extinction pressure and nonharmonic energy before cutoff. Reject the damping explanation if calculated lip dissipation is negative.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TSX
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tsx
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tsx -- TSX-01 48000 128 1
```

Keep TSX on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
