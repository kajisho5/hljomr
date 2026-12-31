import sys
from pathlib import Path

import numpy as np
from release_capture import take, w
from release_cases import label


def compare(roots, c):
    for root in roots:
        a, b = [
            np.fromfile(Path(root) / (label(*c, n) + ".f32"), "<f4")
            .reshape(-1, 2)
            .astype(float)
            for n in [2, 9]
        ]
        z = abs(a - b)
        t = (150 + 2 * c[1]) * 48
        q = 10 * np.log10(np.mean(b[t : t + 1680] ** 2) / np.mean(a[t : t + 1680] ** 2))
        yield (
            Path(root).parent.name,
            (np.flatnonzero(z.max(axis=1))[0] - t) / 48,
            z[: t - 480].max(),
            q,
        )


if __name__ == "__main__":
    c = tuple(map(int, sys.argv[1:])) or (67, 233, 213, 213, 0)
    assert len(c) in [5, 6]
    assert not any(
        (w / (label(*c, n) + ext)).exists() for n in (2, 9) for ext in (".f32", ".mid")
    )
    configs = [take((*c, n))[1] for n in [2, 9]]
    assert configs[0] == configs[1]
    print(*compare([w], c))
