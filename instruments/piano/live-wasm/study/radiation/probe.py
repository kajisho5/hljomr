"""Build an instrumented copy of v27, never edit or ship the original."""
from pathlib import Path
import subprocess
import sys
import os

root = Path(sys.argv[1]).resolve() / "instrumented"
root.mkdir()
data = subprocess.check_output(["git","-C",Path(__file__).resolve().parents[5],"archive","e4e9099","instruments/piano"])
subprocess.run(["tar","xf","-","-C",root],input=data,check=True)
base = root/"instruments/piano"
live = base/"physics/src/live.rs"
src = live.read_text()
for old,new in [
    ("pub struct Live {","pub struct Live { pub omit:u32,"),
    ("concert: Default::default(),","concert: Default::default(), omit:0,"),
    ("let mut direct = b.radiation * v + bridge_sound;","""let mut direct = b.radiation * v + if self.omit==1 {0.} else {bridge_sound};"""),
    ("b.second * (b.delta", "(if self.omit==2 {0.} else {b.second}) * (b.delta"),
    ("b.side = side;", "if self.omit==3 {side.mute_duplex();} b.side = side;"),
    ("b.course.wire(profile, k.midi);","b.course.wire(profile, k.midi); b.course.mute(self.omit);"),
    ("if study & BODY != 0 {\n            y[2]", "if study & BODY != 0 && self.omit!=6 {\n            y[2]"),
    ("self.wood.sample(self.concert, crown_load, rail);","self.wood.sample(self.concert, crown_load, rail) * if self.omit==7 {0.} else {1.};"),
    ("if self.experiment & 8 != 0 {","if self.experiment & 8 != 0 && self.omit!=7 {"),
    ("if mask & 1 != 0 && k.midi < 54", "if self.omit!=8 && mask & 1 != 0 && k.midi < 54"),
    ("self.finish(y, t);","if self.omit!=9 { self.finish(y, t); }"),
]:
    assert old in src, old
    src=src.replace(old,new)
live.write_text(src)
for file,extra in [
    ("scale.rs","impl Satellites {pub fn mute_duplex(&mut self){for i in 2..4{self.hit[i]=0.;self.load[i]=0.;}}}"),
    ("horizon.rs","impl Course {pub fn mute(&mut self,n:u32){if n==4{self.gain[3]=0.;}if n==5{self.gain[0]=0.;self.gain[1]=0.;}}}"),
]:
    with (live.parent/"live"/file).open("a") as f: print(extra,file=f)
with (base/"live-wasm/src/lib.rs").open("a") as f:
    print('''#[no_mangle]
pub extern "C" fn radiation(i:u32)->bool{
VOICE.with_borrow_mut(|s|{let v=&mut s.as_mut().unwrap().live;
v.omit=i;v.set_environment(20.,50.,0.,440).is_ok()})}''',file=f)
subprocess.run(["cargo","build","--locked","--release","--target","wasm32-unknown-unknown"],
               cwd=base/"live-wasm",env=dict(os.environ,RUSTFLAGS="-Ctarget-feature=+simd128"),check=True)
