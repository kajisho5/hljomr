//! EXP-PNO-1805..07. Compiled in a private scalar instrument only.
use super::{Bank, K, Live, N, Radiation, dot};
use std::io::{BufRead, Write};
const FS: usize = 48000;
#[derive(Default, Clone)]
pub(super) struct Sensor {
    pub width: f64,
    pub end: (f64, f64, f64),
    pub arrival: f64,
    pub flight: bool,
    pub reaction: f32,
    pub xb: f32,
    pub direct: f32,
    split: bool,
    pub early: bool,
    pub compliance: f64,
    pos0: f64,
    jack: f64,
    caught: bool,
    lever: bool,
    steps: usize,
    start: f64,
    peak: f64,
    min: f64,
    work: [f64; 2],
    gap: [f64; 2],
    vel: [f64; 2],
    prev: [f64; 2],
    force: [f64; 2],
    initial: f64,
    peak_individual: f64,
    approach: [f64; 2],
    last: f64,
    poslaunch: f64,
    vlaunch: f64,
    loading: [f64; 2],
    count: [u32; 2],
    time: [f64; 2],
}
impl Sensor {
    pub fn begin(&mut self, mask: u8, age: Option<f64>, off: Option<f64>, speed: &mut f64) {
        let (mut x, mut v, retired) = self.end;
        *self = Self {
            split: mask & 32 != 0,
            early: mask & 192 == 192,
            compliance: if mask & 160 == 160 { 0.3 } else { 1. },
            flight: mask & 64 != 0,
            width: self.width,
            ..Default::default()
        };
        if !self.flight {
            return;
        }
        // Advance the previous rebound in a return spring, with a check and a
        // repetition lever. A silent idle period beyond 250 ms is at equilibrium.
        self.jack = 1.;
        if let Some(a) = age {
            let travel = (a - if self.early { 0.010 } else { 0.012 } - retired).max(0.);
            let mut t = 0.;
            self.jack = 0.;
            while t < travel.min(0.25) {
                let h = (travel - t).min(1. / 48000.);
                let lift = off.map_or(0., |dt| (dt - travel + t).max(0.));
                if lift == 0. && x <= -0.012 {
                    x = -0.012;
                    v = 0.;
                    self.caught = true;
                }
                if lift > 0. && lift < 0.012 {
                    self.lever = true;
                }
                let target = if self.lever && lift < 0.012 {
                    -0.009
                } else {
                    -0.043
                };
                let rate = if self.lever && lift < 0.012 {
                    305.
                } else {
                    109.
                };
                v += h * (rate * rate * (target - x) - 2. * rate * v);
                x += h * v;
                if lift > 0. && x < -0.006 {
                    self.jack += h * (1. - self.jack) / 0.004;
                }
                t += h;
            }
            if travel > 0.25 && off.is_some_and(|d| d > 0.15) {
                x = -0.043;
                v = 0.;
                self.jack = 1.;
            }
            // Assumed fraction of input work transmitted through shallow return.
            *speed *= (0.40 + 0.60 * self.jack).sqrt();
        } else {
            x = -0.043;
            v = 0.;
        }
        self.pos0 = x;
        // MIDI gives no key trajectory. A driven cubic segment matches x,v
        // at let-off then free flight in gravity for the last 2 ms.
        let d = 0.002;
        let g = 9.81;
        let v1 = *speed + g * d;
        let x1 = -(*speed * 0.001).min(0.00035) - v1 * d + 0.5 * g * d * d;
        let a = (3. * (x1 - x) - 0.01 * (2. * v + v1)) / 0.01_f64.powi(2);
        let b = (2. * (x - x1) + 0.01 * (v + v1)) / 0.01_f64.powi(3);
        let dt = 1. / 48000.;
        for j in 0..480 {
            let t = j as f64 * dt;
            let acc = 2. * a + 6. * b * t;
            x += v * dt + 0.5 * acc * dt * dt + b * dt.powi(3);
            v += acc * dt + 3. * b * dt * dt;
        }
        self.poslaunch = x;
        self.vlaunch = v;
        if self.early {
            self.arrival = x;
            *speed = v;
            return;
        }
        for _ in 0..96 {
            x += (v - 0.5 * g * dt) * dt;
            v -= g * dt;
        }
        self.arrival = x;
        *speed = v;
    }
    pub fn faces(&mut self, g: f64, dx: f64, v: f64, dv: f64) -> (f64, f64) {
        let dx = dx * self.compliance;
        let dv = dv * self.compliance;
        self.gap = [g - dx, g + dx];
        self.vel = [v - dv, v + dv];
        if !self.split || dx == 0. {
            return (g, 0.);
        }
        let [a, b] = self.gap.map(|x| x.max(0.).powf(2.45));
        if a + b == 0. {
            return (g.min(0.), 0.);
        }
        // Common hysteresis state, individual unilateral surface loads.
        ((0.5 * (a + b)).powf(1. / 2.45), (a - b) / (a + b))
    }
    pub fn sample(&mut self, h: f64, f: f64, g: f64, skew: f64) {
        if self.steps == 0 {
            self.initial = g;
            self.peak_individual = self.gap[0].max(self.gap[1]);
        }
        if self.peak == 0. && f > 0. {
            self.start = self.steps as f64 * h - if self.early { 0.002 } else { 0. };
            self.approach = self.vel;
        }
        self.peak = self.peak.max(f);
        self.min = self.min.min(f);
        self.steps += 1;
        self.last = f;
        for j in 0..2 {
            let fnew = f * 0.5 * (1. + if j == 0 { skew } else { -skew });
            if fnew > 0. {
                if self.force[j] == 0. {
                    self.count[j] += 1;
                }
                self.time[j] += h;
            }
            let delta = self.gap[j].max(0.) - self.prev[j].max(0.);
            let w = 0.5 * (fnew + self.force[j]) * delta;
            self.work[j] += w;
            self.loading[j] += w.max(0.);
            self.prev[j] = self.gap[j];
            self.force[j] = fnew;
        }
    }
}

fn new(mask: u8, cc: u8) -> Live {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    p.history_response(mask);
    assert!(p.prepare_profile(1761));
    p.reset();
    assert!(p.action(0., 0., 0.25));
    assert_eq!(p.latency(), 576);
    p.control(64, cc);
    advance(&mut p, 7200);
    p
}
fn energies(p: &Live, i: usize) -> [f64; 7] {
    let e = energy(p, i);
    let b = &p.banks[i];
    [
        e[0],
        e[1],
        e[2],
        e[3],
        e[4],
        e[5],
        kinetic(
            b.fourth[0],
            b.fourth[1],
            b.fourth_g,
            p.piano.keys[i].string.mass,
        ),
    ]
}
fn render(
    p: &mut Live,
    key: u8,
    vel: u8,
    n: usize,
    branch: &str,
    trace: bool,
    out: &mut impl Write,
) {
    let i = usize::from(key - 21);
    let e = energies(p, i);
    clear(p, key, branch);
    let post = energies(p, i);
    // Change a reciprocal coupling coefficient, including its compliance term.
    let (b, k) = (&mut p.banks[i], &mut p.piano.keys[i]);
    let m = &mut k.string;
    let load = match branch {
        "load80" => 0.8,
        "load120" => 1.2,
        _ => 1.,
    };
    let loss = match branch {
        "drag80" => 0.8,
        "drag120" => 1.2,
        _ => 1.,
    };
    for j in 0..N {
        b.drag[j] *= loss;
        if b.spring[j] > 0. {
            b.correction += (load * load - 1.) * b.bridge[j] * b.contact[j] / b.spring[j];
        }
        b.bridge[j] *= load;
        b.contact[j] *= load;
    }
    for j in 0..K {
        m.damping[j] *= f64::from(loss);
        m.bridge[j] *= f64::from(load);
    }
    m.loss_key = None;
    if branch == "lift" {
        k.held = true;
        k.cut_until = 0;
        b.release = 1.;
    }
    if vel > 0 {
        assert!(p.score_on(key, vel));
    }
    let stroke = p.piano.keys[i].stroke;
    let mut data = Vec::<f32>::with_capacity(n * if trace { 48 } else { 2 });
    let mut prev = p.banks[i].sensor.xb;
    for _ in 0..n {
        let mut a = [[0.; 3]];
        p.process(&mut a);
        data.extend(stereo(a[0]));
        if !trace {
            continue;
        }
        let b = &p.banks[i];
        let k = &p.piano.keys[i];
        let s = &b.sensor;
        data.extend(a[0]);
        data.extend([
            s.reaction,
            s.xb,
            (s.xb - prev) * 48000.,
            s.direct,
            p.last_paths[3][2],
            p.last_paths[1][2],
        ]);
        prev = s.xb;
        data.extend(
            [
                k.pos, k.speed, s.last, s.gap[0], s.gap[1], s.vel[0], s.vel[1], s.force[0],
                s.force[1],
            ]
            .map(|x| x as f32),
        );
        data.extend(b.delta.map(|x| x * 48000.));
        data.extend(b.side.v.map(|x| x * 48000.));
        data.extend([b.transverse[1] * 48000., b.fourth[1] * 48000.]);
        data.extend(p.piano.panel.iter().map(|m| m.v as f32));
        data.extend(p.board.iter().map(|m| m.v * 48000.));
        data.extend([b.x[0], b.x[K], b.side.x[0], b.transverse[0], b.fourth[0]]);
    }
    let b = &p.banks[i];
    let s = &b.sensor;
    assert!(!b.hit.batch);
    let mut meta = vec![
        stroke.map_or(0., |st| st.hit),
        s.width,
        s.initial,
        s.peak_individual,
        s.start,
        s.peak,
        s.min,
        b.contact_time,
        f64::from(b.course.touches),
        s.approach[0],
        s.approach[1],
        s.work[0],
        s.work[1],
        s.loading[0],
        s.loading[1],
        s.time[0],
        s.time[1],
        f64::from(s.count[0]),
        f64::from(s.count[1]),
        b.felt_work,
        b.compression,
        s.pos0,
        s.jack,
        u8::from(s.caught) as f64,
        u8::from(s.lever) as f64,
        s.poslaunch,
        s.vlaunch,
        s.arrival,
    ];
    for j in 0..7 {
        meta.push(e[j] - post[j]);
    }
    meta.extend(
        p.piano.keys[i]
            .string
            .w2
            .map(|w| w.sqrt() / std::f64::consts::TAU),
    );
    meta.extend(
        [b.spring[0], b.spring[K], b.side.g[0]]
            .map(|g| 48000. * (f64::from(g).sqrt() * 0.5).asin() / std::f64::consts::PI),
    );
    assert!(data.iter().all(|x| x.is_finite()));
    writeln!(out, "{} {}", meta.len(), data.len() / n).unwrap();
    let mut bytes = Vec::with_capacity(8 * meta.len() + 4 * data.len());
    for x in meta {
        bytes.extend(x.to_le_bytes());
    }
    for x in data {
        bytes.extend(x.to_le_bytes());
    }
    out.write_all(&bytes).unwrap();
    out.flush().unwrap();
}

pub fn run() {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut p = new(15, 0);
    let mut saved = p.clone();
    for line in std::io::stdin().lock().lines() {
        let l = line.unwrap();
        let c: Vec<_> = l.split_whitespace().collect();
        let u = |j: usize| c[j].parse::<u8>().unwrap();
        let n = |j: usize| c[j].parse::<usize>().unwrap();
        match c[0] {
            "new" => p = new(u(1), u(2)),
            "wait" => advance(&mut p, n(1)),
            "on" => assert!(p.score_on(u(1), u(2))),
            "off" => p.score_release(u(1), u(2)),
            "cc" => p.control(64, u(1)),
            "save" => saved = p.clone(),
            "clone" => p = saved.clone(),
            "read" => render(&mut p, u(1), u(2), n(3), c[4], u(5) != 0, &mut out),
            _ => panic!("Unexpected input"),
        }
    }
}
