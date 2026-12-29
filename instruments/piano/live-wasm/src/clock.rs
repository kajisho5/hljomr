//! EXP169–176. Run the same recurrence on the device thread. The device
//! receives every generated frame once, at an invariant offset. The engine
//! can never cross the end of an input quantum or wait for another worker.
use super::{dispatch, Live, Radiation, BLOCK};

const RING: usize = 2048; // ceil(0.008 * 192000) + BLOCK
const CAP: usize = 2048;
#[derive(Clone, Copy, Default)]
struct Event {
    at: u64,
    data: [u8; 3],
}
pub(super) struct Clock {
    pcm: Box<[Radiation]>,
    pending: Box<[Event]>,
    rate: u32,
    lag: usize,
    realtime: bool,
    input: u64,
    made: u64,
    head: usize,
    len: usize,
    striking: Option<u64>,
    pub minimum: usize,
}
impl Clock {
    pub fn new(rate: u32) -> Self {
        let lag = (rate * 8).div_ceil(1000) as usize;
        Self {
            rate,
            lag,
            realtime: false,
            pcm: vec![[0.; 3]; RING].into_boxed_slice(),
            pending: vec![Event::default(); CAP].into_boxed_slice(),
            input: 0,
            made: 0,
            head: 0,
            len: 0,
            striking: None,
            minimum: lag,
        }
    }
    // Opt in before the first input. A running stream must never change
    // its offset because that would repeat or delete samples.
    pub fn realtime(&mut self) -> usize {
        if self.input != 0 || self.len != 0 {
            return 0;
        }
        self.realtime = true;
        self.lag = (self.rate * 6).div_ceil(1000) as usize;
        self.minimum = self.lag;
        self.lag
    }
    pub fn reset(&mut self) {
        self.input = 0;
        self.made = 0;
        self.head = 0;
        self.len = 0;
        self.striking = None;
        self.minimum = self.lag;
    }
    pub fn push(&mut self, data: [u8; 3]) -> bool {
        if self.len == CAP {
            return false;
        }
        self.pending[(self.head + self.len) % CAP] = Event {
            at: self.input,
            data,
        };
        self.len += 1;
        true
    }
    fn apply(&mut self, p: &mut Live) {
        let mut strikes = 0;
        while self.len > 0 && self.pending[self.head].at == self.made {
            let [kind, key, value] = self.pending[self.head].data;
            self.head = (self.head + 1) % CAP;
            self.len -= 1;
            if kind == 1 && value > 0 {
                strikes += 1;
            }
            dispatch(p, kind, key, value);
        }
        if strikes >= 12 {
            self.striking = Some(self.made + p.latency() as u64);
        }
    }
    pub fn render(&mut self, p: &mut Live, output: &mut [Radiation]) {
        let n = output.len();
        let end = self.input + n as u64;
        let due = end.saturating_sub(self.lag as u64);
        // The old policy could request 160 frames in a 128-frame callback.
        // EXP500 weights the first 7 ms more heavily than the retracting
        // hammer. The due frame always wins over this scheduling hint.
        // EXP1100: account separately for the first millisecond of travel
        // and the denser compression that follows. Repay up to 10 frames
        // per 128 between strikes. The lag and the due-frame floor are fixed.
        let fast = self.realtime;
        let mut budget = if fast { 17 * n + n / 4 } else { 5 * n };
        while self.made < end {
            self.apply(p);
            let mut stop = end;
            if self.len > 0 {
                stop = stop.min(self.pending[self.head].at);
            }
            let mut cost = if fast { 16 } else { 4 };
            if let Some(start) = self.striking {
                if self.made < start {
                    stop = stop.min(start);
                } else {
                    let age = (self.made - start) * 1000;
                    let rate = self.rate as u64;
                    let boundary = if fast && age < rate {
                        cost = 24;
                        1
                    } else if age < 3 * rate {
                        cost = if fast { 32 } else { 10 };
                        3
                    } else if age < 7 * rate {
                        cost = if fast { 27 } else { 8 };
                        7
                    } else if age < 12 * rate {
                        cost = if fast { 22 } else { 6 };
                        12
                    } else {
                        self.striking = None;
                        0
                    };
                    if fast && boundary != 0 {
                        stop = stop.min(start + (boundary * rate).div_ceil(1000));
                    }
                }
            }
            let required = due.saturating_sub(self.made) as usize;
            let pos = self.made as usize % RING;
            let count = (budget / cost)
                .max(required)
                .min((stop - self.made) as usize)
                .min(RING - pos);
            if count == 0 {
                break;
            }
            p.process(&mut self.pcm[pos..pos + count]);
            budget = budget.saturating_sub(count * cost);
            self.made += count as u64;
        }
        for (j, v) in output.iter_mut().enumerate() {
            *v = match (self.input + j as u64).checked_sub(self.lag as u64) {
                Some(i) => self.pcm[i as usize % RING],
                None => [0.; 3],
            };
        }
        self.input = end;
        debug_assert!(self.made >= due && self.made <= end && n <= BLOCK);
        if end >= self.lag as u64 {
            self.minimum = self.minimum.min((self.made - due) as usize);
        }
    }
}
