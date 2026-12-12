"""The body shell: a quad cage from nose to tail, closed by a cap at each end
and smoothed by Catmull-Clark subdivision, so every panel is one continuous
curved surface and the edges that must stay crisp are creased.

Each cross-section of the cage is a chain of 17 control points from the
bottom centre, up the right side, over to the top centre (j = 0..16):

    0-4 floor   5 floor edge   6 rocker   7 sill   8 widest   9 upper side
    10 below the shoulder   11 shoulder   12 belt   13 roof rail outside
    14 roof rail inside   15 roof   16 top centre

Ahead of the windscreen and behind the canopy, 12..16 lie across the
fenders, the hood and the deck. Each point runs along the car through the
key sections below. At the nose and the tail the side points 5..11 turn in
to the centre line, each on a superellipse in plan (one level of the front
or rear face); the cap of quads between them is that face, and its top and
bottom edges are where the hood (or deck) and floor points end. The left
half is the mirror image.
"""
import math

import bmesh
from mathutils import Vector

from common import Smooth, apply_modifiers, boolean, circle, copy_object, mesh_object, prism, shade
from layout import AXLE_F, AXLE_R, TIRE_F, TIRE_R

# Glass and canopy edges along the car.
Y_COWL, Y_HEADER = 0.80, 0.20          # windscreen bottom and top
Y_ROOF_REAR, Y_GLASS_END = -0.42, -0.80  # the hatch over the engine: top and bottom
Y_DLO_FRONT, Y_DLO_REAR = 0.74, -0.42  # side glass
Y_SAIL_END = -0.80                     # where the canopy's black sides end on the deck

# Key sections: y -> points 5..16 as (x, z). The floor points 0..4 lie evenly under point 5.
SECTIONS = {
    # Ahead of the windscreen 12 is the crest of a fender, standing proud of the hood (14..16).
    1.45: [(.72, .16), (.81, .205), (.866, .305), (.884, .43), (.868, .535), (.845, .605), (.80, .66),
           (.72, .695), (.60, .688), (.50, .66), (.255, .652), (0, .651)],
    1.265: [(.74, .16), (.84, .21), (.886, .32), (.898, .45), (.888, .57), (.855, .66), (.805, .712),
            (.725, .742), (.60, .732), (.50, .703), (.26, .696), (0, .695)],
    Y_COWL: [(.77, .155), (.84, .21), (.88, .32), (.893, .46), (.885, .60), (.865, .70), (.825, .755),
             (.765, .787), (.712, .80), (.672, .806), (.35, .786), (0, .782)],
    0.45: [(.78, .155), (.845, .21), (.882, .32), (.895, .47), (.887, .62), (.865, .73), (.83, .775),
           (.78, .80), (.672, .955), (.625, .968), (.32, .99), (0, .995)],
    Y_HEADER: [(.78, .155), (.847, .21), (.884, .32), (.896, .47), (.888, .63), (.866, .745), (.832, .79),
               (.785, .815), (.628, 1.078), (.57, 1.11), (.30, 1.14), (0, 1.145)],
    -0.15: [(.78, .155), (.85, .21), (.887, .32), (.900, .475), (.892, .64), (.87, .765), (.836, .80),
            (.79, .825), (.612, 1.112), (.54, 1.146), (.285, 1.17), (0, 1.175)],
    # Behind the roof the rear glass falls to the deck between black sails (12, 13).
    Y_ROOF_REAR: [(.785, .156), (.852, .212), (.89, .322), (.904, .478), (.896, .643), (.873, .772),
                  (.838, .815), (.793, .84), (.625, 1.095), (.552, 1.13), (.29, 1.152), (0, 1.157)],
    -0.61: [(.792, .16), (.858, .216), (.895, .326), (.908, .48), (.90, .642), (.878, .786), (.843, .84),
            (.797, .87), (.672, 1.0), (.593, 1.025), (.305, 1.043), (0, 1.048)],
    Y_GLASS_END: [(.80, .163), (.862, .222), (.899, .33), (.912, .48), (.904, .635), (.883, .775),
                  (.848, .87), (.80, .912), (.70, .935), (.615, .944), (.315, .951), (0, .953)],
    -1.265: [(.80, .17), (.865, .23), (.90, .335), (.913, .48), (.906, .62), (.885, .755), (.848, .86),
             (.802, .905), (.715, .926), (.62, .932), (.32, .936), (0, .937)],
    -1.75: [(.78, .19), (.855, .245), (.894, .345), (.906, .48), (.90, .615), (.882, .74), (.85, .845),
            (.808, .898), (.73, .91), (.63, .91), (.32, .912), (0, .912)],
}
# The levels of the front and rear faces, bottom to top, one per side point 5..11:
# where the turn starts (x, y, z), where it meets the centre line (y, z), and the
# superellipse's power (higher is squarer in plan).
NOSE = [((.64, 1.80, .15), (2.04, .15), 2.8), ((.80, 1.78, .20), (2.10, .19), 3.1),
        ((.85, 1.76, .30), (2.125, .30), 3.3), ((.865, 1.75, .42), (2.13, .42), 3.3),
        ((.858, 1.76, .53), (2.115, .51), 3.3), ((.835, 1.78, .60), (2.09, .58), 3.1),
        ((.79, 1.80, .655), (2.06, .625), 2.8)]
TAIL = [((.72, -1.98, .20), (-2.17, .20), 3.0), ((.82, -2.00, .245), (-2.24, .24), 3.2),
        ((.875, -2.02, .34), (-2.29, .34), 3.5), ((.895, -2.03, .47), (-2.30, .47), 3.8),
        ((.89, -2.03, .60), (-2.295, .60), 3.8), ((.875, -2.03, .72), (-2.27, .72), 3.8),
        ((.85, -2.03, .935), (-2.235, .872), 3.5)]
# Angle round each level, from the side (0) to the centre line (pi/2), of the cap's
# columns from the centre outwards; the hood or deck points 16..11 and the floor
# points 0..5 end on these.
NOSE_ANGLES = [math.pi / 2, 1.20, 0.85, 0.62, 0.33, 0.0]
TAIL_ANGLES = [math.pi / 2, 1.35, 1.10, 0.85, 0.45, 0.0]
FLOOR, TOP, A, B = 5, 16, 10, 6          # cap grid: A quads across, B up

Y_MAIN = (-1.80, 1.45)                  # every point shares the stations between these
STEP = 0.17
END_STATIONS = 4


def level_point(levels, r, angle):
    """The point at angle round level r of the nose or tail."""
    (xs, ys, zs), (yt, zt), p = levels[r]
    c, s = math.cos(angle), math.sin(angle)
    x = xs * c ** (2 / p) if c > 0 else 0.0
    y = ys + (yt - ys) * s ** (2 / p)
    z = zt + (zs - zt) * (x / xs) ** (2 if levels is NOSE else 4)
    return Vector((x, y, z))


def end_point(j, zone):
    """Where point j ends at the nose or the tail."""
    levels, angles = (NOSE, NOSE_ANGLES) if zone == "nose" else (TAIL, TAIL_ANGLES)
    if j <= FLOOR:
        return level_point(levels, 0, angles[j])
    if j <= 11:
        return Vector(levels[j - FLOOR][0])
    return level_point(levels, B, angles[TOP - j])


def _rows():
    rows = []
    for j in range(TOP + 1):
        k = max(j, FLOOR) - FLOOR
        share = min(j / FLOOR, 1.0)
        keys = [(y, s[k][0] * share, s[k][1]) for y, s in SECTIONS.items()]
        keys += [(e.y, e.x, e.z) for e in (end_point(j, "nose"), end_point(j, "tail"))]
        rows.append(dict(fx=Smooth([(y, x) for y, x, _ in keys]), fz=Smooth([(y, z) for y, _, z in keys]),
                         nose=end_point(j, "nose"), tail=end_point(j, "tail")))
    return rows


ROWS = _rows()


def stations():
    """(zone, value) per station from tail to nose: the main zone's value is y, the ends' 0..1 to the tip."""
    feats = [Y_COWL, Y_HEADER, Y_ROOF_REAR, Y_GLASS_END, Y_DLO_FRONT, Y_DLO_REAR, Y_SAIL_END, -0.15,
             AXLE_F, AXLE_R]
    n = round((Y_MAIN[1] - Y_MAIN[0]) / STEP)
    ys = [Y_MAIN[0] + (Y_MAIN[1] - Y_MAIN[0]) * i / n for i in range(n + 1)]
    for f in sorted(set(feats)):
        ys = [y for y in ys if abs(y - f) > STEP * 0.35]
        ys.append(f)
    out = [("tail", 1 - i / END_STATIONS) for i in range(END_STATIONS)]
    out += [("main", y) for y in sorted(ys)]
    out += [("nose", i / END_STATIONS) for i in range(1, END_STATIONS + 1)]
    return out


def half_ring(zone, s):
    """The 17 points of one station, bottom centre to top centre."""
    pts = []
    for j, r in enumerate(ROWS):
        if zone == "main":
            y = s
        else:
            y0 = Y_MAIN[1] if zone == "nose" else Y_MAIN[0]
            y = y0 + (r[zone].y - y0) * s
        if zone != "main" and s >= 1:
            pts.append(r[zone].copy())
        else:
            pts.append(Vector((r["fx"](y), y, r["fz"](y))))
    pts[0].x = pts[-1].x = 0.0
    return pts


def face_kind(y, j):
    """Material of the cage face between rows j and j+1 around station y."""
    if j < FLOOR:
        return "trim"
    if j == 12:
        if Y_DLO_REAR < y < Y_DLO_FRONT:
            return "glass"
        if Y_SAIL_END < y <= Y_DLO_REAR:
            return "canopy"
    if j == 13 and Y_SAIL_END < y < Y_COWL:
        return "canopy"
    if j in (14, 15):
        if Y_HEADER < y < Y_COWL:
            return "glass"
        # The roof and the heavily tinted hatch over the engine read as one black canopy.
        if Y_GLASS_END < y <= Y_HEADER:
            return "canopy"
    return "paint"


def cap(zone):
    """The (A + 1) x (B + 1) grid of the front or rear face, columns left to right, rows bottom to top."""
    levels, angles = (NOSE, NOSE_ANGLES) if zone == "nose" else (TAIL, TAIL_ANGLES)
    grid = {}
    half = A // 2
    for c in range(A + 1):
        for r in range(B + 1):
            p = level_point(levels, r, angles[abs(c - half)])
            grid[c, r] = Vector((p.x if c >= half else -p.x, p.y, p.z))
    return grid


def build_cage(M):
    st = stations()
    rings = []
    for zone, s in st:
        rings.append(half_ring(zone, s))
    R = TOP + 1
    ring_len = 2 * TOP
    verts, faces, fm = [], [], []
    for pts in rings:
        verts += pts + [Vector((-v.x, v.y, v.z)) for v in reversed(pts[1:-1])]
    kinds = {"paint": 0, "glass": 1, "trim": 2, "canopy": 3}

    def jrow(i):
        return i if i < R - 1 else ring_len - i - 1

    for a in range(len(rings) - 1):
        y = (rings[a][TOP].y + rings[a + 1][TOP].y) / 2
        for i in range(ring_len):
            i2 = (i + 1) % ring_len
            p, q = a * ring_len + i, (a + 1) * ring_len + i
            faces.append((p, q, q - i + i2, p - i + i2))
            fm.append(kinds[face_kind(y, jrow(i))])

    # Caps: map their boundary onto the ring indices of the end stations.
    def ring_index(c, r):
        half = A // 2
        if r == 0:
            j = c - half
            return j if j >= 0 else ring_len + j
        if r == B:
            j = TOP - abs(c - half)
            return j if c >= half else ring_len - j
        return FLOOR + r if c == A else ring_len - (FLOOR + r)

    for zone, a in (("tail", 0), ("nose", len(rings) - 1)):
        grid = cap(zone)
        idx = {}
        for (c, r), p in grid.items():
            if r in (0, B) or c in (0, A):
                idx[c, r] = a * ring_len + ring_index(c, r)
            else:
                idx[c, r] = len(verts)
                verts.append(p)
        for c in range(A):
            for r in range(B):
                f = (idx[c, r], idx[c + 1, r], idx[c + 1, r + 1], idx[c, r + 1])
                faces.append(f if zone == "nose" else f[::-1])
                fm.append(kinds["paint"])
    ob = mesh_object("body", verts, faces, [M["paint"], M["glass"], M["trim"], M["canopy"]], fm, smooth=False)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(ob.data)
    bm.free()
    return ob, rings, ring_len


def crease(ob, rings, ring_len):
    """Crease the cage where the glass meets the body and along the tail's top edge."""
    me = ob.data
    attr = me.attributes.get("crease_edge") or me.attributes.new("crease_edge", "FLOAT", "EDGE")
    want = {}

    def mark(a, b, w):
        want[frozenset((a, b))] = w

    n = len(rings)
    for s in range(n - 1):
        y = (rings[s][TOP].y + rings[s + 1][TOP].y) / 2
        for j, w, lo, hi in ((12, 1.0, Y_SAIL_END, Y_DLO_FRONT), (13, 1.0, Y_SAIL_END, Y_COWL),
                             (14, 0.6, Y_GLASS_END, Y_COWL)):
            if lo < y < hi:
                for jj in (j, ring_len - j):
                    mark(s * ring_len + jj, (s + 1) * ring_len + jj, w)
    # Across the car: windscreen base and header, rear glass ends.
    for s in range(n):
        y = rings[s][TOP].y
        for yy, rows, w in ((Y_COWL, range(12, TOP), 1.0), (Y_HEADER, range(14, TOP), 0.7),
                            (Y_ROOF_REAR, range(14, TOP), 0.7), (Y_GLASS_END, range(12, TOP), 1.0),
                            (Y_DLO_FRONT, range(12, 13), 1.0), (Y_DLO_REAR, range(12, 13), 1.0)):
            if abs(y - yy) < 1e-6:
                for j in rows:
                    mark(s * ring_len + j, s * ring_len + j + 1, w)
                    mark(s * ring_len + (ring_len - j) % ring_len, s * ring_len + (ring_len - j - 1), w)
    # The deck's rear edge, a crisp line over the tail lamps, and the hood's front edge.
    for s, w in ((0, 0.8), (n - 1, 0.7)):
        for j in range(11, TOP):
            mark(s * ring_len + j, s * ring_len + j + 1, w)
            mark(s * ring_len + (ring_len - j) % ring_len, s * ring_len + ring_len - j - 1, w)
    for e in me.edges:
        w = want.get(frozenset(e.vertices))
        if w:
            attr.data[e.index].value = w


def subdivide(ob, levels=2):
    m = ob.modifiers.new("subd", "SUBSURF")
    m.levels = m.render_levels = levels
    m.use_creases = True
    m.use_limit_surface = True
    m.quality = 3
    apply_modifiers(ob)
    return ob


def wells(M):
    """One cylinder per wheel, from the wheel's inner side outwards."""
    cutters = []
    for y, z, r in ((AXLE_F, TIRE_F["radius"], 0.345), (AXLE_R, TIRE_R["radius"], 0.362)):
        for side in (1, -1):
            c = prism(circle(r, 72), (side * 0.85, y, z), (0, 1, 0), (0, 0, 1), (1, 0, 0), 0.27)
            c.data.materials.append(M["trim"])
            cutters.append(c)
    return cutters


def drop_floor(ob, M):
    """The floor under the car is never seen; drop it once the wells are cut."""
    trim = [i for i, m in enumerate(ob.data.materials) if m == M["trim"]]
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    drop = [f for f in bm.faces if f.material_index in trim and f.normal.z < -0.7
            and f.calc_center_median().z < 0.2]
    bmesh.ops.delete(bm, geom=drop, context="FACES")
    bm.to_mesh(ob.data)
    bm.free()


def build(M, cutters=()):
    """The painted shell with its wheel wells and the given shapes cut, and an uncut copy
    to cut lenses and trim from."""
    cage, rings, ring_len = build_cage(M)
    crease(cage, rings, ring_len)
    ob = subdivide(cage)
    ref = copy_object(ob, "ref")
    for c in wells(M) + list(cutters):
        boolean(ob, c)
    drop_floor(ob, M)
    shade(ob, 50)
    return ob, ref
