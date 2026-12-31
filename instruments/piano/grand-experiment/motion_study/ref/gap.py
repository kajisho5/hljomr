from capture import *
from restrike import dump

if __name__ == "__main__":
    rows = []
    for k in [67, 68]:
        for g in [232, 233, 234, 250, 251, 252]:
            rows.append(capture(f"{k}-R{g}", k, [150 + i * g for i in range(9)]))
    dump(w / "gaps.csv", rows)
