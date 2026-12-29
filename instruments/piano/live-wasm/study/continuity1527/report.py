"""Regenerate the Rust coefficients and check the two sides of the seam."""

import csv
from statistics import mean

import fit
from fit import anchors, data, held, root, target


def main():
    fit.main()
    old, new = data(root / "response.csv"), data(root / "after.csv")
    expected = {(k, v, 1) for k in (79, 80, 81) for v in (*anchors, *held)}
    assert new.keys() == expected
    assert old.keys() == expected | {(80, v, g) for g in fit.levels for v in anchors}
    records = []
    for label, rows in [("1524", old), ("1527", new)]:
        for group, vs in [("fit", anchors), ("held", held)]:
            for band, name in enumerate(("h2", "high", "rms")):
                residual = []
                for v in vs:
                    a, b, c = [rows[n, v, 1][band] for n in (79, 80, 81)]
                    gap = b - target(rows, 80, v, band)
                    records.append(
                        [
                            label,
                            group,
                            v,
                            name,
                            *[round(x, 5) for x in (a, b, c, b - a, c - b, gap)],
                        ]
                    )
                    residual.append(abs(gap))
                print(label, group, name, round(mean(residual), 4))
    for v in (*anchors, *held):
        for band in (0, 1):

            def distance(rows, v=v, band=band):
                return abs(rows[80, v, 1][band] - target(rows, 80, v, band))

            assert distance(new) < distance(old), (v, band)
    with (root / "comparison.csv").open("w") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(
            [
                "model",
                "group",
                "v",
                "metric",
                "G5",
                "Gsharp5",
                "A5",
                "left_step",
                "right_step",
                "residual",
            ]
        )
        w.writerows(records)


if __name__ == "__main__":
    main()
