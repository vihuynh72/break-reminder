"""The coupe90's lamps: three eyes in a swept pocket on each front corner, and their echo at the back,
four round lamps a side, shrinking towards the middle, behind one smoked cover; signals in the front
bumper and a high stop lamp in the trunk's edge. Each group the game lights up is its own node:
lights_head, lights_tail, lights_brake, lights_turn_left/right.
"""
import math

from kit import lamps
from kit.common import surface_frame

# (along the pocket, up, radius, what it is), the largest eye at the nose.
EYES = ((0.122, 0.0, 0.047, lamps.projector), (0.010, 0.006, 0.040, lamps.projector),
        (-0.088, 0.011, 0.031, lamps.reflector))
# From the corner inwards: two tail and brake lamps, the signal, the reversing lamp.
TAILS = ((0.174, 0.0, 0.068, lamps.drum), (0.032, 0.0, 0.062, lamps.drum),
         (-0.092, 0.0, 0.050, lambda r, M: lamps.drum(r, M, "turn", "turn")),
         (-0.192, 0.0, 0.038, lambda r, M: lamps.reflector(r, M, "reverse")))


def teardrop(c1, r1, c2, r2, n=14):
    """Outline around two circles, c1 to the right of c2, counter-clockwise."""
    pts = [(c1[0] + r1 * math.cos(a), c1[1] + r1 * math.sin(a))
           for a in (math.radians(-90 + 180 * i / n) for i in range(n + 1))]
    pts += [(c2[0] + r2 * math.cos(a), c2[1] + r2 * math.sin(a))
            for a in (math.radians(90 + 180 * i / n) for i in range(n + 1))]
    return pts


def head(shell, ref, M):
    frame = surface_frame(ref, (1.15, 2.95, 0.60), (-0.5, -1, -0.06))
    return lamps.cluster([shell], ref, lambda more: teardrop((0.12, 0.0), 0.0625 + more, (-0.26, 0.018), 0.0345 + more),
                         frame, EYES, (0, 1, 0), M, deep=0.085)


def tail(shell, ref, M):
    frame = surface_frame(ref, (0.56, -3.0, 0.755), (0, 1, 0))
    return lamps.cluster([shell], ref, lambda more: teardrop((0.174, 0.0), 0.085 + more, (-0.192, 0.0), 0.053 + more),
                         frame, TAILS, (0, -1, 0), M, deep=0.07, lean=0.5, margin=0.014, tint=lamps.SMOKED)


def build(shell, ref, M):
    """(the lamps' nodes by name, their units, their covers)"""
    signal = lamps.strip([shell], ref, 0.13, 0.034, 0.012, surface_frame(ref, (1.05, 2.9, 0.41), (-0.5, -1, 0.0)), "turn", M)
    stop = lamps.strip([shell], ref, 0.30, 0.020, 0.006, surface_frame(ref, (0.0, -3.0, 0.900), (0, 1, 0)), "brake", M,
                       both=False)
    return lamps.finish(lamps.merge(head(shell, ref, M), signal, tail(shell, ref, M)), stop)
