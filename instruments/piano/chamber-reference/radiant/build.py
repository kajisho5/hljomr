"""Use 1808's checked work-conjugate solver, exposing one extra measurement."""
from pathlib import Path
import subprocess,sys

def build(root):
    base=Path(__file__).resolve().parent
    lib=(base.parent/'src/lib.rs').read_text(encoding='utf8')
    rig=(base.parent/'restrike/bridge.rs').read_text(encoding='utf8')
    def splice(src,a,b):
        assert src.count(a)==1
        return src.replace(a,b)
    # Reuse only the work-conjugate integrator and bank bookkeeping.
    rig=rig[:rig.index('impl Rig {')]+'impl Rig {\n'+rig[rig.index('    fn compress'):]
    rig=splice(rig,'struct Rig {','struct Rig {\n    load: V, bed: f64, external: f64,')
    rig=splice(rig,'board + self.board_heat - self.transfer','board + self.board_heat - self.external - self.transfer')
    rig=splice(rig,'m.free();\n            inc(&mut q,','m.free(); m.dx += m.r * m.x * self.bed;\n            inc(&mut q,')
    rig=splice(rig,'y[0] += m.x * m.dx;', 'self.external += self.bed*m.x*m.dx; y[0] += m.x * m.dx;')
    parts=[splice(lib,'pub mod trace;',''),rig,
           (base/'radiant.rs').read_text(encoding='utf-8-sig')]
    code=splice('\n'.join(parts),'y.map(|x| x / self.dt)','self.load = reaction; y.map(|x| x / self.dt)')
    root.mkdir(exist_ok=True,parents=True)
    (root/'offline.rs').write_text(code,encoding='utf8')
    exe=root/('radiant.exe' if sys.platform=='win32' else 'radiant')
    subprocess.run(['rustc','--edition=2024','-O',root/'offline.rs','-o',exe],check=True)
    return exe

if __name__=='__main__':
    build(Path(sys.argv[1]).resolve())
