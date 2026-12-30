//! Nocturne Response. Separate plug-in identity keeps Lab sessions reproducible.
#![forbid(unsafe_code)]
use nocturne_physics::live::Live;
use volund::{
    dsp::{Filter, Part},
    prelude::*,
};
volund::params!();
mod rate;

struct Concert {
    piano: Option<Live>,
    converter: Option<rate::Converter>,
    held: [u16; 88],
    owners: [u16; 88],
    channels: u16,
    sounding: bool,
    diaphragm: Filter,
    reflections: [f32; 4096],
    taps: [usize; 4],
    cursor: usize,
    room: bool,
    player_field: bool,
}
impl Default for Concert {
    fn default() -> Self {
        Self {
            piano: None,
            converter: None,
            held: [0; 88],
            owners: [0; 88],
            channels: 0,
            sounding: false,
            diaphragm: Filter::default(),
            reflections: [0.; 4096],
            taps: [0; 4],
            cursor: 0,
            room: false,
            player_field: false,
        }
    }
}
impl Effect for Concert {
    type Params = Params;
    const PHYSICAL_PEDAL: bool = true;
    fn prepare(&mut self, p: &Params, s: &Setup) {
        let native = [44100, 48000, 88200, 96000, 176400, 192000]
            .into_iter()
            .find(|&r| f64::from(r) == s.rate);
        let internal = native.unwrap_or(if s.rate <= 44100. { 44100 } else { 48000 });
        self.converter = native
            .is_none()
            .then(|| rate::Converter::new(s.rate, internal));
        let mut piano = Live::new(internal, 2., 1.).expect("native rate");
        let profile = match p.voicing.now() {
            Voicing::Original => 1750,
            Voicing::Even => 1759,
            Voicing::Refined
            | Voicing::Release
            | Voicing::Touch
            | Voicing::Room
            | Voicing::Stage
            | Voicing::Player
            | Voicing::Balance => 1761,
        };
        self.room = p.voicing == Voicing::Room || p.voicing == Voicing::Player;
        self.taps = [0.0017, 0.0031, 0.0067, 0.0093]
            .map(|t| ((t * s.rate).round() as usize).clamp(1, 4095));
        let stage = p.voicing == Voicing::Stage || p.voicing == Voicing::Player;
        let balance = stage || p.voicing == Voicing::Balance;
        let touch = balance || self.room || p.voicing == Voicing::Touch;
        self.player_field = false;
        if stage && p.resonance != Resonance::Off {
            if p.resonance == Resonance::Pair && p.body != Body::Classic {
                if p.body == Body::Timber && p.bridge != Bridge::Off {
                    let mask = match p.history.now() {
                        History::Felt => 1,
                        History::Course => 2,
                        History::Plate => 4,
                        History::Pedal => 8,
                        History::Live if p.duplex == Duplex::On => 31,
                        History::Live => 15,
                        _ => 0,
                    };
                    if mask != 0 && p.bridge == Bridge::Field {
                        piano.history_response(mask);
                    } else {
                        piano.bridge_response(p.bridge == Bridge::Field);
                    }
                    self.player_field = self.room && p.bridge == Bridge::Field;
                } else {
                    piano.string_response(p.body == Body::Timber);
                }
            } else {
                piano.resonant_response(p.resonance == Resonance::Coupled);
            }
        } else if stage {
            piano.stage_response();
        } else {
            piano.study_response(touch || p.voicing == Voicing::Release, touch, balance);
        }
        assert!(piano.prepare_profile(profile));
        if p.pitch == Pitch::_442Hz {
            piano.set_environment(20., 50., 0., 442).unwrap();
        }
        self.piano = Some(piano);
        self.diaphragm.prepare(s);
        self.reset();
    }
    fn reset(&mut self) {
        self.reflections.fill(0.);
        self.cursor = 0;
        if let Some(c) = self.converter.as_mut() {
            c.clear();
        }
        self.held.fill(0);
        self.owners.fill(0);
        self.channels = 0;
        self.sounding = false;
        if let Some(p) = self.piano.as_mut() {
            p.reset();
        }
        self.diaphragm.reset();
    }
    fn control(&mut self, params: &Params, _: &Context) {
        let Some(p) = self.piano.as_mut() else { return };
        p.action(
            params.felt.now() * 0.01,
            params.wear.now() * 0.01,
            params.action.now() * 0.01,
        );
        p.control(67, (params.soft.now() * 1.27).round() as u8);
        p.control(66, if params.hold == Hold::On { 127 } else { 0 });
        let (hz, q) = match params.capsule.now() {
            Capsule::Condenser => (15500., 0.85),
            Capsule::Dynamic => (8900., 0.74),
            Capsule::Ribbon => (6400., 0.61),
            Capsule::Direct => return,
        };
        self.diaphragm.low_pass(hz, q);
    }
    fn damper(&mut self, depth: u8) {
        if let Some(p) = self.piano.as_mut() {
            p.control(64, depth);
        }
        self.sounding |= depth != 0;
    }
    fn note(&mut self, _: &Params, _: &Context, n: &Note) {
        if !(21..=108).contains(&n.key) || n.channel >= 16 {
            return;
        }
        let Some(p) = self.piano.as_mut() else { return };
        let bit = 1 << n.channel;
        let i = usize::from(n.key - 21);
        let speed = (n.force.clamp(0., 1.) * 127.).round() as u8;
        if n.on {
            self.sounding = true;
            self.channels |= bit;
            self.held[i] |= bit;
            self.owners[i] = bit;
            p.score_on(n.key, speed.max(1));
        } else if self.held[i] & bit != 0 {
            self.held[i] &= !bit;
            if self.held[i] == 0 {
                p.score_release(n.key, speed);
            }
        }
    }
    fn cut(&mut self, channel: Option<u8>, key: Option<u8>) {
        let Some(p) = self.piano.as_mut() else { return };
        let mask = match channel {
            Some(c @ 0..=15) => 1 << c,
            Some(_) => return,
            None => u16::MAX,
        };
        if key.is_none() {
            self.channels &= !mask;
            if self.channels == 0 {
                p.silence();
                if let Some(c) = self.converter.as_mut() {
                    c.clear();
                }
                self.diaphragm.reset();
                self.sounding = false;
                self.reflections.fill(0.);
                self.cursor = 0;
            }
        }
        for i in 0..88 {
            let k = i as u8 + 21;
            if key.is_some_and(|v| v != k) {
                continue;
            }
            self.held[i] &= !mask;
            if self.owners[i] & mask != 0 {
                self.owners[i] = self.held[i];
                if self.held[i] == 0 {
                    p.note_off(k);
                    p.cut(k);
                }
            }
        }
    }
    fn process(&mut self, p: &Params, b: &mut Block) {
        let mut out = [[0.; 3]; 32];
        if self.sounding
            && let Some(piano) = self.piano.as_mut()
        {
            if let Some(c) = self.converter.as_mut() {
                c.render(piano, &mut out[..b.frames()]);
            } else {
                piano.process(&mut out[..b.frames()]);
            }
        }
        for (i, y) in out.iter().take(b.frames()).enumerate() {
            let mut stereo = [
                y[0] + 0.68 * y[1] + 0.86 * y[2],
                0.68 * y[0] + y[1] + 0.86 * y[2],
            ];
            if self.room {
                // Fixed early arrivals in the side channel. The mono sum is unchanged.
                let i = self.cursor;
                self.reflections[i] = (stereo[0] + stereo[1]) * 0.5;
                let [a, b, c, d] = self.taps.map(|t| self.reflections[(i + 4096 - t) & 4095]);
                let side = if self.player_field {
                    // Existing path lengths. Increase the near lid contribution
                    // from the lateral component. Retain the mono pressure.
                    0.30 * (a - b) + 0.15 * (c - d) + 0.36 * (y[0] - y[1])
                } else {
                    0.23 * (a - b) + 0.13 * (c - d)
                };
                stereo[0] += side;
                stereo[1] -= side;
                self.cursor = (i + 1) & 4095;
            }
            for (ch, x) in stereo.iter_mut().enumerate() {
                *x *= 7.15;
                if p.capsule != Capsule::Direct {
                    *x = self.diaphragm.next(ch, *x);
                }
                let d = 0.08 * p.drive.at(i);
                *x = (*x / (1. + d * d * *x * *x).sqrt()).clamp(-0.95, 0.95);
            }
            b.put(i, stereo);
        }
    }
    fn latency(&self, _: &Params) -> usize {
        let n = self.piano.as_ref().map_or(0, Live::latency);
        self.converter.as_ref().map_or(n, |c| c.latency(n))
    }
    fn tail(&self, _: &Params) -> f64 {
        15.
    }
}
volund::plugin!(Concert);
