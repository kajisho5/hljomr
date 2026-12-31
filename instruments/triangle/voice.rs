// EXP-TRI-001 · initial research parameters, not measured constants.
Setup {
    code: "TRI",
    midi: 88,
    gain: 0.103933,
    model: Model::Strike {
        material: Material::Metal,
        decay: 2.35,
        contact_ms: 0.062,
        sweep: 0.0,
        rattle: 0.0,
        ratios: &[1.0, 1.45, 2.08, 2.495, 3.122, 4.5, 5.797, 7.202, 8.77],
    },
}
