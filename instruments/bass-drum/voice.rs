// EXP-KCK-001 · initial research parameters, not measured constants.
Setup {
    code: "KCK",
    midi: 33,
    gain: 0.211613,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.29,
        contact_ms: 1.36,
        sweep: 1.3,
        rattle: 0.074,
        ratios: &[1.0, 1.553, 2.11, 2.54, 3.93, 5.18, 8.39, 12.72],
    },
}
