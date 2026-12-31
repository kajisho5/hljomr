# How to test a proposed mechanism

[Instrument designs](README.md) · [Related publications](prior-art.md)

These are experimental instructions. Only the baseline renders and the similarity screen in the report have been run. Read the model page for the intervention, observable and rejection case. A default below is a controlled simulation fixture, never a measured property of a named instrument.

## Trial setup

1. Start from rest at 48 kHz, A4 = 440 Hz, the note in the archived baseline and normalized effort 0.72 unless overridden. Hold a sustained excitation for 1 s, then observe for 1 s. Extend the run through the entire specified gesture plus 1 s of free response. For a sweep, use a continuous triangular ramp unless otherwise specified. Use a 5 ms raised cosine at control endpoints. When the test requires a different note, record the actual sounding pitch and fingering. Use a fixed random stream for paired tests and rerun with three other seeds.
2. First reproduce the existing solver. For a new degree of freedom do a separate offline solve. State all assumed lengths, masses, material constants, clearances and losses in SI units in the trial record. For properties not supplied by the baseline, use a documented measurement or sweep a bounded assumption. Missing geometry is an open calibration task. A ratio of 1 means the value in that trial record. For generic pressure sweeps use 0–2 kPa over 2 s, for generic impacts 1 m/s and for generic plucks 1 mm displacement. Adjust for a documented playing range before judging plausibility.
3. Branch from a copy of the same state at the intervention. Keep source work, radiation gain and receiver geometry fixed unless they are the variables. Log each port's effort, velocity or volume flow, energy and event times before summation. Compare disconnected, one-way and two-way paths where applicable. For a damping control remove both the spring and damper of the disabled path. Only normalize the playback copy for listening.
4. Repeat at 96 kHz, double the spatial resolution where applicable and rerun in 64-, 128- and 257-sample blocks. Use preallocated state and fixed-size logs. Do not allocate, lock or read files on the audio thread. Use a fixed iteration cap and count unconverged steps as failures. Start with an implicit midpoint solve, 12 iterations and relative residual 1e−8 in normalized coordinates. Check convergence before optimizing or discarding modes.

## Coupling and energy

Use generalized coordinates q and velocity v. For a linear mode with mass m, frequency f and decay rate σ, integrate m dv/dt = F − 2mσv − m(2πf)²q, dq/dt = v. At a port with shape vector b, read velocity bᵀv and return generalized force bF. Apply a reaction to the other body. Where placement changes, account for the work of the moving constraint. Precompute mode shapes and static scattering terms outside the render loop.

During compressive contact define penetration δ positive into the surface. One candidate is potential K max(δ,0)^(p+1)/(p+1), with K in N/mᵖ, p = 1.5 for a first test. Use its discrete potential difference divided by the penetration change for elastic work, taking the derivative at zero change. Separate steps crossing first or last contact. Add dissipative loading only while closing. Apply no tension after separation. Resolve rigid impacts separately with restitution in [0,1]. Do not apply both restitution and contact loss for the same event without accounting for the combined work.

Track stored kinetic, elastic and acoustic energy E, external work W (including changes in tension, mass boundaries and pedal position), heat D and radiated energy R. Sum FvΔt at mechanical ports and pressure times volume flow times Δt at acoustic ports. Signed internal work must cancel between bodies, counting energy held in couplers. Log the residual E(t)−E(0)+D+R−W. A microphone sample squared has arbitrary gain and cannot replace this ledger. Reject an unpowered passive run with sustained energy growth. For the offline reference aim for absolute end residual below 0.1% of initial energy plus positive supplied work. A zero-energy test must stay silent. If quantities lack physical units, label the result normalized and restrict the balance to the normalized subsystem.

## Hammer

Use a finite hammer mass and compressive contact against the weighted sum of unison displacements. Update hammer momentum by the negative string impulse. Keep individual damper states, string phases and board coordinates through each key event. Use a silent lift with no strike and compare the energy in an untouched string to the same band at the microphone. The existing felt test is a regression control only.

## Bow

Use incident transverse waves from both sides and impedance Z = sqrt(Tμ), with tension T and line density μ. Start with the sticking demand 2Z(v_bow−v_free), limited by static friction times normal load. Above that threshold solve sliding with friction opposed to relative slip and track the load on each contacted string. Return the shared bridge velocity once. Keep bow work and frictional loss separate. For a reference crossing, prescribe θ from 0 to π/2 with a raised cosine. Zero normal force removes the contact constraint.

## Pluck

For a flexible string start with modes sin(nπx/L), frequency n sqrt(T/μ)/(2L). For stiffness B multiply by sqrt((1+B n²)/(1+B)). Project the initial triangular displacement or integrate the actual finger force over the contact footprint. Use the same projection for the bridge or fret reaction. Do not inject a second initial displacement at release. For a moving bridge or finger include short spans and evaluate new tension from T = T₀ + EA ΔL/L with Young's modulus E and section area A. Track the active boundary and any radiated signal independently.

## Flow

Use pressure relative to ambient in Pa and volume flow in m³/s. Set air density to 1.2 kg/m³ and speed to 343 m/s for comparisons. For a chamber volume V use C = V/(ρc²) and C dp/dt = U_in − ΣU_out. A neck with area A and effective length ℓ uses inertance M = ρℓ/A and M dU/dt = Δp − RU, R ≥ 0. A closed branch has zero flow. At a junction enforce common pressure and conservation of volume flow. Use characteristic impedance ρc/A, propagation time ℓ/c, passive losses and a radiation termination. Measure inlet impedance with a low-level probe before adding a player.

For reed and lip tests couple the effective blade or lip area to Δp and use U = Cd A_open sign(Δp) sqrt(2|Δp|/ρ) for a first aperture law. Start Cd at 0.65, vary ±20%, and include swept volume from the moving element. Change orientation for an outward opening valve. For jets try convection time d/(0.4u) for path d and jet speed u, with a zero-flow branch at rest. Feed delayed transverse deflection into a smooth edge splitter, initially tanh(offset / jet half-width). For register tests remove the prescribed pitch driver. A passive pole by itself is not evidence of self-oscillation.

## Impact

Project the contact patch onto each surface mode. Pair the opposite force on the striker, wire or second plate. Distinguish the onset of compression from each subsequent contact sample. For air coupling use signed area integrals of the mode shapes to convert velocity to volume flow. For rotating or moving supports count mechanical actuation as work. Compare the proposed return path with the existing reduced secondary oscillator and with that oscillator removed to avoid double-counting a body resonance.

## Single-note gates

Keep the [existing probe](../../../shared/voices/measure.py) at 44.1, 48 and 96 kHz, including the gain-only touch check. It tests finite output, peak between 0.001 and 1, first-second RMS above −60 dBFS, absolute mean below 0.005 and a lower last-200-ms level. For the designated pitched families require a resolved local fundamental within 6 cents. Keep the maximum-input [pre-protection grid](../../../shared/voices/grid.py) below 1 and the current [brass checks](../../../shared/voices/compare.py). Test the dedicated piano and violin with their own probes. Always preserve failed examples alongside successful trials.

For a new comparison measure 2–8 kHz power relative to 20 Hz–12 kHz unless another band is stated. Use identical Hann windows, report start and duration, and compare raw levels before ratios. Use 10 ms sliding RMS with 1 ms hop for onset at 10% of held RMS for at least 20 ms. For short impulses report peak time instead. Fit decay slopes only above the measured floor. Log unavailable partials or censored tails as missing. When a change is comparable to the spread from rate, discretization or seed, mark the result inconclusive. Confirm plausible differences in a randomized loudness-matched comparison on unused notes with fixed room and microphone conditions. Record instrument, player, material, rights and recording conditions for any external reference. No such listening or external calibration is claimed here.
