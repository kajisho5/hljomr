//! EXP-PNO-1782, offline observer. No feedback to the reference solver.
use super::{Piano, TAU};
use std::{
    fs::File,
    io::{BufWriter, Write},
};

#[derive(Default, Clone, Copy)]
struct Ledger {
    heat: f64,
    work: f64,
}

pub struct Trace {
    output: BufWriter<File>,
    modes: [[Ledger; 12]; 3],
}

impl Trace {
    pub fn new(path: &str) -> Self {
        let mut output = BufWriter::new(File::create_new(path).unwrap());
        writeln!(output,"sample,string,polar,H,Hz,q_m,v_ms,phase_rad,E_J,heat_J,to_board_J,force_N,B_m,V_ms,board_J,board_heat_J").unwrap();
        Self {
            output,
            modes: Default::default(),
        }
    }
    pub fn finish(mut self) {
        self.output.flush().unwrap()
    }
    pub fn observe(&mut self, p: &Piano, sample: usize, rate: usize) {
        // B is the displacement at the end of the step. Work uses the
        // midpoint force and the actual displacement of the driving point.
        let mut b = 0.;
        let mut db = 0.;
        for m in &p.board {
            b += m.port * m.q;
            db += m.port * m.dx;
        }
        // Rounded 25 ms grid, even for 44.1 kHz.
        let save = ((sample * 40 + rate / 2) / rate * rate + 20) / 40 == sample;
        let board = if save {
            p.board.iter().map(|m| m.energy(0.)).sum::<f64>()
        } else {
            0.
        };
        for (s, string) in p.strings.iter().enumerate() {
            let np = if string.modes[1].y == 1. { 1 } else { 2 };
            for (i, m) in string.modes.iter().take(6 * np).enumerate() {
                let l = &mut self.modes[s][i];
                let z = m.q - m.port * b / m.k;
                let f = m.port * (z - 0.5 * (m.dx - m.port * db / m.k));
                l.heat += m.drag * m.dx * m.dx;
                l.work += f * db;
                if save {
                    let w = (m.k / m.m).sqrt();
                    let phase = (-m.v / w).atan2(z);
                    writeln!(self.output,"{sample},{},{},{},{:.9},{:.10e},{:.10e},{:.10},{:.12e},{:.12e},{:.12e},{:.10e},{:.10e},{:.10e},{:.10e},{:.12e}",s+1,i%np,1+i/np,w/TAU,m.q,m.v,phase,m.energy(b),l.heat,l.work,f,b,db/p.dt,board,p.loss[2]).unwrap();
                }
            }
        }
    }
}
