"""EXP-PNO-1793. Offline state ablation against Bridge 739fdd2.
python probe.py PATH_TO_BRIDGE_PHYSICS NEW_SCRATCH NEW_OUTPUT
A private copy gets Clone and diagnostics. No DAW or external inputs.
"""
import sys,shutil,subprocess,re,os
from pathlib import Path
def prepare(base,tmp):
    if tmp.is_relative_to(base):
        raise ValueError("Scratch must be outside the physics source tree")
    src=tmp/'physics'
    shutil.copytree(base,src,ignore=shutil.ignore_patterns('target','.git'))
    for fn in (src/'src').rglob('*.rs'):
        s=fn.read_text(encoding='utf8')
        # All state is owned. Generate deep-copy support for offline branching.
        def extend(m):
            return m.group(0) if 'Clone' in m.group(1) else m.group(1)+'#[derive(Clone)]\n'+m.group(2)
        s=re.sub(r'(?m)^((?:#\[.*\]\n)*)((?:pub(?:\(\w+\))? )?(?:struct|enum) \w+)',extend,s)
        fn.write_text(s,encoding='utf8')
    live=src/'src/live.rs'
    s=live.read_text(encoding='utf8')
    def change(a,b):
        nonlocal s
        assert s.count(a)==1,a
        s=s.replace(a,b)
    change('    last_gap: f64,','''    last_gap: f64,
    skip_predictor: bool,
    monitor_force: f64,
    monitor_relative: f64,
    monitor_work: f64,
    monitor_peak: f64,
    monitor_count: u32,
    monitor_reaction: f32,
    monitor_bridge: f32,
    monitor_position: f32,
    monitor_direct: f32,''')
    change('        self.last_gap = gap;', '''        if active {
            let relative = (gap-self.last_gap)/h;
            self.monitor_work += force*(gap-self.last_gap);
            self.monitor_relative = relative;
            self.monitor_force = force;
            self.monitor_peak = self.monitor_peak.max(force);
            self.monitor_count += u32::from(force>0.);
        }
        self.last_gap = gap;''')
    change('            self.last_gap = 0.;','''            self.last_gap = 0.;
            self.monitor_force = 0.;
            self.monitor_relative = 0.;
            self.monitor_peak = 0.;
            self.monitor_work = 0.;
            self.monitor_count = 0;''')
    change('                loads[port] += reaction;','''                b.monitor_reaction = reaction;
                b.monitor_position = xb;
                loads[port] += reaction;''')
    change('                let mut direct = b.radiation * v + bridge_sound;', '''                b.monitor_bridge=bridge_sound;
                let mut direct = b.radiation * v + bridge_sound;''')
    change('                if study & FIELD != 0 {','''                b.monitor_direct=direct;
                if study & FIELD != 0 {''')
    change("if f.on(100) && !(", "if !b.skip_predictor && f.on(100) && !(")
    live.write_text(s+'\npub mod state5;\n',encoding='utf8')
    shutil.copyfile(Path(__file__).with_name('probe.rs'),src/'src/live/state5.rs')
    (src/'examples/strike_state.rs').write_text('fn main(){nocturne_physics::live::state5::run();}\n')
    subprocess.run(['cargo','build','--locked','--offline','--example','strike_state','--release','--features','live,path-probe'],cwd=src,check=True)
    return src/'target/release/examples'/('strike_state.exe' if os.name=='nt' else 'strike_state')

if __name__=='__main__':
    base,tmp,out=[Path(x).resolve() for x in sys.argv[1:]]
    tmp.mkdir(parents=True)
    program=prepare(base,tmp)
    out.mkdir(parents=True)
    subprocess.run([program,str(tmp),str(out)],check=True)
    from runpy import run_path
    run_path(str(Path(__file__).with_name("summarize_state.py")))["analyze"](tmp,out)
