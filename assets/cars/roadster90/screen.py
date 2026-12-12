"""The windscreen and everything on it: glass, the frame, its rubber seal,
wipers and the three mirrors. No sun visors: under a header this low they
would hide the signals ahead.

With the top down the frame is all there is over the driver's head: painted
outside like the body, black inside so it does not glare in the view.
"""
import math

from mathutils import Vector

from common import loft, mesh_object, rounded_rect, surface_frame
from layout import EYE
from mirrors import arm, pod, quad

S_SEGS, T_SEGS = 18, 8
UP = Vector((0, 0, 1))


def base(s, ref):
    """Where the glass meets the cowl, across from s = -1 (left) to 1."""
    x, y = 0.612 * s, 0.428 - 0.062 * s * s
    p, _, _, _ = surface_frame(ref, (x, y, 2.0), (0, 0, -1))
    return Vector((x, y, p.z + 0.012))


def top(s):
    return Vector((0.540 * s, 0.062 - 0.052 * s * s, 1.168 - 0.016 * s * s))


class Screen:
    """The glass surface: a ruled sheet between the base and the top, bowed slightly forward."""

    def __init__(self, ref):
        self.ref = ref
        self.normal = (top(0) - base(0, ref)).cross(Vector((1, 0, 0))).normalized()   # forward and up

    @staticmethod
    def ss():
        return [-1 + 2 * i / S_SEGS for i in range(S_SEGS + 1)]

    def at(self, s, t):
        bow = self.normal * 0.014 * math.sin(math.pi * t) * (1 - 0.3 * s * s)
        return base(s, self.ref).lerp(top(s), t) + bow


def glass(sc, M):
    verts = [sc.at(s, j / T_SEGS) for j in range(T_SEGS + 1) for s in sc.ss()]
    n = S_SEGS + 1
    faces = [(j * n + i, j * n + i + 1, (j + 1) * n + i + 1, (j + 1) * n + i)
             for j in range(T_SEGS) for i in range(S_SEGS)]
    g = mesh_object("glass", verts, faces, [M["glass"]], smooth=True)
    # Seen from outside only: from the seat the open sky would veil it.
    M["glass"].use_backface_culling = True
    if g.data.polygons[0].normal.dot(sc.normal) < 0:
        g.data.flip_normals()
    return g


def sweep(name, path, profile, normal, mats, caps=True, sharp=60):
    """A profile (a, b) swept along path: a across the path within the glass plane, b along the
    glass's normal. With two materials, the second goes on the side facing the cockpit (b < 0)."""
    secs = []
    for i, p in enumerate(path):
        t = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        na = t.cross(normal).normalized()
        nb = na.cross(t)
        secs.append([p + na * a + nb * b for a, b in profile])
    n = len(profile)

    def inner(faces, verts):
        return [int(len(mats) > 1 and profile[f[0] % n][1] + profile[(f[0] + 1) % n][1] < 0) for f in faces]
    return loft(name, secs, mats, caps=caps, sharp_angle=sharp, face_mats=inner)


def frame(sc, M):
    """Pillars and header as one tube round the glass's sides and top, painted outside and
    black inside, and a black seal along the foot of the glass."""
    path = []
    for i in range(10):
        path.append(sc.at(-1, -0.12 + 1.07 * i / 9) + (sc.at(-1, 0.5) - sc.at(-0.9, 0.5)).normalized() * 0.010)
    for i in range(1, 20):
        s = -1 + 2 * i / 20
        path.append(sc.at(s, 1.0) + (sc.at(s, 1.0) - sc.at(s, 0.9)).normalized() * 0.014)
    path += [Vector((-p.x, p.y, p.z)) for p in reversed(path[:10])]
    path = smooth_corners(path)
    tube = sweep("screen_frame", path, rounded_rect(0.036, 0.028, 0.011, 3), sc.normal,
                 [M["paint"], M["frame"]])
    # Along the foot of the glass; the frame covers the other three edges.
    foot = [sc.at(s, 0.0) for s in sc.ss()]
    seal = sweep("seal", foot, rounded_rect(0.014, 0.010, 0.004, 2), sc.normal, [M["trim"]])
    return [tube, seal]


def smooth_corners(path, rounds=3):
    """A few passes of averaging, ends held, so the frame's corners turn on a radius."""
    for _ in range(rounds):
        path = [path[0]] + [(path[i - 1] + path[i] * 2 + path[i + 1]) / 4 for i in range(1, len(path) - 1)] + [path[-1]]
    return path


def wipers(sc, M):
    """Two arms parked along the bottom of the glass, pointing to the passenger side."""
    parts = []
    for s0, s1 in ((-0.62, 0.02), (0.06, 0.68)):
        p0 = sc.at(s0, 0.03) + sc.normal * 0.012
        p1 = sc.at(s1, 0.06) + sc.normal * 0.012
        parts.append(arm(p0, p1, 0.016, 0.010, M["trim"], "wiper"))
        parts.append(arm(sc.at(s0 + 0.08, 0.10) + sc.normal * 0.02, sc.at(s1, 0.10) + sc.normal * 0.02,
                         0.008, 0.012, M["trim"], "wiper_blade"))
    return parts


def aim(centre, look):
    """Normal, right and up of a mirror at centre that shows the driver's eye the direction look."""
    d = (Vector(centre) - EYE).normalized()
    n = (Vector(look).normalized() - d).normalized()
    u = UP.cross(n).normalized()
    return n, u, n.cross(u)


def mirrors(sc, M):
    """(mirror quads by node name, housings for the body, housing for the interior)"""
    quads, outside, inside = {}, [], []
    for side, sx in (("left", -1), ("right", 1)):
        # The right one sits further back, where the eye sees it clear of the pillar; the left
        # one is clear of its pillar further forward, inside the view ahead.
        c = Vector((sx * 0.848, 0.262 if sx > 0 else 0.33, 0.950))
        n, u, v = aim(c, (sx * 0.10, -1, -0.02))
        quads["mirror_" + side] = quad("mirror_" + side, c + n * 0.001, n, u, v, 0.135, 0.085, M["mirror"])
        outside.append(pod("mirror_pod", c, n, u, v, 0.135, 0.085, 0.07, M["paint"], r=0.028))
        # A short black bracket from the door top into the housing's inner end, beside the glass
        # as the eye sees it rather than across it.
        inner = u * -sx
        outside.append(arm((sx * 0.735, c.y + 0.008, 0.858), c - n * 0.03 + inner * 0.055 - v * 0.01, 0.045, 0.022,
                           M["trim"], "mirror_base"))
    # High on the glass, so it hangs above the road ahead rather than over it.
    c = sc.at(0, 0.93) - sc.normal * 0.05
    n, u, v = aim(c, (0, -1, -0.03))
    quads["mirror_center"] = quad("mirror_center", c + n * 0.001, n, u, v, 0.180, 0.052, M["mirror"])
    inside.append(pod("rear_view_pod", c, n, u, v, 0.180, 0.052, 0.03, M["plastic"], r=0.02))
    inside.append(arm(c - n * 0.02 + v * 0.02, sc.at(0, 1.0) - sc.normal * 0.004, 0.018, 0.010, M["plastic"]))
    return quads, outside, inside


def build(ref, M):
    """(glass, mirror quads, parts for the body, parts for the interior)"""
    sc = Screen(ref)
    quads, outside, inside = mirrors(sc, M)
    return glass(sc, M), quads, frame(sc, M) + wipers(sc, M) + outside, inside

