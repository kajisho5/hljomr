"""Compile in an isolated directory using a private copy of chamber-reference."""
import pathlib, subprocess, sys

def build(path):
    base=pathlib.Path(__file__).resolve().parent
    src=(base.parent/'src/lib.rs').read_text(encoding='utf8')
    assert src.count('pub mod trace;')==1
    path.mkdir(parents=True,exist_ok=True)
    code=src.replace('pub mod trace;','')+'\n'+(base/'bridge.rs').read_text(encoding='utf8')+'\n'+(base/'driver.rs').read_text(encoding='utf8')
    (path/'model.rs').write_text(code,encoding='utf8')
    exe=path/('bridge.exe' if sys.platform=='win32' else 'bridge')
    subprocess.run(['rustc','-O','--edition=2024',path/'model.rs','-o',exe],check=True)
    return exe

if __name__=='__main__':
    print(build(pathlib.Path(sys.argv[1]).resolve()))
