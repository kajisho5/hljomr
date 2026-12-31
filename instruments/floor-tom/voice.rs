// EXP-FTM-001 · initial research parameters, not measured constants.
Setup {
    code: "FTM",
    midi: 43,
    gain: 0.133467,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.79,
        contact_ms: 0.98,
        sweep: 0.22,
        rattle: 0.058,
        ratios: &[1.0, 1.253, 1.64, 2.09, 2.46, 3.57, 4.88],
    },
}
