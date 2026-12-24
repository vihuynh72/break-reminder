"""The body shell as a distance field, meshed without poles.

The solid is where three drawings overlap, as a designer draws a car: the
plan (x, y), the side profile (y, z) and the front section (x, z), each a
closed outline extruded across the other axis. Their signed distances are
combined with a smooth maximum, so every edge where two drawings meet is
filleted, with a radius that varies along the car: a soft nose, round
shoulders, a crisper tail.

The mesh is a box of quads whose points are pushed out from a line along
the car until they meet the surface, then spread evenly over it. A box has
no poles, so the nose and tail close without the pinches a lofted body has.
"""
import bmesh
import bpy
import numpy as np
from mathutils import Vector

from kit.common import apply_modifiers, catmull, circle, copy_object, mat, mesh_object, prism, shade
from layout import (AXLE_F, AXLE_R, HALF_WIDTH, TIRE_F, X_DOOR, Y_NOSE, Y_OPEN_REAR, Y_SCREEN,
                    Y_TAIL)

# ---- the three drawings ----------------------------------------------------

# Side profile, clockwise from the lower lip: nose, hood, cowl, door tops,
# deck, tail, and back along the underside.
PROFILE = [
    (1.874, 0.172), (1.918, 0.255), (Y_NOSE, 0.375), (1.931, 0.462), (1.905, 0.530), (1.858, 0.586),
    (1.785, 0.627), (1.67, 0.657), (1.50, 0.684), (1.20, 0.718), (0.90, 0.750), (0.60, 0.785),
    (0.42, 0.806), (0.20, 0.838), (0.0, 0.853), (-0.50, 0.864), (-0.95, 0.872), (-1.30, 0.879),
    (-1.65, 0.882), (-1.86, 0.879), (-1.945, 0.866), (-1.985, 0.836), (-2.004, 0.785),
    (Y_TAIL, 0.62), (-2.009, 0.47), (-1.998, 0.395), (-1.975, 0.345), (-1.925, 0.305), (-1.79, 0.268),
    (-1.45, 0.230), (-0.80, 0.168), (0.80, 0.168), (1.40, 0.185), (1.72, 0.178),
]
# Plan, right half from the nose round to the tail; mirrored for the left.
PLAN = [
    (0.0, Y_NOSE), (0.22, 1.928), (0.40, 1.901), (0.54, 1.857), (0.65, 1.793), (0.73, 1.708),
    (0.786, 1.60), (0.819, 1.47), (0.835, 1.31), (HALF_WIDTH, 1.15), (0.836, 0.95), (0.831, 0.70),
    (0.828, 0.30), (0.828, -0.20), (0.831, -0.60), (0.836, -0.90), (HALF_WIDTH, -1.15), (0.835, -1.42),
    (0.824, -1.62), (0.798, -1.785), (0.745, -1.905), (0.655, -1.972), (0.46, -2.003),
    (0.24, -2.011), (0.0, Y_TAIL),
]
# Front section, right half from the bottom centre up: tucked under at the
# sill, widest low on the flank, then curving well in towards the top.
SECTION = [
    (0.0, 0.150), (0.68, 0.150), (0.775, 0.172), (0.815, 0.225), (0.833, 0.29), (HALF_WIDTH, 0.40),
    (0.836, 0.50), (0.828, 0.60), (0.812, 0.69), (0.785, 0.77), (0.745, 0.835), (0.69, 0.885),
    (0.61, 0.925), (0.45, 0.96), (0.0, 0.98),
]


def spline(points, closed, n=10):
    """Dense centripetal Catmull-Rom through 2D points. An open curve's ends
    are taken to meet their mirror images across x = 0 square on."""
    P = [Vector((a, b, 0)) for a, b in points]
    N = len(P)
    out = []
    for i in range(N if closed else N - 1):
        p0 = P[(i - 1) % N] if closed or i > 0 else Vector((-P[1].x, P[1].y, 0))
        p3 = P[(i + 2) % N] if closed or i + 2 < N else Vector((-P[-2].x, P[-2].y, 0))
        out += [(v.x, v.y) for v in catmull(p0, P[i], P[(i + 1) % N], p3, n)]
    if not closed:
        out.append(points[-1])
    return np.array(out)


def symmetric(half):
    """Closed outline from a right half that starts and ends on x = 0."""
    pts = spline(half, closed=False)
    return np.vstack([pts, pts[-2:0:-1] * [-1, 1]])


def polygon_sdf(poly, pts, chunk=4096):
    """Signed distance from pts (N, 2) to the closed polygon poly (M, 2); negative inside."""
    a, b = poly, np.roll(poly, -1, axis=0)
    ab = b - a
    ll = (ab * ab).sum(1)
    out = np.empty(len(pts))
    for s in range(0, len(pts), chunk):
        p = pts[s:s + chunk, None, :]
        ap = p - a
        t = np.clip((ap * ab).sum(2) / ll, 0, 1)
        d = np.sqrt(((ap - ab * t[..., None]) ** 2).sum(2)).min(1)
        # Crossing number for the sign.
        y = p[..., 1]
        crosses = ((a[:, 1] > y) != (b[:, 1] > y)) & (
            p[..., 0] < a[:, 0] + (y - a[:, 1]) / (b[:, 1] - a[:, 1] + 1e-12) * ab[:, 0])
        out[s:s + chunk] = np.where(crosses.sum(1) % 2 == 1, -d, d)
    return out


class Grid:
    """A 2D distance field sampled on a grid, read back bilinearly."""

    def __init__(self, poly, lo, hi, step=0.006):
        self.lo, self.step = np.array(lo), step
        self.n = (np.ceil((np.array(hi) - lo) / step) + 1).astype(int)
        u = lo[0] + np.arange(self.n[0]) * step
        v = lo[1] + np.arange(self.n[1]) * step
        uu, vv = np.meshgrid(u, v, indexing="ij")
        self.d = polygon_sdf(poly, np.stack([uu.ravel(), vv.ravel()], 1)).reshape(self.n)

    def __call__(self, u, v):
        f = (np.stack([u, v], 1) - self.lo) / self.step
        f = np.clip(f, 0, self.n - 1.001)
        i = f.astype(int)
        t = f - i
        d = self.d
        return ((d[i[:, 0], i[:, 1]] * (1 - t[:, 0]) + d[i[:, 0] + 1, i[:, 1]] * t[:, 0]) * (1 - t[:, 1])
                + (d[i[:, 0], i[:, 1] + 1] * (1 - t[:, 0]) + d[i[:, 0] + 1, i[:, 1] + 1] * t[:, 0]) * t[:, 1])


def smax(a, b, k):
    """Cubic smooth maximum: intersection with a fillet about k wide."""
    h = np.maximum(k - np.abs(a - b), 0) / k
    return np.maximum(a, b) + h ** 3 * k / 6


def ramp(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def run_long(y):
    """How much longer than the car the drawings run at y: where two of them meet at the nose
    or the tail, the fillet takes up to a sixth of its width off the end."""
    return 0.04 * ramp(y, 1.60, Y_NOSE) - 0.02 * ramp(-y, 1.88, -Y_TAIL)


# Likewise the plan and the section meet at the widest point, under a 0.1 m fillet.
RUN_WIDE = 1 + 0.018 / HALF_WIDTH


class Body:
    def __init__(self):
        self.side = Grid(spline([(y + run_long(y), z) for y, z in PROFILE], closed=True), (-2.15, 0.0), (2.10, 1.15))
        self.plan = Grid(symmetric([(x * RUN_WIDE, y + run_long(y)) for x, y in PLAN]), (0.0, -2.15), (1.0, 2.10))
        self.section = Grid(symmetric([(x * RUN_WIDE, z) for x, z in SECTION]), (0.0, 0.0), (1.0, 1.15))

    def crown(self, x, y):
        """How far the top falls from the centre line out to x: the hood and deck are domed."""
        c = 0.012 + 0.025 * ramp(y, 0.25, 0.90) + 0.018 * ramp(-y, 0.95, 1.30)
        return c * (x / HALF_WIDTH) ** 2

    def __call__(self, p):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        sec = self.section(x, z)
        plan = self.plan(x, y)
        side = self.side(y, z + self.crown(x, y))
        # Fillet widths: a soft nose, round shoulders, a crisper tail top edge.
        k2 = 0.20 + 0.06 * ramp(y, 1.45, 1.80) - 0.10 * ramp(-y, 1.70, 1.90) * ramp(z, 0.55, 0.75)
        k2 = k2 - 0.08 * ramp(0.40 - z, 0.0, 0.15)
        return smax(smax(sec, plan, 0.10), side, k2)


# ---- the mesh -----------------------------------------------------------------

BOX = ((-0.95, 0.95), (-2.10, 2.08), (0.08, 1.05))
SPINE = ((-1.55, 0.55), (1.45, 0.50))   # (y, z) ends of the line rays start from


def lattice(nx, ny, nz):
    """Quads over the surface of an nx by ny by nz box lattice: points (i, j, k) and faces."""
    keys, faces = {}, []

    def key(i, j, k):
        return keys.setdefault((i, j, k), len(keys))
    for (a, na), (b, nb), fix in (((1, ny), (2, nz), (0, (0, nx))), ((0, nx), (2, nz), (1, (0, ny))),
                                  ((0, nx), (1, ny), (2, (0, nz)))):
        for side in fix[1]:
            for u in range(na):
                for v in range(nb):
                    quad = []
                    for du, dv in ((0, 0), (1, 0), (1, 1), (0, 1)):
                        ijk = [0, 0, 0]
                        ijk[a], ijk[b], ijk[fix[0]] = u + du, v + dv, side
                        quad.append(key(*ijk))
                    faces.append(quad)
    pts = np.zeros((len(keys), 3))
    for (i, j, k), n in keys.items():
        pts[n] = (i / nx, j / ny, k / nz)
    return pts, faces


def spine_point(p):
    (y0, z0), (y1, z1) = SPINE
    t = np.clip((p[:, 1] - y0) / (y1 - y0), 0, 1)
    return np.stack([np.zeros_like(t), y0 + (y1 - y0) * t, z0 + (z1 - z0) * t], 1)


def to_surface(field, p, steps=26):
    """Each point moved along the ray from the spine through it onto the surface."""
    o = spine_point(p)
    d = p - o
    L = np.linalg.norm(d, axis=1, keepdims=True)
    d /= L
    lo, hi = np.zeros(len(p)), L[:, 0] * 1.5
    for _ in range(steps):
        mid = (lo + hi) / 2
        inside = field(o + d * mid[:, None]) < 0
        lo, hi = np.where(inside, mid, lo), np.where(inside, hi, mid)
    return o + d * ((lo + hi) / 2)[:, None]


def gradient(field, p, e=1e-4):
    g = np.stack([field(p + np.eye(3)[i] * e) - field(p - np.eye(3)[i] * e) for i in range(3)], 1)
    return g / np.linalg.norm(g, axis=1, keepdims=True)


def relax(field, p, faces, rounds=12):
    """Spreads the points evenly over the surface: each moves towards its neighbours' middle
    within the surface, then back onto it."""
    nbr = [set() for _ in p]
    for f in faces:
        for i in range(4):
            nbr[f[i]] |= {f[(i + 1) % 4], f[(i - 1) % 4]}
    idx = np.array([list(s) + [list(s)[0]] * (4 - len(s)) for s in nbr])     # 3 or 4 neighbours
    for _ in range(rounds):
        n = gradient(field, p)
        move = p[idx].mean(1) - p
        move -= n * (move * n).sum(1, keepdims=True)
        p = p + 0.5 * move
        for _ in range(3):
            p = p - n * field(p)[:, None]
            n = gradient(field, p)
    return p


def shell(M, field, spacing=0.04):
    (x0, x1), (y0, y1), (z0, z1) = BOX
    nx, ny, nz = (round((b - a) / spacing) for a, b in BOX)
    unit, faces = lattice(nx, ny, nz)
    box = np.array([x0, y0, z0]) + unit * [x1 - x0, y1 - y0, z1 - z0]
    p = relax(field, to_surface(field, box), faces)
    ob = mesh_object("body", [tuple(v) for v in p], faces, [M["paint"]], smooth=False)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    # The nearly flat underside needs few of the grid's quads. In the mesh's own order, so that the
    # car comes out the same every time it is built.
    under = [f for f in bm.faces if f.normal.z < -0.97 and f.calc_center_median().z < 0.25]
    bmesh.ops.dissolve_limit(bm, angle_limit=0.05, verts=list(dict.fromkeys(v for f in under for v in f.verts)),
                             edges=list(dict.fromkeys(e for f in under for e in f.edges)))
    bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 4])
    bm.to_mesh(ob.data)
    bm.free()
    shade(ob, 50)
    return ob


# ---- openings ------------------------------------------------------------------

ARCH_R = 0.335


def plan_outline(x, y0, y1, r0, r1, n=8):
    """Counter-clockwise outline in plan, |x| <= x from y0 (rear, corner radius r0) to y1 (front, r1)."""
    pts = []
    for cx, cy, r, a0 in ((x - r1, y1 - r1, r1, 0), (-x + r1, y1 - r1, r1, 90),
                          (-x + r0, y0 + r0, r0, 180), (x - r0, y0 + r0, r0, 270)):
        pts += [(cx + r * np.cos(np.radians(a0 + 90 * i / n)), cy + r * np.sin(np.radians(a0 + 90 * i / n)))
                for i in range(n + 1)]
    return pts


def superellipse(w, h, p=2.6, n=48):
    """Outline w by h, counter-clockwise from the right; p = 2 is an ellipse, larger is squarer."""
    ts = np.linspace(0, 2 * np.pi, n, endpoint=False)
    return [(w / 2 * np.sign(np.cos(t)) * abs(np.cos(t)) ** (2 / p),
             h / 2 * np.sign(np.sin(t)) * abs(np.sin(t)) ** (2 / p)) for t in ts]


X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)


def cut(ob, outline, origin, u, v, n, depth, material):
    """Takes away the prism over outline (in the plane origin + a u + b v, +-depth along n);
    the prism's faces inside the body stay as the opening's walls, in material."""
    c = prism(outline, origin, u, v, n, depth)
    c.data.materials.append(material)
    m = ob.modifiers.new("cut", "BOOLEAN")
    m.operation, m.object, m.solver, m.material_mode = "DIFFERENCE", c, "EXACT", "TRANSFER"
    apply_modifiers(ob)
    bpy.data.objects.remove(c)


COCKPIT = "_cockpit"


def openings(ob, M):
    """Wheel wells lined in black, the mouth, and the cockpit: seat bay, footwell under the
    dash, and the shelf behind the seats the folded top sits on."""
    for y in (AXLE_F, AXLE_R):
        for side in (1, -1):
            cut(ob, circle(ARCH_R, 72), (side * 0.85, y, TIRE_F["radius"]), Y, Z, X, 0.30, M["trim"])
    cut(ob, superellipse(0.50, 0.105, 2.6), (0.0, Y_NOSE, 0.285), X, Z, Y, 0.16, M["trim"])
    wall = mat(COCKPIT)
    for outline, z0, z1 in ((plan_outline(X_DOOR, -0.79, Y_SCREEN, 0.10, 0.05), 0.20, 1.6),
                            (plan_outline(X_DOOR, Y_OPEN_REAR, -0.74, 0.22, 0.02), 0.66, 1.6),
                            (plan_outline(0.56, 0.30, 0.82, 0.05, 0.10), 0.20, 0.64)):
        cut(ob, outline, (0, 0, (z0 + z1) / 2), X, Y, Z, (z1 - z0) / 2, wall)


def build(M):
    """The painted shell with its openings cut, the cockpit walls the cuts left, and an
    untouched copy of the shell to cut lenses and shut lines from."""
    ob = shell(M, Body())
    ref = copy_object(ob, "ref")
    openings(ob, M)
    shade(ob, 50)
    shade(ref, 50)
    return ob, ref
