// EXP-TAI-001 · initial research parameters, not measured constants.
Setup {
    code: "TAI",
    midi: 38,
    gain: 0.121621,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 1.1,
        contact_ms: 1.17,
        sweep: 0.18,
        rattle: 0.12,
        ratios: &[1.0, 1.51, 2.09, 2.43, 3.22, 4.27, 5.4, 7.1],
    },
}
