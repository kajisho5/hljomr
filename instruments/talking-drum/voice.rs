// EXP-TKD-001 · initial research parameters, not measured constants.
Setup {
    code: "TKD",
    midi: 53,
    gain: 0.174486,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.38,
        contact_ms: 0.57,
        sweep: -0.35,
        rattle: 0.19,
        ratios: &[1.0, 1.65, 2.18, 2.48, 3.151, 4.21],
    },
}
