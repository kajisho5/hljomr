// EXP-BNG-001 · initial research parameters, not measured constants.
Setup {
    code: "BNG",
    midi: 62,
    gain: 0.176309,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.21,
        contact_ms: 0.58,
        sweep: 0.31,
        rattle: 0.16,
        ratios: &[1.0, 1.62, 2.19, 2.37, 3.02, 4.44, 5.26],
    },
}
