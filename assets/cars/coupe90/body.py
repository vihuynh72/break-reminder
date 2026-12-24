"""The body shell: one lofted surface from nose to tail, greenhouse included.

Each cross-section is a chain of 13 control points from the bottom centre,
up the right side, over to the top centre (k = 0..12):

    0 bottom centre   1 floor edge   2 rocker   3 sill   4 widest
    5 upper side   6 shoulder   7 glass base   8 side glass middle
    9 side glass top   10 roof edge   11 roof middle   12 top centre

On the hood and the deck, 7..12 lie across the panel. Every point follows a
smooth path along the car through the key sections below. Towards the nose
and the tail each point curls in to the centreline on a superellipse, so the
ends close without caps. The left half is the mirror image.
"""
import math

import bmesh
from mathutils import Vector

from kit.common import Smooth, boolean, catmull, circle, copy_object, mesh_object, prism, rounded_rect, shade
from layout import ARCH, AXLE_F, AXLE_R, TIRE_F, TIRE_R

Y_NOSE0, Y_TAIL0 = 1.55, -1.72        # where the ends start curling in
# The windshield is raked far forward so that, from the driver's eye, the right mirror
# sits clear of the right A-pillar inside a 70 degree (vertical, 16:9) view.
Y_COWL, Y_HEADER = 0.60, -0.24         # windshield bottom and top
Y_ROOF_REAR, Y_DECK = -1.05, -1.72     # rear glass top and bottom
Y_DLO_REAR = -1.42                     # rear tip of the side glass
Y_B = (-0.93, -0.98)                   # B-pillar strip

# Key sections. Lower body from: widest half width w, floor z, widest z, shoulder z,
# shoulder inset. Then points 7..12 as (x, z); a third value "k" makes a crease there.
LOWER = {
    1.70: (.876, .155, .47, .675, .070),
    1.275: (.884, .150, .49, .755, .072),
    0.85: (.878, .150, .50, .800, .075),
    0.60: (.874, .150, .50, .825, .077),
    0.0: (.870, .150, .50, .845, .077),
    -0.24: (.870, .150, .50, .850, .077),
    -0.60: (.872, .150, .505, .856, .076),
    -0.95: (.885, .150, .515, .870, .070),
    -1.20: (.900, .155, .53, .885, .062),
    -1.42: (.905, .175, .54, .893, .058),
    -1.72: (.898, .225, .555, .900, .058),
}
UPPER = {
    # Front fender tops stand a little proud of the hood, so the driver sees them.
    1.70: [(.75, .728), (.70, .73), (.645, .722), (.575, .718), (.32, .722), (0, .724)],
    1.275: [(.76, .828), (.71, .831), (.655, .813), (.585, .798), (.32, .80), (0, .802)],
    0.85: [(.752, .872), (.715, .874), (.68, .861), (.635, .85), (.35, .853), (0, .855)],
    0.60: [(.742, .882), (.731, .886), (.72, .89, "k"), (.70, .895, "k"), (.38, .905, "k"), (0, .91, "k")],
    0.0: [(.736, .897), (.69, 1.0), (.633, 1.085), (.597, 1.119), (.323, 1.15), (0, 1.158)],
    -0.24: [(.733, .903), (.673, 1.045), (.598, 1.163), (.556, 1.209), (.30, 1.249), (0, 1.257)],
    -0.60: [(.737, .909), (.676, 1.052), (.598, 1.173), (.553, 1.219), (.30, 1.261), (0, 1.27)],
    -0.95: [(.752, .92), (.69, 1.047), (.61, 1.16), (.55, 1.205), (.30, 1.242), (0, 1.251)],
    -1.20: [(.77, .933), (.735, .995), (.69, 1.06), (.60, 1.135), (.31, 1.183), (0, 1.195)],
    -1.42: [(.785, .942), (.776, .947), (.765, .952, "k"), (.645, 1.045), (.33, 1.10), (0, 1.112)],
    -1.72: [(.79, .95), (.775, .955), (.755, .96), (.69, .972, "k"), (.36, .984, "k"), (0, .99, "k")],
}


def lower_section(w, zb, z4, zs, si):
    return [(0, zb), (w - .25, zb), (w - .087, zb + .037), (w - .024, zb + .135), (w, z4),
            (w - .022, zs - .125), (w - si, zs)]


SECTIONS = {y: lower_section(*LOWER[y]) + UPPER[y] for y in LOWER}
# Where each point meets the centreline at the nose and tail: (y, z, superellipse power).
# Read top to bottom (12 down to 0), each list is the centreline profile of the nose or tail
# and must stay convex, or the hood and deck dimple where they meet it.
NOSE = [(2.05, .16, 2.2), (2.16, .165, 2.2), (2.235, .205, 2.3), (2.28, .29, 2.4), (2.29, .37, 2.4),
        (2.275, .445, 2.4), (2.25, .495, 2.3), (2.22, .535, 2.2), (2.19, .567, 2.1), (2.155, .595, 2.0),
        (2.11, .622, 2.0), (2.06, .645, 2.0), (2.00, .665, 2.0)]
TAIL = [(-2.03, .335, 2.7), (-2.14, .345, 2.7), (-2.222, .400, 2.7), (-2.238, .50, 2.7), (-2.205, .62, 2.7),
        (-2.215, .80, 2.7), (-2.229, .885, 2.7), (-2.226, .92, 2.7), (-2.222, .945, 2.7),
        (-2.215, .962, 2.7), (-2.205, .975, 2.7), (-2.19, .982, 2.7), (-2.17, .985, 2.7)]
SEG = [3, 2, 3, 4, 4, 3, 3, 3, 3, 2, 5, 6]   # samples between point k and k+1

K = []
for k in range(13):
    xs = [(y, s[k][0]) + s[k][2:] for y, s in SECTIONS.items()]
    zs = [(y, s[k][1]) + s[k][2:] for y, s in SECTIONS.items()]
    zs += [(NOSE[k][0], NOSE[k][1]), (TAIL[k][0], TAIL[k][1])]
    K.append(dict(fx=Smooth(xs), fz=Smooth(zs), nose=(NOSE[k][0], NOSE[k][2]), tail=(TAIL[k][0], TAIL[k][2])))


def end_point(k, zone, t):
    """Point k a fraction t of the way along its curl-in towards the centreline."""
    p = K[k]
    y0, (yend, power) = (Y_NOSE0, p["nose"]) if zone == "nose" else (Y_TAIL0, p["tail"])
    y = y0 + (yend - y0) * t
    x = p["fx"](y0) * (1 - t ** power) ** (1 / power) if t < 1 else 0.0
    return Vector((x, y, p["fz"](y)))


def _arc_tables(n=400):
    """Per point and end: t at equal steps of arc length, so end stations are evenly spaced."""
    for k, p in enumerate(K):
        for zone in ("nose", "tail"):
            ts = [i / n for i in range(n + 1)]
            pts = [end_point(k, zone, t) for t in ts]
            acc = [0.0]
            for a, b in zip(pts, pts[1:]):
                acc.append(acc[-1] + (b - a).length)
            p[zone + "_arc"] = Smooth([(a / acc[-1], t) for a, t in zip(acc, ts)][::4])


_arc_tables()


def point(k, zone, s):
    """Control point k at station s: main zone s is y; end zones s is 0..1 of arc towards the tip."""
    p = K[k]
    if zone == "main":
        return Vector((p["fx"](s), s, p["fz"](s)))
    return end_point(k, zone, min(1.0, max(0.0, p[zone + "_arc"](s))) if s < 1 else 1.0)


def stations():
    """(zone, s, u) per station; u is the main-zone y used to place glass."""
    ys = set()
    n = int((Y_NOSE0 - Y_TAIL0) / 0.035)
    for i in range(n + 1):
        ys.add(round(Y_TAIL0 + (Y_NOSE0 - Y_TAIL0) * i / n, 4))
    for y in (Y_COWL, Y_HEADER, Y_ROOF_REAR, Y_DECK, Y_DLO_REAR, *Y_B):
        ys = {v for v in ys if abs(v - y) > 0.012}
        ys.add(y)
    out = [("tail", s / 14, Y_TAIL0 - 1) for s in range(14, 0, -1)]
    out += [("main", y, y) for y in sorted(ys)]
    out += [("nose", s / 16, Y_NOSE0 + 1) for s in range(1, 17)]
    return out


def half_ring(zone, s):
    """Dense half section from bottom centre to top centre, with the control index of each sample."""
    P = [point(k, zone, s) for k in range(13)]
    mirror = lambda v: Vector((-v.x, v.y, v.z))
    ext = [mirror(P[1])] + P + [mirror(P[11])]
    pts, kidx = [], []
    for k in range(12):
        seg = catmull(ext[k], ext[k + 1], ext[k + 2], ext[k + 3], SEG[k])
        pts += seg
        kidx += [k] * len(seg)
    pts.append(P[12])
    kidx.append(12)
    if zone != "main" and s >= 1:
        for v in pts:
            v.x = 0.0
    pts[0].x = 0.0
    pts[-1].x = 0.0
    return pts, kidx


def face_kind(u, k):
    """Which surface a face is: 'paint', 'glass' or 'trim', from its station and section interval."""
    if k in (0, 1):
        return "trim"
    if k in (7, 8) and Y_DLO_REAR < u < Y_COWL:
        return "trim" if Y_B[1] < u < Y_B[0] else "glass"
    if k in (10, 11) and (Y_HEADER < u < Y_COWL or Y_DECK < u < Y_ROOF_REAR):
        return "glass"
    return "paint"


def build_shell(M):
    st = stations()
    rings, kidx = [], None
    for zone, s, u in st:
        pts, kidx = half_ring(zone, s)
        rings.append(pts)
    R = len(rings[0])
    verts, faces, fm = [], [], []
    ring_len = 2 * R - 2
    for pts in rings:
        verts += pts + [Vector((-v.x, v.y, v.z)) for v in reversed(pts[1:-1])]
    kinds = {"paint": 0, "glass": 1, "trim": 2}
    for j in range(len(rings) - 1):
        u = (st[j][2] + st[j + 1][2]) / 2
        for i in range(ring_len):
            i2 = (i + 1) % ring_len
            a, b = j * ring_len + i, (j + 1) * ring_len + i
            faces.append((a, b, b - i + i2, a - i + i2))
            k = kidx[i] if i < R - 1 else kidx[ring_len - i - 1]
            fm.append(kinds[face_kind(u, k)])
    ob = mesh_object("body", verts, faces, [M["paint"], M["glass"], M["trim"]], fm, smooth=False)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.remove_doubles(bm, verts=[v for v in bm.verts if abs(v.co.x) < 1e-9], dist=1e-6)
    bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=1e-7)
    # Where the hood and deck centrelines meet the nose and tail profiles the grid folds
    # into a pole; relax the surface around it.
    for zone in ("nose", "tail"):
        pole = end_point(12, zone, 1.0)
        for it in range(10):
            near = [v for v in bm.verts if (v.co - pole).length < 0.15 * (1 - it / 12)]
            bmesh.ops.smooth_vert(bm, verts=near, factor=0.5, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    bm.to_mesh(ob.data)
    bm.free()
    return ob


def wells(M):
    """One cylinder per wheel, from the wheel's inner side outwards."""
    cutters = []
    for y, z, r in ((AXLE_F, TIRE_F["radius"], ARCH[0]), (AXLE_R, TIRE_R["radius"], ARCH[1])):
        for side in (1, -1):
            c = prism(circle(r, 72), (side * 0.86, y, z), (0, 1, 0), (0, 0, 1), (1, 0, 0), 0.3)
            c.data.materials.append(M["trim"])
            cutters.append(c)
    return cutters


def intake(M):
    """The wide mouth in the lower nose."""
    c = prism(rounded_rect(1.12, 0.13, 0.055), (0, 2.32, 0.268), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.17)
    c.data.materials.append(M["trim"])
    return c


def build(M):
    """The painted shell with wheel wells and intake cut, and an untouched copy to cut lenses from."""
    ob = build_shell(M)
    ref = copy_object(ob, "ref")
    for c in wells(M) + [intake(M)]:
        boolean(ob, c)
    shade(ob, 50)
    shade(ref, 50)
    return ob, ref
