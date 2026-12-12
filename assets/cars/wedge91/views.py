"""The three mirrors: housings, and flat glass quads the game textures with live views.

Each quad faces the driver's eye, aimed so the eye sees along the given
direction behind the car (as coupe90/mirrors.py, from this car's eye).
"""
from mathutils import Vector

from layout import EYE
from mirrors import arm, pod, quad

UP = Vector((0, 0, 1))


def aim(centre, look):
    """Normal, right and up of a mirror at centre that shows the eye the direction look."""
    d = (Vector(centre) - EYE).normalized()
    n = (Vector(look).normalized() - d).normalized()
    u = UP.cross(n).normalized()
    return n, u, n.cross(u)


def build(M):
    """(mirror quads by node name, housings for the body, housing for the interior)"""
    quads, outside, inside = {}, [], []
    for side, sx in (("left", -1), ("right", 1)):
        # On a short stalk from the front corner of the door, clear of the A-pillar.
        c = Vector((sx * 0.975, 0.60, 0.895))
        n, u, v = aim(c, (sx * 0.08, -1, -0.03))
        quads["mirror_" + side] = quad("mirror_" + side, c + n * 0.001, n, u, v, 0.165, 0.092, M["mirror"])
        outside.append(pod("mirror_pod", c, n, u, v, 0.165, 0.092, 0.085, M["paint"], r=0.03))
        outside.append(arm((sx * 0.79, 0.66, 0.84), (sx * 0.95, 0.63, 0.86), 0.05, 0.022, M["paint"]))
    # Hung from the header, high enough to leave the view ahead clear.
    c = Vector((0.0, 0.245, 1.035))
    n, u, v = aim(c, (0, -1, -0.02))
    quads["mirror_center"] = quad("mirror_center", c + n * 0.001, n, u, v, 0.22, 0.062, M["mirror"])
    inside.append(pod("rear_view_pod", c, n, u, v, 0.22, 0.062, 0.032, M["plastic"], r=0.02))
    inside.append(arm(c + v * 0.028 - n * 0.018, (0, 0.215, 1.095), 0.02, 0.012, M["plastic"]))
    return quads, outside, inside
