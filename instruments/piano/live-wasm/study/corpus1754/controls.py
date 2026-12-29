"""Exercise the offline player on one very short gate. No audio files."""

import subprocess
import sys


def measure(command):
    data = f"9600\n0 1 60 92\n125 {command}\n"
    r = subprocess.check_output([sys.argv[1]], text=True, input=data)
    return r.strip().split(",")


note_off = measure("0 60 64")
keys_up = measure("123 0 0")
assert keys_up[2:4] == ["1", "0"], keys_up
assert keys_up == note_off
assert float(keys_up[4]) > 0.001
