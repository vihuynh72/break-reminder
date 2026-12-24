"""The body shell, lofted from nose to tail as coupe90's is (see coupe90/body.py).

Each cross-section is a chain of 13 control points from the bottom centre, up
the right side, over to the top centre (k = 0..12):

    0 bottom centre   1 floor edge   2 rocker   3 skirt   4 widest
    5 character line   6 shoulder   7 glass base   8 side glass middle
    9 side glass top   10 roof edge   11 roof middle   12 top centre

On the hood and the deck, 7..12 lie across the panel. Every point follows a
smooth path along the car through the key sections. Round each end every
point first turns its corner, then crosses the face to the centreline, so the
faces stand upright, the corners stay tight and the hood and deck keep an
even grid up to their edges.
"""
import math

import bmesh
from mathutils import Vector

from kit.common import Smooth, boolean, catmull, circle, copy_object, mesh_object, prism, shade
from layout import AXLE_F, AXLE_R, TIRE

Y_NOSE0, Y_TAIL0 = 2.04, -2.12         # where the ends start curling in
Y_COWL, Y_HEADER = 1.00, 0.27          # windshield bottom and top
Y_ROOF_REAR, Y_DECK = -0.88, -1.36     # rear glass top and bottom
Y_B = (-0.42, -0.49)                   # B-pillar strip
ARCH_R = 0.364

# Lower body: widest half width, floor z, widest z, character line z, shoulder z,
# shoulder inset. The arches flare out past the doors.
LOWER = {
    2.04: (.872, .205, .46, .698, .775, .040),
    1.80: (.892, .175, .47, .725, .840, .052),
    1.3325: (.8925, .168, .47, .730, .880, .055),
    0.93: (.890, .165, .47, .728, .900, .052),
    0.80: (.872, .165, .47, .722, .905, .036),
    0.0: (.870, .165, .47, .720, .912, .035),
    -0.80: (.875, .165, .47, .724, .930, .036),
    -0.93: (.891, .166, .47, .730, .936, .046),
    -1.3325: (.8925, .170, .48, .738, .944, .050),
    -1.80: (.890, .225, .49, .745, .950, .050),
    -2.12: (.874, .285, .50, .748, .952, .045),
}
UPPER = {
    2.04: [(.79, .826), (.70, .827), (.60, .832), (.42, .838), (.27, .850), (0, .854)],
    1.80: [(.80, .846), (.71, .847), (.61, .852), (.42, .858), (.27, .870), (0, .874)],
    1.3325: [(.80, .876), (.71, .877), (.62, .882), (.43, .888), (.28, .901), (0, .905)],
    1.00: [(.79, .916, "k"), (.72, .917, "k"), (.655, .922, "k"), (.61, .926, "k"), (.32, .938, "k"), (0, .942, "k")],
    0.27: [(.800, .940), (.745, 1.10), (.685, 1.262), (.625, 1.313), (.33, 1.350), (0, 1.358)],
    -0.10: [(.800, .945), (.746, 1.11), (.690, 1.276), (.630, 1.333), (.33, 1.356), (0, 1.360)],
    -0.45: [(.806, .950), (.752, 1.11), (.696, 1.272), (.636, 1.328), (.33, 1.350), (0, 1.354)],
    -0.88: [(.818, .962), (.772, 1.085), (.722, 1.218), (.652, 1.288), (.34, 1.308), (0, 1.313)],
    -1.36: [(.828, .975), (.80, .984), (.77, .990), (.68, .995, "k"), (.35, .999, "k"), (0, 1.0, "k")],
    -1.80: [(.832, .985), (.80, .990), (.77, .995), (.68, 1.000), (.35, 1.003), (0, 1.005)],
    -2.12: [(.822, .990), (.79, .995), (.76, 1.000), (.67, 1.004), (.35, 1.007), (0, 1.009)],
}


def lower_section(w, zb, z4, z5, zs, si):
    return [(0, zb), (w - .22, zb), (w - .06, zb + .018), (w - .014, zb + .10), (w, z4), (w - .004, z5),
            (w - si, zs)]


# Points 0..6 follow the lower keys, 7..12 the upper ones.
SECTIONS = [{y: lower_section(*v) for y, v in LOWER.items()}, {y: [None] * 7 + v for y, v in UPPER.items()}]
# Where each point meets the centreline at the nose and tail: (y, z, bow), bow being how far
# the face stands forward at the centre of how it would stand at the corners.
# Read top to bottom (12 down to 0) each list is the centreline profile.
NOSE = [(2.13, .200, .02), (2.20, .200, .03), (2.252, .222, .03), (2.272, .300, .03), (2.270, .460, .03),
        (2.258, .620, .03), (2.236, .700, .03), (2.208, .780, .02), (2.192, .808, .008), (2.184, .818, .008),
        (2.178, .826, .008), (2.172, .832, .008), (2.168, .836, .0)]
TAIL = [(-2.24, .315, .02), (-2.29, .315, .02), (-2.318, .342, .02), (-2.330, .380, .02), (-2.330, .520, .02),
        (-2.310, .690, .02), (-2.280, .760, .02), (-2.272, .880, .02), (-2.266, .945, .02),
        (-2.260, .972, .02), (-2.252, .988, .02), (-2.244, .996, .015), (-2.236, 1.0, .0)]
CORNER = 0.22                                # largest plan radius of the corners, m
SEG = [2, 2, 2, 3, 3, 3, 3, 3, 3, 2, 4, 5]   # samples between point k and k+1
STEP = 0.04                                  # main-zone station spacing, m
# Stations round each end: first every point turns its corner, then crosses the face.
N_CORNER, N_FACE = 10, 18

K = []
for k in range(13):
    keys = SECTIONS[k > 6].items()
    xs = [(y, s[k][0]) + s[k][2:] for y, s in keys]
    zs = [(y, s[k][1]) + s[k][2:] for y, s in keys]
    zs += [(NOSE[k][0], NOSE[k][1]), (TAIL[k][0], TAIL[k][1])]
    K.append(dict(fx=Smooth(xs), fz=Smooth(zs), nose=NOSE[k], tail=TAIL[k]))


def end_point(k, zone, s):
    """Point k a fraction s of the way round its end: along the side and round the corner
    over the first part of s, then across the face to the centreline."""
    p = K[k]
    y0, (yf, _, bow) = (Y_NOSE0, p["nose"]) if zone == "nose" else (Y_TAIL0, p["tail"])
    sign = 1 if zone == "nose" else -1
    w = p["fx"](y0)
    depth = abs(yf - y0) - bow
    r = min(depth, w, CORNER)
    side = depth - r
    split = N_CORNER / (N_CORNER + N_FACE)
    if s <= split:
        d = s / split * (side + r * math.pi / 2)
        if d <= side:
            x, along = w, d
        else:
            a = (d - side) / r
            x, along = w - r + r * math.cos(a), side + r * math.sin(a)
    else:
        f = w - r
        x = f * (1 - (s - split) / (1 - split))
        along = depth + bow * (1 - (x / f) ** 2 if f > 0 else 1)
    y = y0 + sign * along
    return Vector((x if s < 1 else 0.0, y, p["fz"](y)))


def point(k, zone, s):
    """Control point k at station s: main zone s is y; end zones s is 0..1 round the end."""
    p = K[k]
    if zone == "main":
        return Vector((p["fx"](s), s, p["fz"](s)))
    return end_point(k, zone, s)


def stations():
    """(zone, s, u) per station; u is the main-zone y used to place glass."""
    ys = set()
    n = int((Y_NOSE0 - Y_TAIL0) / STEP)
    for i in range(n + 1):
        ys.add(round(Y_TAIL0 + (Y_NOSE0 - Y_TAIL0) * i / n, 4))
    for y in (Y_COWL, Y_HEADER, Y_ROOF_REAR, Y_DECK, *Y_B):
        ys = {v for v in ys if abs(v - y) > 0.01}
        ys.add(y)
    n = N_CORNER + N_FACE
    out = [("tail", s / n, Y_TAIL0 - 1) for s in range(n, 0, -1)]
    out += [("main", y, y) for y in sorted(ys)]
    out += [("nose", s / n, Y_NOSE0 + 1) for s in range(1, n + 1)]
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


def quarter_glass_rear(z):
    """y of the quarter window's rear edge at height z: it leans forward with the C-pillar."""
    return -0.98 + (z - 0.965) / (1.24 - 0.965) * 0.24


def face_kind(u, k, c, n):
    """Which surface a face is: 'paint', 'glass' or 'trim', from its station, section interval,
    centre and normal. Where the side glass runs out at the cowl its faces lie flat, and glass
    there would face the driver's eye, so they are trim."""
    if k in (0, 1):
        return "trim"
    if k in (7, 8) and quarter_glass_rear(c.z) < u < Y_COWL:
        flat = abs(n.z) > 0.8 * n.length
        return "trim" if Y_B[1] < u < Y_B[0] or flat else "glass"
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
            f = (a, b, b - i + i2, a - i + i2)
            faces.append(f)
            k = kidx[i] if i < R - 1 else kidx[ring_len - i - 1]
            c = sum((verts[v] for v in f), Vector()) / 4
            n = (verts[f[2]] - verts[f[0]]).cross(verts[f[3]] - verts[f[1]])
            fm.append(kinds[face_kind(u, k, c, n)])
    ob = mesh_object("body", verts, faces, [M["paint"], M["glass"], M["trim"]], fm, smooth=False)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.remove_doubles(bm, verts=[v for v in bm.verts if abs(v.co.x) < 1e-9], dist=1e-6)
    bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=1e-7)
    bm.to_mesh(ob.data)
    bm.free()
    return ob


def wells(M):
    """One cylinder per wheel, from the wheel's inner side outwards."""
    cutters = []
    for y in (AXLE_F, AXLE_R):
        for side in (1, -1):
            c = prism(circle(ARCH_R, 72), (side * 0.86, y, TIRE["radius"]), (0, 1, 0), (0, 0, 1), (1, 0, 0), 0.3)
            c.data.materials.append(M["trim"])
            cutters.append(c)
    return cutters


def build(M, cutters=()):
    """The painted shell with wheel wells and the given openings cut, and an untouched copy."""
    ob = build_shell(M)
    ref = copy_object(ob, "ref")
    for c in wells(M) + list(cutters):
        boolean(ob, c)
    shade(ob, 50)
    shade(ref, 50)
    return ob, ref
