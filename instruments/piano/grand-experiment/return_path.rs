//! EXP-PNO-1874. Reduced backcheck compression and key return.
//! Compression (m) is loaded only by a captured rebound. The two relaxation
//! rates describe a supported vs unloaded pad. Both are positive. No attempt
//! to reconstruct pianist force from a MIDI gate.
#[derive(Default)]
pub struct ReturnPath {
    compression: f64,
    released: Option<u32>,
}
impl ReturnPath {
    pub fn launch(&mut self) {
        self.released = None;
        self.compression = 0.;
    }
    pub fn release(&mut self, t: u32) {
        self.released = Some(t);
    }
    pub fn catch(&mut self, u: f64, compliance: f64) {
        if self.released.is_none() {
            self.compression = 0.0014 * (compliance * u / 0.0014).tanh();
        }
    }
    // Normalized return stroke. Critical step, 90% at about 26 ms.
    pub fn travel(&self, t: u32, sr: f64) -> f64 {
        match self.released {
            None => 0.,
            Some(start) => {
                let a = 150. * (t - start) as f64 / sr;
                1. - (1. + a) * (-a).exp()
            }
        }
    }
    pub fn relax(&mut self, held: f64, free: f64) {
        self.compression *= if self.released.is_some() { free } else { held };
    }
    pub fn project(&self, t: u32, sr: f64, partial: f64) -> f64 {
        // Fraction of the coupling transmitted at an incomplete return.
        self.compression * (1. - partial * (1. - self.travel(t, sr)))
    }
}
#[test]
fn release_prevents_late_capture() {
    let mut path = ReturnPath::default();
    path.release(20);
    path.catch(1.4, 0.001);
    assert_eq!(path.project(24, 48000., 0.), 0.);
    path.launch();
    path.catch(1.4, 0.001);
    let x = path.project(0, 48000., 0.);
    assert!(x > 0. && x < 0.0014);
    path.relax(0.9, 0.8);
    path.release(10);
    path.relax(0.9, 0.8);
    assert!((path.project(20, 48000., 0.) - 0.72 * x).abs() < 1e-14);
    assert!(path.project(20, 48000., 1.) < path.project(1000, 48000., 1.));
}
#[test]
fn key_return_invariant_in_seconds() {
    let mut path = ReturnPath::default();
    path.release(0);
    let mut prev = 0.;
    for ms in 0..100 {
        let q = path.travel(ms * 48, 48000.);
        assert!(q >= prev && q <= 1.);
        assert_eq!(q, path.travel(ms * 192, 192000.));
        prev = q;
    }
}

// EXP-PNO-1876. Support plus a Maxwell element (spring in series with
// a dashpot). Unit effective mass. e' = v - e/tau. Midpoint discretization
// makes the free step dissipate dt*(drag*vm^2 + k*em^2/tau).
pub struct Maxwell {
    dt: f64,
    half: f64,
    spring: f64,
    drag: f64,
    k: f64,
    loaded: f64,
    free: f64,
}
impl Maxwell {
    pub fn new(sr: f64, omega: f64, drag: f64, tau: f64, ratio: f64) -> Self {
        assert!((0.002..=0.08).contains(&tau) && (0.25..=2.).contains(&ratio));
        let dt = 1. / sr;
        let half = 0.5 * dt;
        let spring = omega * omega;
        Self {
            dt,
            half,
            spring,
            drag,
            k: 0.10 * spring,
            loaded: 1. / (1. + half / tau),
            free: 1. / (1. + half / (tau * ratio)),
        }
    }
    pub fn step(&self, x: &mut f64, v: &mut f64, e: &mut f64, released: bool) {
        let a = if released { self.free } else { self.loaded };
        let vm = (*v - self.half * (self.spring * *x + self.k * a * *e))
            / (1. + self.half * (self.drag + self.half * (self.spring + self.k * a)));
        let em = a * (*e + self.half * vm);
        *x += self.dt * vm;
        *v = 2. * vm - *v;
        *e = 2. * em - *e;
    }
}
#[test]
fn passive_between_captures() {
    for sr in [48000., 96000., 192000.] {
        let m = Maxwell::new(sr, 60., 2.5, 0.012, 0.5);
        let energy = |x: f64, v: f64, e: f64| 0.5 * (m.spring * x * x + v * v + m.k * e * e);
        let (mut x, mut v, mut e) = (0., 0.03, 0.);
        let mut prev = energy(x, v, e);
        for j in 0..(sr as usize / 2) {
            let (v0, e0) = (v, e);
            let released = j >= sr as usize / 8;
            m.step(&mut x, &mut v, &mut e, released);
            let lost = m.dt
                * (m.drag * ((v0 + v) * 0.5).powi(2)
                    + m.k * ((e0 + e) * 0.5).powi(2) / if released { 0.006 } else { 0.012 });
            let now = energy(x, v, e);
            assert!(now <= prev + 1e-17 && (prev - now - lost).abs() < 1e-17);
            prev = now;
        }
    }
}
