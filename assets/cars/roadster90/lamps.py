"""The roadster90's lamps: round headlamps that rise out of the hood after dark, clear parking lamps
with the signal beside them at the bumper's corners, and an oval lamp a side on the tail: red with
a round brake lens in it, an amber signal and a clear reversing lamp. Each group the game lights is
its own node: lights_head, lights_tail, lights_brake, lights_turn_left/right.
"""
from mathutils import Vector

from kit import lamps
from kit.common import mirror_x, on_surface, rounded_rect, surface_frame
from shape import superellipse as oval

# The headlamps' lids on the hood: middle in plan, size, corner, and the hinge (y, z) behind them.
LID = (0.555, 1.632, 0.265, 0.270, 0.045)
HINGE = (1.497, 0.655)


def clip(outline, lo, hi):
    """The part of a convex outline with lo <= a <= hi."""
    def cut(pts, keep, at):
        out = []
        for i, p in enumerate(pts):
            q = pts[(i + 1) % len(pts)]
            if keep(p):
                out.append(p)
            if keep(p) != keep(q):
                t = (at - p[0]) / (q[0] - p[0])
                out.append((at, p[1] + t * (q[1] - p[1])))
        return out
    return cut(cut(outline, lambda p: p[0] >= lo, lo), lambda p: p[0] <= hi, hi)


def lid(more):
    x, y, w, h, r = LID
    return [(x + a, y + b) for a, b in rounded_rect(w + 2 * more, h + 2 * more, r + more, 4)]


def ribbed(ref, M, frame, size, lo, hi, role, sunk, pitch=0.011, but=None):
    """The part of an oval lens between lo and hi along it, with upright ribs, none within `but`."""
    lens = on_surface(ref, clip(oval(*size), lo, hi), frame, "lens", M[lamps.LENSES[role]], -sunk)
    w, h = size
    spans = []
    a = lo + pitch / 2 if lo > -w / 2 else -w / 2 + pitch
    while a < min(hi, w / 2 - 0.006):
        half = h / 2 * max(0.0, 1 - abs(2 * a / w) ** 2.6) ** (1 / 2.6) - 0.004
        if half > 0.006 and not (but and but[0] < a < but[1]):
            spans.append((a, -half, half))
        a += pitch
    ribs = lamps.ribs(ref, frame, spans, sunk - 0.0015, 0.0016, M["riser" if role != "reverse" else "housing"])
    return {role: [lens], "unit": [ribs]}


def wall(ref, M, frame, a, half, sunk):
    """What parts two chambers of a lamp, seen as its dark upper edge."""
    return dict(unit=[lamps.ribs(ref, frame, [(a, -half, half)], sunk, 0.004, M["housing"])])


def corner(shell, ref, M):
    """The parking lamp at the bumper's corner, clear, with the amber signal at its inner end."""
    # u runs towards the centre line here.
    frame = surface_frame(ref, (1.05, 3.0, 0.468), (-0.40, -1, -0.02))
    lamps.cut([shell], lamps.pocket(ref, oval(0.212, 0.072), frame, 0.036), M["housing"])
    bright = on_surface(ref, clip(oval(0.204, 0.064), -1, 0.040), frame, "bright", M["reflector"], -0.026)
    bulb = lamps.place(lamps.reflector(0.0245, M), *lamps.sunk(ref, frame, -0.028, 0.0, 0.0245, (0, 1, 0), lean=0.6))
    marker = on_surface(ref, rounded_rect(0.075, 0.026, 0.011), surface_frame(ref, (2.0, 1.63, 0.37), (-1, 0, 0)),
                        "marker", M["turn"], 0.0015)
    return lamps.merge(lamps.cover(ref, oval(0.207, 0.067), frame, M), dict(unit=[bright], turn=[marker]), bulb,
                       ribbed(ref, M, frame, (0.204, 0.064), 0.044, 1, "turn", 0.014), wall(ref, M, frame, 0.042, 0.028, 0.004))


def tail(shell, ref, M):
    frame = surface_frame(ref, (0.54, -3.0, 0.715), (0, 1, 0))
    size = (0.362, 0.127)
    lamps.cut([shell], lamps.pocket(ref, oval(0.371, 0.136), frame, 0.045), M["housing"])
    brake = lamps.place(lamps.stud(0.039, M), *lamps.sunk(ref, frame, 0.095, 0.0, 0.039, (0, -1, 0), lean=1.0, margin=0.009))
    back = lamps.place(lamps.reflector(0.034, M, "reverse"), *lamps.sunk(ref, frame, -0.127, 0.0, 0.034, (0, -1, 0), lean=0.8))
    bright = on_surface(ref, clip(oval(*size), -1, -0.086), frame, "bright", M["reflector"], -0.034)
    side = on_surface(ref, rounded_rect(0.07, 0.024, 0.01), surface_frame(ref, (2.0, -1.70, 0.40), (-1, 0, 0)), "side",
                      M["reflex"], 0.0015)
    return lamps.merge(lamps.cover(ref, oval(0.366, 0.131), frame, M), dict(unit=[bright, side]), brake, back,
                       ribbed(ref, M, frame, size, 0.002, 1, "tail", 0.017, but=(0.050, 0.140)),
                       ribbed(ref, M, frame, size, -0.082, -0.002, "turn", 0.017),
                       wall(ref, M, frame, 0.0, 0.060, 0.004), wall(ref, M, frame, -0.084, 0.058, 0.004))


def build(shell, ref, M):
    """(the lamps' nodes by name, their units, their covers, what the pop-ups leave on the hood)"""
    stop = lamps.strip([shell], ref, 0.19, 0.022, 0.008, surface_frame(ref, (0, -3.0, 1.45), (0, 1.0, -0.62)), "brake", M,
                       both=False)
    right, well = lamps.popup(ref, lid, HINGE, 0.078, M)
    left = mirror_x(right, "popup_left")
    left.location = right.location * Vector((-1, 1, 1))
    left["open_deg"] = right["open_deg"]
    return *lamps.finish(lamps.merge(corner(shell, ref, M), tail(shell, ref, M)), stop), [well, mirror_x(well, "well_l")]
