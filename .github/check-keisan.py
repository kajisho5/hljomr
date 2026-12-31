"""計算だけで鳴る100種類のプラグインを、動かしているOSで作って確かめる。

python .github/check-keisan.py build 0/4 出力   4つに分けた0番目を作り、検査し、別のホストで鳴らす
python .github/check-keisan.py play 楽器 フォルダ  そのフォルダで作った1つを鳴らす（build から1つずつ呼ぶ）
python .github/check-keisan.py open 楽器 出力    1つの画面をホストで開いて撮り、つまみを引く

合格した楽器は、関係するファイルの中身が変わらない限り、次からは作らずに前の結果を使う（.passed）。
EVERYTHING=true なら全部を作り直す。
"""
import csv
import hashlib
import json
import os
import platform
import shutil
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from queue import Queue

ROOT = Path(__file__).resolve().parents[1]
KEPT = ROOT / ".passed"
MAC = sys.platform == "darwin"
SHOWN = ("accordion", "alto-saxophone", "bass-drum", "piano")  # 画面を開く4種類
FIELDS = ["instrument", "clap_bytes", "vst3_bytes", "au_bytes", "volund", "au_check",
          "host_peak", "published_peak", "difference_db", "same_after_reset", "problem"]


def table(path):
    with open(ROOT / path, encoding="utf-8") as f:
        return {row["instrument"]: row for row in csv.DictReader(f)}


def folder(name):
    return ROOT / ("instruments/piano/keisan-grand" if name == "piano" else f"plugins/keisan/{name}")


def plugin(place, kind):
    return next(p for p in (place / "build").glob("*." + kind))


def hosted(place):
    """別のホストに渡すVST3。Windowsでは、pedalboardの土台（JUCE）がフォルダを開かず、中の本体を開く"""
    path = plugin(place, "vst3")
    return str(next(path.glob("Contents/*-win/*.vst3")) if sys.platform == "win32" and path.is_dir() else path)


def key(name):
    """その楽器の結果を決めるもの：OS と、Git が知っている関係ファイルの中身"""
    about = ["shared/keisan", "instruments/piano/private-core", "docs/disclosure/I-079/builds.csv",
             "docs/disclosure/I-077/instruments.csv", ".github/check-keisan.py", ".github/workflows/keisan-plugins.yml",
             "instruments/piano/keisan-grand" if name == "piano" else f"instruments/{name}/keisan.rs"]
    files = run("git", "ls-files", "-s", "--", *about)
    return hashlib.sha256(json.dumps([name, platform.system(), platform.machine(), files]).encode()).hexdigest()


def size(path):
    """読み込まれる本体の大きさ。フォルダの形なら、いちばん大きいファイル"""
    return path.stat().st_size if path.is_file() else max(p.stat().st_size for p in path.rglob("*") if p.is_file())


def run(*args, cwd=ROOT, limit=600):
    done = subprocess.run(args, cwd=cwd, timeout=limit, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    text = done.stdout.decode("utf-8", "replace")
    if done.returncode:
        raise RuntimeError(f"{' '.join(map(str, args))}\n{text[-3000:]}")
    return text


def temper(place, *args):
    run("volund", "temper", *args, cwd=place)
    return json.loads((place / "build/temper/report.json").read_text(encoding="utf-8"))["summary"]


def borrow(name, bench):
    """楽器の土台を作業フォルダへ写す。同じフォルダで続けて作ると、全楽器に共通の部分のコンパイルが1回で済む"""
    if name == "piano":
        return folder(name)
    for old in [*bench.glob("*"), *bench.glob("build/*")]:
        if old != bench / "build" and old != bench / "build/cargo":
            shutil.rmtree(old) if old.is_dir() else old.unlink()
    # 日時は写さない。前のビルドより古い日時のファイルに替わると、VOLUND が共通の部分まで作り直す
    shutil.copytree(folder(name), bench, dirs_exist_ok=True, ignore=shutil.ignore_patterns("build"), copy_function=shutil.copyfile)
    return bench


def make(name, bench, published):
    row = {"instrument": name, "published_peak": published[name]["host_peak"]}
    kept = KEPT / key(name)
    # 画面を開く楽器は、開くプラグインが要るので毎回作る
    if os.environ.get("EVERYTHING") != "true" and name not in SHOWN and kept.is_file():
        return json.loads(kept.read_text(encoding="utf-8")), None
    try:
        place = borrow(name, bench)
        run("volund", "check", cwd=place)
        run("volund", "forge", cwd=place)
        row["clap_bytes"] = size(plugin(place, "clap"))
        row["vst3_bytes"] = size(plugin(place, "vst3"))
        row["volund"] = temper(place, "--quick")
        if MAC:
            row["au_bytes"] = size(plugin(place, "component"))
            for kind in ("clap", "vst3", "component"):
                main = next((plugin(place, kind) / "Contents/MacOS").iterdir())
                run("lipo", main, "-verify_arch", "x86_64", "arm64")
                # ビルドしたままではフォルダに署名がない。response.yml と同じ、配布用ではない仮の署名を付ける
                run("codesign", "--force", "--sign", "-", "--timestamp=none", plugin(place, kind))
                run("codesign", "--verify", "--strict", plugin(place, kind))
            row["au_check"] = temper(place, "--only", "F03")
            if "1 passed" not in row["au_check"]:
                raise RuntimeError("AUの検査が合格していない：" + row["au_check"])
        # 落ちても残りを続けられるように、別のプロセスで鳴らす
        row.update(json.loads(run(sys.executable, __file__, "play", name, place).splitlines()[-1]))
        if not row["same_after_reset"] or abs(row["difference_db"]) > 0.1:
            raise RuntimeError("別のホストで鳴らした音が、公開済みの値と違う")
        if name in SHOWN and place != folder(name):
            shutil.copytree(place / "build", folder(name) / "build", dirs_exist_ok=True, ignore=shutil.ignore_patterns("cargo"))
    except Exception as e:  # 1つの失敗で止めず、全部の結果を出してから不合格にする
        lines = str(e).splitlines()
        row["problem"] = next((x for x in lines if "error" in x.lower()), lines[0])[:200]
        return row, str(e)
    KEPT.mkdir(exist_ok=True)
    kept.write_text(json.dumps(row), encoding="utf-8")
    return row, None


def build(part, out):
    index, count = map(int, part.split("/"))
    names = sorted([p.parent.name for p in ROOT.glob("instruments/*/keisan.rs")] + ["piano"])
    if len(names) != 100:
        raise SystemExit(f"100種類のはずが {len(names)} 種類")
    run(sys.executable, "shared/keisan/plugins.py")
    published = table("docs/disclosure/I-079/builds.csv")
    failed, benches = [], Queue()
    for i in range(2):
        benches.put(ROOT / f"plugins/keisan/_{i}")

    def turn(name):
        bench = benches.get()
        try:
            return make(name, bench, published)
        finally:
            benches.put(bench)

    with open(out / f"builds-{index}.csv", "w", newline="", encoding="utf-8") as f, ThreadPoolExecutor(2) as pool:
        sheet = csv.DictWriter(f, FIELDS, lineterminator="\n")
        sheet.writeheader()
        for row, problem in pool.map(turn, names[index::count]):
            sheet.writerow(row)
            f.flush()
            print(",".join(str(row.get(k, "")) for k in FIELDS), flush=True)
            if problem:
                failed.append(row["instrument"])
                print(f"::error::{row['instrument']}: {problem}")
    if failed:
        raise SystemExit(f"不合格 {len(failed)}：{' '.join(failed)}")


def base(name):
    return 60 if name == "piano" else int(table("docs/disclosure/I-077/instruments.csv")[name]["base_key"])


def play(name, place):
    import numpy as np
    from mido import Message
    from pedalboard import load_plugin
    p = load_plugin(hosted(place))
    notes = [Message("note_on", note=base(name), velocity=100, time=0.1), Message("note_off", note=base(name), time=1.1)]
    a, b = (p(notes, duration=2.0, sample_rate=48000, num_channels=2, buffer_size=512, reset=True) for _ in range(2))
    if not np.isfinite(a).all():
        raise SystemExit("有限でない値が出た")
    peak = float(abs(a).max())
    known = float(table("docs/disclosure/I-079/builds.csv")[name]["host_peak"])
    print(json.dumps({"host_peak": round(peak, 4), "difference_db": round(float(20 * np.log10(max(peak, 1e-9) / known)), 3),
                      "same_after_reset": int(np.array_equal(a, b))}))


def spot(title):
    """窓の位置と大きさ（左、上、幅、高さ）。見つからなければ None"""
    if MAC:
        import Quartz
        for w in Quartz.CGWindowListCopyWindowInfo(Quartz.kCGWindowListOptionOnScreenOnly, Quartz.kCGNullWindowID):
            r = w["kCGWindowBounds"]
            if w["kCGWindowOwnerPID"] == os.getpid() and r["Width"] > 300:
                return r["X"], r["Y"], r["Width"], r["Height"]
        return None
    import ctypes
    from ctypes import wintypes
    user = ctypes.windll.user32
    user.FindWindowW.restype = wintypes.HWND
    found = user.FindWindowW(None, title)
    if not found:
        return None
    r = wintypes.RECT()
    user.GetWindowRect(wintypes.HWND(found), ctypes.byref(r))
    return r.left, r.top, r.right - r.left, r.bottom - r.top


def photo(path):
    if MAC:
        run("screencapture", "-x", path)
    else:
        from PIL import ImageGrab
        ImageGrab.grab().save(path)


def open_window(name, out):
    import pyautogui
    from PIL import Image, ImageChops
    from mido import Message
    from pedalboard import load_plugin
    pyautogui.FAILSAFE = False
    p = load_plugin(hosted(folder(name)))
    stop, close, result = threading.Event(), threading.Event(), {}
    sound = lambda notes, length: p(notes, duration=length, sample_rate=48000, num_channels=2, buffer_size=512, reset=False)

    def notes():
        start, n = time.time(), 0
        while not stop.is_set():
            kind = {0: "note_on", 16: "note_off"}.get(n % 20)
            sound([Message(kind, note=base(name), velocity=100, time=0)] if kind else [], 0.05)
            n += 1
            time.sleep(max(0, start + n * 0.05 - time.time()))

    def look():
        thread = None
        try:
            time.sleep(4)
            result["window"] = where = spot(p.name)
            photo(out / f"{name}-0.png")
            if not where:
                raise RuntimeError("窓が見つからない")
            thread = threading.Thread(target=notes)
            thread.start()
            time.sleep(1.3)
            photo(out / f"{name}-1.png")
            time.sleep(0.4)
            photo(out / f"{name}-2.png")
            x, y, _, height = where
            y += height - 400 + 338  # 窓の中身は高さ400。上は題名の帯
            before = float(p.room)
            pyautogui.moveTo(x + 600, y)
            pyautogui.mouseDown()
            for step in (620, 650, 690):
                pyautogui.moveTo(x + step, y, duration=0.15)
            time.sleep(0.3)
            pyautogui.mouseUp()
            time.sleep(0.5)
            result["room"] = before, float(p.room)
            photo(out / f"{name}-3.png")
        except Exception as e:
            result["error"] = repr(e)
        finally:
            stop.set()
            if thread:
                thread.join()
            close.set()

    threading.Thread(target=look).start()
    p.show_editor(close)
    if "error" not in result:
        shots = [Image.open(out / f"{name}-{i}.png").convert("RGB") for i in (0, 1, 2)]
        scale = shots[0].width / pyautogui.size()[0]
        x, y, w, h = result["window"]
        box = tuple(int(v * scale) for v in (x, y, x + w, y + h))
        cut = [s.crop(box) for s in shots]
        result["moving"] = [ImageChops.difference(cut[0], c).getbbox() for c in cut[1:]]
    print(json.dumps({"instrument": name, "system": platform.platform(), **result}, ensure_ascii=False))
    if "error" in result or not all(result["moving"]) or result["room"][0] == result["room"][1]:
        raise SystemExit(f"{name} の画面を確かめられなかった")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    at = Path(sys.argv[3]).resolve()
    at.mkdir(parents=True, exist_ok=True)
    {"build": build, "play": play, "open": open_window}[sys.argv[1]](sys.argv[2], at)
