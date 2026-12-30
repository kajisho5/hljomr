"""EXP-PNO-1790. Offline factorial experiment on a disposable copy.
Run from any directory with Python 3.10+, numpy and Rust. Supply a new
output directory. Optional local event file via --events PATH
(frame, status, data1, data2, space separated, final status 0).
"""
import argparse
import csv
from pathlib import Path
import shutil
import subprocess
import sys
import numpy as np

def prepare(out):
    src = Path(__file__).resolve().parent
    root = out/'physics'
    base = src.parents[2]/'physics'
    if root.is_relative_to(base):
        raise ValueError('Choose an output directory outside physics.')
    shutil.copytree(base, root, ignore=shutil.ignore_patterns('target', '.git'))
    code = root/'src/live.rs'
    s = code.read_text(encoding='utf8')
    assert s.count('pub struct Live {') == 1
    s = s.replace('pub struct Live {','pub struct Live {\n    pub trial: u8,')
    s = s.replace('study_release: false,','trial: 0,\n            study_release: false,')
    # Proxy for pedal closure. Require raised pedal at key release and a
    # delay of more than 20 ms (3840 ticks at the fixed 192 kHz internal rate).
    # Both controls use the same speed at a mid-scale note off.
    a = 'if target != k.env {'
    assert s.count(a)==1
    s = s.replace(a, a+'''
                        let by_pedal = p.tick > b.off_at + 3840 && b.raised;
                        let factor = |bit:u8| if by_pedal && self.trial & bit != 0 {1.} else {b.release};''')
    s = s.replace('release: f64,','release: f64,\n    off_at: u64,\n    raised: bool,')
    a = 'self.banks[usize::from(key - 21)].release = 0.5'
    assert s.count(a)==1
    s = s.replace(a,'''self.banks[usize::from(key - 21)].off_at = self.piano.tick;
            self.banks[usize::from(key - 21)].raised = self.piano.pedal >= 0.90;
            '''+a)
    assert s.count('dt * b.release *') == 1
    assert s.count('b.release as f32')==3
    s = s.replace('dt * b.release *','dt * factor(1) *')
    s = s.replace('0.00019 * b.release as f32','0.00019 * factor(2) as f32')
    s = s.replace('b.release as f32','factor(4) as f32')
    code.write_text(s,encoding='utf8')
    h = (src.parent/'pedal4/brake.rs').read_text(encoding='utf8')
    h = h.replace('p.debug_mask','p.trial').replace('p.string_response(true);','p.bridge_response(true);')
    h = h.replace('p.score_release(k,64)','p.score_release(k,0)')
    (root/'examples/closing.rs').write_text(h,encoding='utf8')
    subprocess.run(['cargo','build','--offline','--release','--example','closing','--features','live'],check=True,cwd=root)
    return root/'target/release/examples'/('closing.exe' if sys.platform=='win32' else 'closing')

def chord(keys, speed, pedal):
    lines = [f'0 176 64 {127 if pedal else 0}']
    lines += [f'4800 144 {k} 76' for k in keys]
    lines += [f'28800 128 {k} {speed}' for k in keys]
    if pedal:
        lines += [f'{38400+i*480} 176 64 {round(127*(10-i)/10)}' for i in range(11)]
    lines.append('81600 0 0 0')
    return '\n'.join(lines).encode()

def render(exe, mask, seq):
    data=subprocess.check_output([exe,str(mask)],input=seq)
    y=np.frombuffer(data,dtype='<f4').reshape(-1,2)[576:].astype(float)
    assert np.isfinite(y).all()
    return y

def db(y,t):
    return 10*np.log10(np.mean(y[round(t*48000):round(t*48000)+2400]**2)+1e-30)

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('out',type=Path)
    parser.add_argument('--events',type=Path)
    parser.add_argument('--times',nargs=2,type=float)
    args=parser.parse_args()
    if args.events and not args.times:
        parser.error('--events requires --times START END')
    out=args.out.resolve()
    out.mkdir(parents=True)
    exe=prepare(out)
    with (out/'closing.csv').open('w',newline='') as f:
        w=csv.writer(f)
        w.writerow(['case','speed','mask','start_dB','end_dB','change_dB','max_abs_diff'])
        def measure(label,speed,seq,t,u,masks):
            for mask in masks:
                y=render(exe,mask,seq)
                if mask==0:
                    ref=y
                if not np.isfinite(y).all() or len(y) < round(u*48000)+2400:
                    raise ValueError('Missing or invalid frames in analysis window')
                if (label.endswith('-0') or speed==64) and not np.array_equal(ref,y):
                    raise ValueError('Unexpected effect in control')
                w.writerow([label,speed,mask,db(y,t),db(y,u),db(y,u)-db(y,t),abs(y-ref).max()])
                f.flush()
        if args.events:
            measure('local','original',args.events.read_bytes(),*args.times,range(8))
        for k in [36,55,68]:
            for speed in (0,64,127):
                for pedal in (False,True):
                    measure(f'{k}-{int(pedal)}',speed,chord([k,k+4,k+7],speed,pedal),
                            .72 if pedal else .51,1.15 if pedal else .85,
                            range(8) if pedal else [0,7])
if __name__=='__main__':
    main()
