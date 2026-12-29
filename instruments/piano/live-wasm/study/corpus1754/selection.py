"""Select long performances and any unresolved failures for continuous rendering."""


def flags(scan, focus):
    reasons = []
    if float(scan["frames"]) > 1802.5 * 48000:
        reasons.append("over30")
    if any(int(scan[k]) for k in ("overlap", "fast", "orphan")):
        reasons.append("sequence")
    if int(focus["lost"]) or int(focus["early"]) != int(focus["old_lost"]):
        reasons.append("release")
    if float(focus["peak"]) >= 0.25 or float(focus["rms"]) <= 0:
        reasons.append("level")
    if int(scan["short"]) and not int(focus["early"]):
        reasons.append("coverage")
    return reasons
