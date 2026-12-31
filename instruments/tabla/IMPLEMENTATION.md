# Tabla · Distributed mass of the syahi

**TBA · I-075 · Proposed implementation 13/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TBA"`, call `start(48000, 57, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.392368, centroid 482.468056 Hz and PCM SHA-256 `ec54974fcaa51ac496d0d1142659f837ff870429253aa2f8ff750c73d6b924f5`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tba.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Form a circular membrane mass matrix by summing mode-shape products on 12 concentric rings. Add the patch density only within 0.32 radii. Solve the generalized eigenproblem before rendering.

**State and update order.** Keep full mass and stiffness matrices. Use a central disk of radius 0.35R as a trial patch and normalize its integrated added mass. Start at 12 rings, split boundary cells by area, factor M once and solve Kφ=ω²Mφ. Project the strike after mass normalization.

**Limiting-case test.** Both profiles agree at zero mass. Verify positive pivots, equal integrated loads and M-orthogonality. Increasing mass alone cannot raise the ordered eigenvalues at fixed stiffness.

## Run the comparisons

Compare zero, 20% and 40% added membrane mass with the same mass distributed uniformly. Repeat with 24 rings and two strike radii.

Use an initial circular radius of 75 mm and areal density of 0.35 kg/m². Fit uniform tension to the unloaded lowest peak. Use mass-matrix increments ΔMᵢⱼ = Σ Δρᵣ Aᵣ φᵢ(r)φⱼ(r) for axisymmetric modes. Include angular quadrature for non-axisymmetric modes. Test strikes at 0.2 and 0.65 radii. Match the lowest frequency of the uniform-mass control by adjusting its tension once. Never fit the five partial ratios independently.

| Case | `added_pct` | `profile` |
| --- | --- | --- |
| TBA-01 | 0 | centre |
| TBA-02 | 0 | uniform |
| TBA-03 | 20 | centre |
| TBA-04 | 20 | uniform |
| TBA-05 | 40 | centre |
| TBA-06 | 40 | uniform |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`mass_kg`, `f2_over_f1`, `f5_over_f1`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure cents to the nearest harmonic for five resolved modes and their node locations. Reject a common pitch multiplier that leaves every modal ratio unchanged.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TBA
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tba
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tba -- TBA-01 48000 128 1
```

Keep TBA on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
