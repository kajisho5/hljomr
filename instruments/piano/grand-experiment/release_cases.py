"""Offline synthetic diagnostic conditions, all times in ms."""

fit = [(67, 233), (68, 251)]
validation = [(64, 250), (70, 233)]


def cases():
    for k, g in fit + validation:
        for h in [120, 48, g - 68, g - 36, g - 20, g - 8]:
            yield (k, g, h, h, 127)
    for k, g in fit:
        for a, b in [(120, g - 20), (g - 20, 120), (120, g - 8), (g - 8, 120)]:
            yield (k, g, a, b, 127)
        for pedal in (0, 64):
            for h in [120, g - 20]:
                yield (k, g, h, h, pedal)
    for g in [232, 234]:
        for h in [120, g - 20]:
            yield (67, g, h, h, 127)


def challenge():
    # New combinations held apart from mechanism selection.
    for key in (60, 66, 67, 68):
        for gap, gate, cc, vel in (
            (107, 87, 127, 76),
            (159, 91, 64, 76),
            (197, 153, 0, 115),
            (311, 191, 127, 38),
        ):
            yield (key, gap, gate, gate, cc, vel)


def label(k, g, a, b, p, *tail):
    if len(tail) == 2:
        vel, n = tail
        return f"K{k}-R{g}-A{a}-B{b}-P{p}-V{vel}-N{n}"
    (n,) = tail
    return f"K{k}-R{g}-A{a}-B{b}-P{p}-N{n}"


def durations(a, b):
    return [a, b] + [b] * 7


def trials():
    for c in cases():
        for n in [2, 9]:
            yield (*c, n)
