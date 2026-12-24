"""Exterior details: shut lines, the rolled door tops, handles, fuel lid,
plate recess and exhaust.

A shut line is a thin strip of the clean shell, cut out by a ribbon drawn in
a plane and pushed through the body along the plane's normal.
"""
import math

import numpy as np
from mathutils import Matrix, Vector

from kit.common import closed_mesh, lathe, loft, mirror_x, patch, prism, rounded_rect, surface_frame
from layout import X_DOOR, Y_OPEN_REAR, Y_SCREEN
from shape import X, Y, Z

W = 0.004        # shut line width, m


def offset(path, d, closed=False):
    """A 2D path offset sideways by d (left of its direction)."""
    p = np.array(path, dtype=float)
    t = (np.roll(p, -1, 0) - np.roll(p, 1, 0)) if closed else np.gradient(p, axis=0)
    t /= np.linalg.norm(t, axis=1, keepdims=True)
    return p + np.stack([-t[:, 1], t[:, 0]], 1) * d


def rounded(path, r, n=5, closed=False):
    """A polyline with its corners rounded to radius r."""
    pts = [np.array(p, dtype=float) for p in path]
    out = [] if closed else [pts[0]]
    idx = range(len(pts)) if closed else range(1, len(pts) - 1)
    for i in idx:
        a, b, c = pts[i - 1], pts[i], pts[(i + 1) % len(pts)]
        u, v = (a - b) / np.linalg.norm(a - b), (c - b) / np.linalg.norm(c - b)
        half = math.acos(max(-1, min(1, u @ v))) / 2
        if half > math.radians(88):
            out.append(b)
            continue
        k = min(r / math.tan(half), np.linalg.norm(a - b) / 2, np.linalg.norm(c - b) / 2)
        p0, p1 = b + u * k, b + v * k
        for j in range(n + 1):
            s = j / n
            out.append((1 - s) ** 2 * p0 + 2 * s * (1 - s) * b + s * s * p1)
    if not closed:
        out.append(pts[-1])
    return [tuple(p) for p in out]


def ribbon(path, origin, u, v, n, depth, closed=False, w=W):
    """Closed solid around a strip w wide along a path in the plane origin + a u + b v."""
    path = rounded(path, 0.03, closed=closed)
    o, u, v, n = Vector(origin), Vector(u), Vector(v), Vector(n)
    rings = [offset(path, w / 2, closed), offset(path, -w / 2, closed)]
    N = len(path)
    verts = [o + u * a + v * b + n * d for d in (-depth, depth) for ring in rings for a, b in ring]
    at = lambda d, r, i: d * 2 * N + r * N + i % N       # noqa: E731
    faces = []
    for i in range(N if closed else N - 1):
        for r in (0, 1):
            faces.append((at(0, r, i), at(0, r, i + 1), at(1, r, i + 1), at(1, r, i)))
        for d in (0, 1):
            faces.append((at(d, 0, i), at(d, 1, i), at(d, 1, i + 1), at(d, 0, i + 1)))
    if not closed:
        for i in (0, N - 1):
            faces.append((at(0, 0, i), at(1, 0, i), at(1, 1, i), at(0, 1, i)))
    return closed_mesh("cutter", verts, faces, [])


def line(ref, M, path, origin, u, v, n, depth, closed=False):
    return patch(ref, ribbon(path, origin, u, v, n, depth, closed), "shut", M["trim"], 0.0006)


def shut_lines(ref, M):
    """Doors, hood, headlamp lids, trunk lid, bumpers and fuel lid."""
    right, centre = [], []
    # Doors: front edge behind the arch rising to the door top, rear edge, sill.
    right.append(line(ref, M, [(0.70, 0.19), (0.70, 0.70), (0.60, 0.79), (0.42, 0.84), (0.36, 0.98)],
                      (0.80, 0, 0), Y, Z, X, 0.22))
    right.append(line(ref, M, [(-0.47, 0.19), (-0.49, 0.80), (-0.50, 0.98)], (0.80, 0, 0), Y, Z, X, 0.22))
    right.append(line(ref, M, [(0.70, 0.215), (-0.47, 0.215)], (0.80, 0, 0), Y, Z, X, 0.22))
    # Front bumper's seam with the fender, down to the arch; rear bumper's likewise.
    right.append(line(ref, M, [(1.79, 0.552), (1.60, 0.50), (1.47, 0.46)], (0.80, 0, 0), Y, Z, X, 0.12))
    right.append(line(ref, M, [(-1.80, 0.468), (-1.47, 0.458)], (0.80, 0, 0), Y, Z, X, 0.12))
    # Headlamp lid, in plan on the hood's front corner.
    right.append(line(ref, M, [(0.405, 1.34), (0.755, 1.30), (0.735, 1.77), (0.395, 1.80)], (0, 0, 0.75),
                      X, Y, Z, 0.20, closed=True))
    # Fuel lid on the right rear fender top.
    centre.append(line(ref, M, [(0.65, -1.35), (0.75, -1.35), (0.75, -1.25), (0.65, -1.25)], (0, 0, 0.9), X, Y, Z,
                       0.1, closed=True))
    # Hood: back edge under the wipers and sides out to the lids.
    centre.append(line(ref, M, [(-0.405, 1.34), (-0.565, 0.47), (0.565, 0.47), (0.405, 1.34)], (0, 0, 0.8),
                       X, Y, Z, 0.15))
    # Hood's front edge across the nose, which is the bumper's top.
    centre.append(line(ref, M, [(-0.74, 0.515), (-0.52, 0.548), (0.0, 0.557), (0.52, 0.548), (0.74, 0.515)],
                       (0, 1.85, 0), X, Z, Y, 0.20))
    # Trunk lid: on the deck, then down the tail between the lamps to the bumper.
    centre.append(line(ref, M, [(-0.58, -1.91), (-0.58, -1.22), (0.58, -1.22), (0.58, -1.91)], (0, 0, 0.92),
                       X, Y, Z, 0.07))
    right.append(line(ref, M, [(0.58, 0.852), (0.37, 0.818), (0.335, 0.78), (0.335, 0.466)], (0, -2.0, 0),
                      X, Z, Y, 0.15))
    # Rear bumper's top edge across the tail, the trunk lid's bottom edge between the lamps.
    centre.append(line(ref, M, [(-0.80, 0.468), (-0.40, 0.470), (0.40, 0.470), (0.80, 0.468)],
                       (0, -2.0, 0), X, Z, Y, 0.20))
    return right + [mirror_x(o, o.name + "_l") for o in right] + centre


def handles(ref, M):
    p, n, u, v = surface_frame(ref, (2.0, -0.36, 0.735), (-1, 0, 0))
    h = patch(ref, prism(rounded_rect(0.095, 0.024, 0.011), p, u, v, n, 0.1), "handle", M["chrome"], 0.0016)
    return [h, mirror_x(h, "handle_l")]


def plate(ref, M):
    """The dark recess the rear plate sits in."""
    p, n, u, v = surface_frame(ref, (0, -3.0, 0.60), (0, 1, 0))
    return patch(ref, prism(rounded_rect(0.335, 0.165, 0.012), p, u, v, n, 0.2), "plate", M["plate"], 0.001)


def exhaust(M):
    tip = lathe("exhaust", [(0.028, -1.78), (0.028, -1.975), (0.031, -1.99), (0.034, -1.985), (0.035, -1.965),
                            (0.035, -1.82)], 24, [M["chrome"]], axis="Y")
    inner = lathe("exhaust_in", [(0.0, -1.93), (0.028, -1.93)], 24, [M["trim"]], axis="Y")
    for o in (tip, inner):
        o.data.transform(Matrix.Translation((0.40, 0, 0.215)))
    return [tip, inner]


def opening_path(step=0.03):
    """The cockpit opening's edge in plan, from the right windscreen corner round the back
    to the left one."""
    r, yc = 0.22, Y_OPEN_REAR + 0.22
    pts = [(X_DOOR, y) for y in np.arange(Y_SCREEN - 0.012, yc, -step)]
    pts += [(X_DOOR - r + r * math.cos(a), yc + r * math.sin(a)) for a in np.linspace(0, -math.pi / 2, 9)]
    pts += [(x, Y_OPEN_REAR) for x in np.arange(X_DOOR - r - step, 0, -step)]
    return pts + [(-x, y) for x, y in reversed(pts)]


def door_tops(ref, M):
    """A rolled edge round the cockpit opening: paint over the top, vinyl down the inside."""
    path = opening_path()
    secs = []
    for i, (x, y) in enumerate(path):
        a, b = path[max(i - 1, 0)], path[min(i + 1, len(path) - 1)]
        t = Vector((b[0] - a[0], b[1] - a[1], 0)).normalized()
        out = Vector((t.y, -t.x, 0))          # away from the opening
        p, n, _, _ = surface_frame(ref, (x + out.x * 0.02, y + out.y * 0.02, 2.0), (0, 0, -1))
        up = n
        side = out - up * out.dot(up)
        side.normalize()
        base = p - out * 0.02
        secs.append([base + side * s + up * h for s, h in
                     ((0.024, -0.003), (0.014, 0.006), (0.004, 0.009), (-0.006, 0.006), (-0.013, -0.003),
                      (-0.016, -0.016), (-0.016, -0.045))])

    def mats(faces, verts):
        k = len(secs[0])
        return [0 if f[0] % k < 3 else 1 for f in faces]
    return loft("door_tops", secs, [M["paint"], M["vinyl"]], closed=False, face_mats=mats, sharp_angle=70)


def build(ref, M):
    """(strips lying on the paint, parts standing off it), all for the body."""
    return shut_lines(ref, M) + handles(ref, M) + [plate(ref, M)], [door_tops(ref, M)] + exhaust(M)
