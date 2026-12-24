"""The gt99's lamps: a reflector, a projector and a small parking lamp in each headlamp's wedge, two
round lamps a side on the tail, and signals, a reversing lamp and a reflector let into the bumpers.
Each group the game lights is its own node: lights_head, lights_tail, lights_brake,
lights_turn_left/right.
"""
from mathutils import Vector

from kit import lamps
from kit.common import patch, prism, rounded_rect, surface_frame
from trim import rounded_poly

AHEAD, BACK = (0, 1, 0), (0, -1, 0)
# Outlines on the nose are drawn as (x, z), seen square on.
NOSE = (Vector((0, 2.2, 0)), Vector(AHEAD), Vector((1, 0, 0)), Vector((0, 0, 1)))

# The right headlamp seen from ahead: a wedge, tall at the corner and narrowing to a point
# beside the grille.
HEADLAMP = [(0.37, 0.722), (0.760, 0.664), (0.792, 0.684), (0.796, 0.748), (0.775, 0.771), (0.350, 0.779),
            (0.322, 0.768)]
EYES = ((0.652, 0.7275, 0.0425, lamps.reflector), (0.538, 0.7385, 0.0345, lamps.projector),
        (0.446, 0.7475, 0.0190, lamps.reflector))
# Two round lamps a side: the outer one tail and brake, the inner one tail and turn.
TAILS = ((0.625, 0.84, 0.084, "brake"), (0.44, 0.84, 0.072, "turn"))


def head(shell, ref, M):
    def outline(more):
        cx, cz = 0.575, 0.725
        return rounded_poly([(cx + (x - cx) * (1 + more / 0.24), cz + (z - cz) * (1 + more / 0.055)) for x, z in HEADLAMP], 0.017)
    return lamps.cluster([shell], ref, outline, NOSE, EYES, AHEAD, M, deep=0.07)


def signals(shell, ref, M):
    """In the bumper, and a small repeater on the fender."""
    p, n, u, v = surface_frame(ref, (2.0, 1.86, 0.60), (-1, 0, 0))
    side = patch(ref, prism(rounded_rect(0.05, 0.022, 0.009, 2), p, u, v, n, 0.1), "repeater", M["turn"], 0.0012)
    frame = surface_frame(ref, (0.692, 3.0, 0.552), (0, -1, 0))
    return lamps.merge(lamps.strip([shell], ref, 0.14, 0.030, 0.008, frame, "turn", M), dict(turn=[side]))


def tail(shell, ref, M):
    units = []
    for x, z, r, centre in TAILS:
        at, look = lamps.sunk(ref, surface_frame(ref, (x, -3.0, z), (0, 1, 0)), 0.0, 0.0, r, BACK, lean=1.0, margin=-0.005)
        lamps.cut([shell], lamps.hole(at, look, r + 0.005, 0.045), M["housing"])
        units.append(lamps.place(lamps.drum(r, M, "tail", centre), at, look))
    return lamps.merge(*units)


def bumper(shell, ref, M):
    """What has no twin: the reversing lamp left of the plate, the red reflector right of it, and the
    high stop lamp on the deck."""
    def strip(x, role):
        return lamps.strip([shell], ref, 0.12, 0.036, 0.008, surface_frame(ref, (x, -3.0, 0.615), (0, 1, 0)), role, M,
                           both=False)
    p, n, u, v = surface_frame(ref, (0, -2.17, 1.5), (0, 0, -1), up=(0, -1, 0))
    stop = patch(ref, prism(rounded_rect(0.20, 0.016, 0.006, 2), p, u, v, n, 0.1), "high_stop", M["brake_lamp"], 0.0015)
    return lamps.merge(strip(-0.40, "reverse"), strip(0.40, "reflex"), dict(brake=[stop]))


def build(shell, ref, M):
    """(the lamps' nodes by name, their units, their covers)"""
    right = lamps.merge(head(shell, ref, M), signals(shell, ref, M), tail(shell, ref, M))
    return lamps.finish(right, bumper(shell, ref, M))
