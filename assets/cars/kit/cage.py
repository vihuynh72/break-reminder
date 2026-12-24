"""The cage a car's skin is drawn with: smooth curves for its lines, quads with their mirror images,
and the Catmull-Clark subdivision that turns the cage into a surface.

A skin drawn this way is one closed surface from nose to tail, so a reflection runs over it unbroken.
A car lays the points of its cage along its own lines with `Curve`, gathers them in `quads` and has
`settle` smooth them twice: once a little, to be cut into panels (see panels.py), and once finely, for
the true normals every part of the skin takes.
"""
import bmesh
import numpy as np

from kit.common import apply_modifiers


class Curve:
    """Natural cubic spline through (x, y) keys, straight beyond the ends: no kink in its
    curvature, which a reflection along the car would show."""

    def __init__(self, *keys):
        k = np.array(sorted(keys), float)
        self.x, self.y = k[:, 0], k[:, 1]
        n = len(k)
        self.m = np.zeros(n)
        if n > 2:
            h, d = np.diff(self.x), np.diff(self.y) / np.diff(self.x)
            a = np.zeros((n, n))
            a[0, 0] = a[-1, -1] = 1
            for i in range(1, n - 1):
                a[i, i - 1:i + 2] = h[i - 1], 2 * (h[i - 1] + h[i]), h[i]
            self.m = np.linalg.solve(a, np.r_[0, 6 * np.diff(d), 0])

    def __call__(self, x):
        xs, ys, m = self.x, self.y, self.m
        if len(xs) == 1:
            return float(ys[0])
        i = int(np.clip(np.searchsorted(xs, x) - 1, 0, len(xs) - 2))
        h = xs[i + 1] - xs[i]
        t = min(max(x, xs[0]), xs[-1])
        a, b = (xs[i + 1] - t) / h, (t - xs[i]) / h
        y = a * ys[i] + b * ys[i + 1] + ((a ** 3 - a) * m[i] + (b ** 3 - b) * m[i + 1]) * h * h / 6
        if x != t:
            end = 0 if x < t else -1
            j = 0 if x < t else len(xs) - 2
            h = xs[j + 1] - xs[j]
            slope = (ys[j + 1] - ys[j]) / h + (-(2 * m[j] + m[j + 1]) if end == 0 else m[j] + 2 * m[j + 1]) * h / 6
            y += slope * (x - t)
        return float(y)


def ease(t):
    t = min(max(t, 0.0), 1.0)
    return t * t * (3 - 2 * t)


class quads:
    """Quads gathered with their mirror images across the middle, their shared points once."""

    def __init__(self):
        self.verts, self.faces, self.index = [], [], {}

    def point(self, p, s=1):
        key = (round(s * p[0], 6) + 0.0, round(p[1], 6), round(p[2], 6))
        if key not in self.index:
            self.index[key] = len(self.verts)
            self.verts.append(key)
        return self.index[key]

    def add(self, *corners):
        for s in (1, -1):
            f = [self.point(p, s) for p in corners]
            f = [v for i, v in enumerate(f) if v != f[i - 1]]
            if len(f) < 3:
                return False
            self.faces.append(f if s > 0 else f[::-1])
        return True

    def edge(self, into, a, b, weight):
        """Notes a crease along both images of the edge from a to b."""
        if weight > 0:
            for s in (1, -1):
                into[frozenset((self.point(a, s), self.point(b, s)))] = weight


def settle(ob, creases, levels, fold=True):
    """Smooths a cage `levels` times, creased where `creases` says, normals outward."""
    me = ob.data
    attr = me.attributes.new("crease_edge", "FLOAT", "EDGE")
    for e in me.edges:
        attr.data[e.index].value = creases.get(frozenset(e.vertices), 0.0)
    m = ob.modifiers.new("subd", "SUBSURF")
    m.levels = m.render_levels = levels
    m.use_creases = m.use_limit_surface = True
    m.quality = 4
    apply_modifiers(ob)
    if fold:
        bm = bmesh.new()
        bm.from_mesh(ob.data)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bm.to_mesh(ob.data)
        bm.free()
    ob.data.shade_smooth()
    return ob
