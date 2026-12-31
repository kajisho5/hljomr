"""プラグインの画面を別のホストで開いて撮り、図の動きとつまみを確かめる。check-keisan.py の open から呼ぶ。

ビルドの結果には関係しないので、合格済みの記録（.passed）の条件には入れない。
"""
import json
import os
import platform
import subprocess
import sys
import threading
import time

MAC = sys.platform == "darwin"


def spot():
    """このプロセスが開いた窓の位置と大きさ（左、上、幅、高さ）。題名はホストが決めるので、題名では探さない"""
    if MAC:
        import Quartz
        for w in Quartz.CGWindowListCopyWindowInfo(Quartz.kCGWindowListOptionOnScreenOnly, Quartz.kCGNullWindowID):
            r = w["kCGWindowBounds"]
            if w["kCGWindowOwnerPID"] == os.getpid() and r["Width"] > 300:
                return r["X"], r["Y"], r["Width"], r["Height"]
        return None
    import ctypes
    from ctypes import wintypes
    user, found = ctypes.windll.user32, []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def each(window, _):
        owner, r, corner = wintypes.DWORD(), wintypes.RECT(), wintypes.POINT(0, 0)
        user.GetWindowThreadProcessId(wintypes.HWND(window), ctypes.byref(owner))
        if owner.value == os.getpid() and user.IsWindowVisible(wintypes.HWND(window)):
            # 題名の帯と縁を除いた、中身の範囲
            user.GetClientRect(wintypes.HWND(window), ctypes.byref(r))
            user.ClientToScreen(wintypes.HWND(window), ctypes.byref(corner))
            if r.right > 300:
                found.append((corner.x, corner.y, r.right, r.bottom))
        return True

    user.EnumWindows(each, 0)
    return found[0] if found else None


def photo(path):
    if MAC:
        subprocess.run(["screencapture", "-x", str(path)], check=True)
    else:
        from PIL import ImageGrab
        ImageGrab.grab().save(path)


def open_window(name, plugin, note, out):
    import pyautogui
    from PIL import Image, ImageChops
    from mido import Message
    from pedalboard import load_plugin
    pyautogui.FAILSAFE = False
    p = load_plugin(plugin)
    stop, close, result = threading.Event(), threading.Event(), {}
    sound = lambda notes, length: p(notes, duration=length, sample_rate=48000, num_channels=2, buffer_size=512, reset=False)

    def notes():
        start, n = time.time(), 0
        while not stop.is_set():
            kind = {0: "note_on", 16: "note_off"}.get(n % 20)
            sound([Message(kind, note=note, velocity=100, time=0)] if kind else [], 0.05)
            n += 1
            time.sleep(max(0, start + n * 0.05 - time.time()))

    def look():
        thread = None
        try:
            time.sleep(4)
            result["window"] = where = spot()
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
