// EXP-HDP-001 · initial research parameters, not measured constants.
Setup {
    code: "HDP",
    midi: 50,
    gain: 0.140897,
    model: Model::Strike {
        material: Material::Metal,
        decay: 1.82,
        contact_ms: 1.69,
        sweep: 0.03,
        rattle: 0.0,
        ratios: &[1.0, 2.004, 3.009, 3.44, 4.05, 5.8],
    },
}
