#!/usr/bin/env python3
"""instruments/*/keisan.rs から、楽器ごとの VOLUND プラグインの土台を作る。

使い方：python3 shared/keisan/plugins.py [出力フォルダ] [楽器 …]
出力フォルダは既定で plugins/keisan（Git の対象外）。同じ設定からは、いつも同じ内容になる。
"""
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORDS = {
    "pluck": "弦を弾いて", "strike": "打って", "cycle": "弓・息・ふいごで", "koto": "弦を弾いて",
}

# 画面の図を動かすために、窓へ送るもの（shared/keisan/window）
SEEN = '''
[[readout]]
id   = "sound"
name = "Sound"
kind = "output"

[[readout]]
id   = "played"
name = "Played"
kind = "value"
min  = 0
max  = 2097152
'''

def knob(name, title, text, low, high, start):
    return (f'\n[[param]]\nid      = "{name}"\nname    = "{title}"\nhelp    = "{text}"\n'
            f'unit    = "%"\nmin     = {low:.1f}\nmax     = {high:.1f}\ndefault = {start:.1f}\n')

def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    if not path.is_file() or path.read_text(encoding="utf-8") != text:
        path.write_text(text, encoding="utf-8")

def link(path, start):
    """start から見た path。Cargo.toml と Rust の文字列に書くので、Windows でも区切りは /"""
    return Path(os.path.relpath(path, start)).as_posix()

def usual(text):
    """ふつうに弾くときに揺らす楽器か。揺れの指定がなければ、もとにした種類の値を見る"""
    find = lambda s: re.search(r"\bvibrato: \(([\d.]+), ([\d.]+), ([\d.]+)\)", s)
    if "..cycle(" not in text:
        return True
    own = find(text)
    if not own:
        family = (Path(__file__).parent / "src/family.rs").read_text(encoding="utf-8")
        name = re.search(r"\b(BOW|JET|CONE|TUBE|LIP|TONGUE)\b", text)[1]
        own = find(family[family.index(f"pub const {name}: Cycle"):])
    return float(own[2]) != 0 or float(own[3]) != 0

def make(folder, out):
    source = ROOT / "instruments" / folder / "keisan.rs"
    text = source.read_text(encoding="utf-8")
    name = re.search(r'name: "(.+?)"', text)[1]
    kind = re.search(r"\.\.(pluck|strike|cycle|koto)\(", text)[1]
    held = kind == "cycle"
    extra, title, note = (
        ("vibrato", "Vibrato", "音の高さのゆれの深さ。0 でゆれなくなる。モジュレーションホイールでも足せる") if held else
        ("ring", "Ring", "余韻の長さ。下げると早く止まり、上げると長く残る")
    )
    here = out / folder
    up = lambda path: link(ROOT / path, here)
    write(here / "volund.toml", f'''[plugin]
id       = "com.kajisho5.keisan-{folder}"
name     = "{name}"
version  = "0.1.0"
summary  = "録音を使わず、{WORDS[kind]}鳴る仕組みの計算だけで鳴らす {name.removeprefix("Keisan ")}"
features = ["synthesizer"]

[maker]
name = "kajisho5"
code = "Kjsh"

[formats]
build = ["clap", "vst3", "au"]

[audio]
layouts = ["stereo"]

[frame]
output = true
''' + knob("touch", "Touch", "強弱の付き方。下げると軽く弾いても強い音が出て、上げると弱い音を出しやすい", -100, 100, 0)
      + knob(extra, title, note, 0 if held else 10, 200, 100 if usual(text) else 0)
      + knob("room", "Room", "部屋の響きの量。0 で楽器だけの音になる", 0, 200, 60)
      + SEEN)
    write(here / "Cargo.toml", f'''[package]
name = "keisan-{folder}"
edition = "2024"
license = "Apache-2.0"
publish = false

[lib]
crate-type = ["cdylib"]

[dependencies]
keisan-engine = {{ path = "{up("shared/keisan")}" }}
keisan-window = {{ path = "{up("shared/keisan/window")}" }}
volund = {{ path = "{up("instruments/piano/private-core")}" }}

[profile.release]
codegen-units = 1
strip = "symbols"

[workspace]
''')
    code = (Path(__file__).parent / "plugin.rs").read_text(encoding="utf-8")
    write(here / "src/lib.rs", code
          .replace("SETTING", link(source, here / "src"))
          .replace("PICTURE", link(Path(__file__).parent / f"window/pictures/{folder}.svg", here / "src"))
          .replace("EXTRA", extra))

if __name__ == "__main__":
    out = Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "plugins/keisan").resolve()
    names = sys.argv[2:] or sorted(p.parent.name for p in (ROOT / "instruments").glob("*/keisan.rs"))
    for name in names:
        make(name, out)
    print(f"{len(names)} 種類を {out} に書きました")
