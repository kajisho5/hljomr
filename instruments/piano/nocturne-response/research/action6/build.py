"""Offline EXP-PNO-1805..07 instrumentation. Takes R4 physics and a fresh scratch folder."""
import sys, shutil, re, subprocess, hashlib
from pathlib import Path
here=Path(__file__).resolve().parent

def build(base,d,extended=False,duplex=False):
    assert not d.is_relative_to(base)
    assert hashlib.sha256((base/'src/live.rs').read_bytes().replace(b'\r\n',b'\n')).hexdigest() in (DUPLEX if duplex else R4)
    shutil.copytree(base,d,ignore=shutil.ignore_patterns('.git','target'))
    for f in (d/'src').rglob('*.rs'):
        def extend(m):
            return m[0] if 'Clone' in m[1] else m[1]+'#[derive(Clone)]\n'+m[2]
        s=re.sub(r'(?m)^((?:#\[.*\]\n)*)((?:pub(?:\(\w+\))? )?(?:struct|enum) \w+)',extend,f.read_text(encoding='utf8'))
        f.write_text(s,encoding='utf8')
    file=d/'src/live.rs'
    s=file.read_text(encoding='utf8')
    def patch(a,b):
        nonlocal s
        assert s.count(a)==1,a
        s=s.replace(a,b)
    patch('    last_gap: f64,','    sensor: audit::Sensor,\n    last_gap: f64,')
    patch('self.history = mask & 31;' if duplex else 'self.history = mask & 15;', 'self.history = mask;')
    if not duplex:patch('self.history & 1 == 0 && f.on(100)', '(self.history & 1 == 0) != (self.history & 16 != 0) && f.on(100)')
    patch('if f.on(69) {','if self.history & 64 == 0 && f.on(69) {')
    patch('s.hit *= 0.65 + 0.35 * ease(age(t) / 0.024);', '''if self.history & 64 == 0 {s.hit *= 0.65 + 0.35 * ease(age(t) / 0.024);}''')
    patch('                    b.last_hit = Some(tick);','''                    b.sensor.begin(self.history,b.last_hit.map(age),b.released.map(age),&mut s.hit);
                    if b.sensor.early {s.tick-=(0.002/dt).round() as u64;s.start-=0.002;}
                    b.last_hit = Some(tick);''')
    patch('let band = self.strikes[i].band[j];','''b.sensor.width = geometry.width*width*(1.+0.4*f64::from(self.wear));
                        let band = self.strikes[i].band[j];''')
    patch('- (s.hit * 0.001).min(0.00035);','''- (s.hit * 0.001).min(0.00035);
            if self.sensor.flight { k.pos=self.sensor.arrival; }''')
    patch('            let force = self.impact_force(','''            let diff=weight*(m.strike[0]*m.dx[0]+m.strike[1]*m.dx[1]);
            let vel=k.speed-weight*m.strike.iter().zip(m.v).map(|(w,v)|w*v).sum::<f64>();
            let dv=weight*(m.strike[0]*m.dv[0]+m.strike[1]*m.dv[1]);
            let (gap,skew)=self.sensor.faces(gap,diff,vel,dv);
            if self.sensor.early && (t-s.tick) as f64*h<0.002 { k.speed-=9.81*h; }
            let force = self.impact_force(''')
    patch('            if force == 0. {','''            self.sensor.sample(h,force,gap,skew);
            if force == 0. {''')
    patch('m.integrate(h, |m, i| {','''if skew!=0. {
                    // Add signed differential acceleration before implicit damping.
                    for n in 0..2 {m.dv[n]+=h*weight*m.strike[n]*force*skew*self.sensor.compliance/m.mass;}
                }
                m.integrate(h, |m, i| {''')
    patch('            self.rebound = k.speed;','''            self.sensor.end=(k.pos,k.speed,elapsed);
            self.rebound = k.speed;''')
    patch('                loads[port] += reaction;','''                b.sensor.reaction=reaction;
                b.sensor.xb=xb;
                loads[port] += reaction;''')
    patch('                if f.group(0) {','''                b.sensor.direct=direct;
                if f.group(0) {''')
    if extended:
        patch('if elapsed >= 0.012 || clear {','if elapsed >= (if self.sensor.early {0.014} else {0.012}) || clear {')
    file.write_text(s+'\npub mod audit;\n',encoding='utf8')
    # The state5 helper is source material. No import, old driver, or write to old output folders.
    old=(here.parent/'state5/probe.rs').read_text(encoding='utf8')
    util=old[old.index('fn stereo('):old.index('fn trace(')].replace('b.skip_predictor = true;', 'unreachable!();')
    util=util.replace('"felt" => {','''"fourth" => b.fourth=[0.;2],
        "felt" => {
            b.felt_last=None;b.felt_work=0.;''')
    probe=(here/'audit.rs').read_text(encoding='utf8')
    (d/'src/live/audit.rs').write_text(probe+'\n'+util,encoding='utf8')
    (d/'examples/action6.rs').write_text('fn main(){nocturne_physics::live::audit::run();}\n')
    subprocess.run(['cargo','build','--release','--offline','--locked','--example','action6','--features','live,path-probe'],cwd=d,check=True)

DUPLEX={"fd5f3d7d889f10906f5dc3a90a703d1c82537f7422698156bd5bdcbba437ced0"}
R4={'e2fda73c535a1b394333d1435c2a0230fecd021b1721a5da27261c3148003cf3'}
if __name__=='__main__':
    build(*(Path(x).resolve() for x in sys.argv[1:3]),extended=sys.argv[3:]==['--extended'],duplex=sys.argv[3:]==['--duplex'])
