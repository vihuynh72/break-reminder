"""The three mirrors: housings, and flat glass quads the game textures with live views.

Each quad faces the driver's eye, aimed so the eye sees along the given
direction behind the car (see coupe90/mirrors.py, whose parts these are).
"""
from mathutils import Vector

from common import mirror_x, patch, prism
from layout import EYE
from mirrors import UP, arm, pod, quad


def aim(centre, look):
    """Normal, right and up of a mirror at centre that shows this car's eye the direction look."""
    d = (Vector(centre) - EYE).normalized()
    n = (Vector(look).normalized() - d).normalized()
    u = UP.cross(n).normalized()
    return n, u, n.cross(u)


def sail(ref, M):
    """The black wedge the right mirror stands on, filling the side glass's front corner, outside
    and in."""
    outline = [(1.0, 0.915), (0.76, 0.935), (0.76, 1.035)]
    cut = lambda: prism(outline, (0.9, 0, 0), (0, 1, 0), (0, 0, 1), (1, 0, 0), 0.25)
    out = patch(ref, cut(), "sail", M["satin"], 0.002)
    inner = patch(ref, cut(), "sail_in", M["plastic"], -0.022)
    inner.data.flip_normals()
    return [out, inner]


def build(ref, M):
    """(mirror quads by node name, housings for the body, housing for the interior)"""
    quads, outside, inside = {}, [], []
    right = sail(ref, M)
    outside += right[:1] + [mirror_x(right[0], "sail_l")]
    inside += right[1:] + [mirror_x(right[1], "sail_in_l")]
    for side, sx, x in (("left", -1, 0.935), ("right", 1, 0.955)):
        # On the door's front corner, clear of the A-pillars from the seat.
        c = Vector((sx * x, 0.80, 1.005))
        n, u, v = aim(c, (sx * 0.09, -1, -0.02))
        quads["mirror_" + side] = quad("mirror_" + side, c + n * 0.001, n, u, v, 0.165, 0.10, M["mirror"])
        outside.append(pod("mirror_pod", c, n, u, v, 0.165, 0.10, 0.085, M["paint"], r=0.03))
        outside.append(arm((sx * 0.80, 0.86, 0.968), (sx * (x - 0.05), 0.835, c.z - 0.02), 0.045, 0.028, M["satin"]))
    # High under the glass by the header, so it hangs above the road ahead, not over it.
    c = Vector((0.0, 0.215, 1.238))
    n, u, v = aim(c, (0, -1, -0.03))
    quads["mirror_center"] = quad("mirror_center", c + n * 0.001, n, u, v, 0.23, 0.065, M["mirror"])
    inside.append(pod("rear_view_pod", c, n, u, v, 0.23, 0.065, 0.035, M["plastic"], r=0.02))
    inside.append(arm(c + v * 0.025 - n * 0.02, (0, 0.235, 1.315), 0.022, 0.014, M["plastic"]))
    return quads, outside, inside
