"""Offline Grand 1850. Use 48 kHz to reproduce the pressure measurements.
python energy.py EXE NEW_PARENT [KEY] [76|Repeat|Scatter|Touch|Chord|Lift|Open|R197|R251|R311] [48000] [--strain] [--rigidity]
"""
from pathlib import Path
import sys
from study import MODEL, run

BODY = MODEL + '+flat=0.86+bend=380+tilt=220+knee=1140+resQ=1.65+curveLoss=0.003+case=2.3+caseLoss=0.60'


def compare(exe, parent, key=68, sequence='76', rate=48000, strain=False, rigidity=False):
    root = Path(parent)
    root.mkdir(exist_ok=False)
    variants = [('1839', MODEL), ('1850', BODY)]
    if strain:
        variants.append(('1851', BODY + '+strain=1'))
    if rigidity:
        variants.append(('1852', BODY + '+rigidity=0.02'))
    for name, model in variants:
        run(exe, root / name, key, sequence, rate, model + '+ledger')


if __name__ == '__main__':
    compare(sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv)>3 else 68,
            sys.argv[4] if len(sys.argv)>4 else '76',
            int(sys.argv[5]) if len(sys.argv)>5 else 48000, strain="--strain" in sys.argv[6:],
            rigidity="--rigidity" in sys.argv[6:])
