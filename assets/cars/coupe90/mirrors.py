"""The three mirrors: housings, and flat glass quads the game textures with live views."""
from mathutils import Vector

from kit.mirrors import aim, arm, pod, quad
from layout import EYE


def build(M):
    """(mirror quads by node name, housings for the body, housing for the interior)"""
    quads, outside, inside = {}, [], []
    for side, sx, x, z in (("left", -1, 0.965, 0.932), ("right", 1, 1.02, 0.935)):
        # Placed by ray casts from the eye: the right one sits further out to clear the
        # A-pillar trim and the dash top, about 50 degrees right of straight ahead. The
        # arm runs low, under the glass as the driver sees it.
        c = Vector((sx * x, 0.43, z))
        n, u, v = aim(EYE, c, (sx * 0.10, -1, -0.02))
        quads["mirror_" + side] = quad("mirror_" + side, c + n * 0.001, n, u, v, 0.18, 0.10, M["mirror"])
        outside.append(pod("mirror_pod", c, n, u, v, 0.18, 0.10, 0.09, M["paint"]))
        outside.append(arm((sx * 0.75, 0.50, 0.865), (sx * (x - 0.035), 0.475, z - 0.045), 0.07, 0.026, M["trim"]))
    # High and forward under the glass, so it hangs above the road ahead, not over it.
    c = Vector((0.0, -0.03, 1.14))
    n, u, v = aim(EYE, c, (0, -1, -0.02))
    quads["mirror_center"] = quad("mirror_center", c + n * 0.001, n, u, v, 0.24, 0.066, M["mirror"])
    inside.append(pod("rear_view_pod", c, n, u, v, 0.24, 0.066, 0.035, M["plastic"], r=0.02))
    inside.append(arm(c + v * 0.03 - n * 0.02, (0, -0.12, 1.215), 0.02, 0.012, M["plastic"]))
    return quads, outside, inside
