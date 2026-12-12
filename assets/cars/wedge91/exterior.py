"""Exterior details: the wing between the rear fenders, the intakes, shut lines,
lamp lids, trim strips, wipers and exhausts."""
import math

from mathutils import Matrix, Vector

from common import closed_mesh, lathe, loft, mirror_x, patch, prism, rounded_rect, surface_frame
from details import airfoil, slab
from mirrors import arm
from rims import rounded

X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
# Shut lines: width and lift off the paint, enough that they stay unbroken from the chase view.
LINE, SHUT = 0.0045, 0.001


def cutters(M):
    """Shapes cut into the closed shell before its floor is dropped: the front mouth
    and the scoops behind the doors."""
    mouth = prism(rounded_rect(0.98, 0.105, 0.035, 4), (0, 2.25, 0.265), X, Z, Y, 0.26)
    scoop = [(-0.555, 0.405), (-0.555, 0.645), (-0.66, 0.63), (-0.79, 0.55), (-0.80, 0.45), (-0.74, 0.41)]
    out = []
    for c in (mouth,):
        c.data.materials.append(M["trim"])
        out.append(c)
    for side in (1, -1):
        c = prism(rounded([(y, z) for y, z in scoop], 2), (side * 1.0, 0, 0), Y, Z, X, 0.155)
        c.data.materials.append(M["trim"])
        out.append(c)
    return out


def wing(M):
    """The blade that bridges the rear fenders, its ends sunk into them."""
    foil = airfoil(12, 0.13)
    secs = []
    n = 24
    for i in range(n + 1):
        x = -0.77 + 1.54 * i / n
        e = abs(x) / 0.77
        chord = 0.215 - 0.015 * e ** 3
        z = 0.947 - 0.04 * e ** 5            # the ends drop into the fenders
        y0 = -2.02 - 0.012 * e ** 2
        a = math.radians(-5)
        secs.append([(x, y0 - c * chord * math.cos(a), z + t * chord - c * chord * math.sin(a))
                     for c, t in foil])
    w = loft("wing", secs, [M["paint"]], caps=True, sharp_angle=50)
    # The high stop lamp along the blade's trailing edge.
    stop = patch(w, prism(rounded_rect(0.34, 0.03, 0.01, 3), (0, -2.3, 0.962), X, Z, Y, 0.09), "chmsl",
                 M["brake_lamp"], 0.0008)
    assert stop.data.polygons, "the stop lamp missed the wing"
    return w, stop


def ribbon(pts, normals, depth=0.015, w=0.0045):
    """Thin closed band along a polyline, across it in the plane normal to each point's normal,
    extruded +-depth along the normals."""
    pts, normals = [Vector(p) for p in pts], [Vector(n).normalized() for n in normals]
    side = []
    for i, (p, n) in enumerate(zip(pts, normals)):
        t = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
        side.append(n.cross(t).normalized() * w / 2)
    N = len(pts)
    verts = [p + s * k + n * d for d in (-depth, depth) for k in (-1, 1) for p, s, n in zip(pts, side, normals)]
    faces = []
    for i in range(N - 1):
        for a, b in ((0, N), (2 * N, 3 * N), (0, 2 * N), (N, 3 * N)):
            faces.append((a + i, a + i + 1, b + i + 1, b + i))
    faces += [(0, N, 3 * N, 2 * N), (N - 1, 2 * N - 1, 4 * N - 1, 3 * N - 1)]
    return closed_mesh("ribbon", verts, faces, [])


def down(ref, x, y):
    """The top surface under (x, y): (point, normal), or None."""
    ok, p, n, _ = ref.ray_cast(Vector((x, y, 3.0)), Vector((0, 0, -1)))
    return (p, n) if ok else None


def nose_edge(ref, x):
    """How far forward the hood's top runs at x, before the nose turns down."""
    y = 1.6
    while y < 2.3:
        hit = down(ref, x, y)
        if hit is None or hit[1].z < 0.8:
            return y
        y += 0.004
    return y


def ring(outline_out, outline_in, origin, u, v, n, depth, name="ring"):
    """Closed band between two outlines of equal length, extruded +-depth along n."""
    o, u, v, n = Vector(origin), Vector(u), Vector(v), Vector(n)
    N = len(outline_out)
    verts = []
    for d in (-depth, depth):
        verts += [o + u * a + v * b + n * d for a, b in outline_out]
        verts += [o + u * a + v * b + n * d for a, b in outline_in]
    faces = []
    for i in range(N):
        i2 = (i + 1) % N
        lo_o, lo_i, hi_o, hi_i = 0, N, 2 * N, 3 * N
        faces += [(lo_o + i, lo_o + i2, hi_o + i2, hi_o + i), (lo_i + i2, lo_i + i, hi_i + i, hi_i + i2),
                  (lo_o + i2, lo_o + i, lo_i + i, lo_i + i2), (hi_o + i, hi_o + i2, hi_i + i2, hi_i + i)]
    return closed_mesh(name, verts, faces, [])


def outline_cut(ref, w, h, r, frame, M, name, lw=0.0045):
    """A shut line round a rounded rectangle on the body; frame is (point, normal, u, v)."""
    p, n, u, v = frame
    c = ring(rounded_rect(w + lw, h + lw, r + lw / 2, 5), rounded_rect(w - lw, h - lw, r - lw / 2, 5), p, u, v, n,
             0.06)
    return patch(ref, c, name, M["trim"], SHUT)


def shut_lines(ref, M):
    # The front lid: back from the cowl between the lamp lids, and across just behind the nose's edge.
    xs = [0.468 * (1 - i / 10) for i in range(11)]
    front = [(x, nose_edge(ref, x) - 0.03) for x in xs]
    plan = ([(0.468, 0.80 + (front[0][1] - 0.80) * i / 14) for i in range(14)] + front
            + [(-x, y) for x, y in reversed(front[:-1])]
            + [(-0.468, 0.80 + (front[0][1] - 0.80) * i / 14) for i in range(13, -1, -1)])
    hits = [down(ref, x, y) for x, y in plan]
    front_lid = ribbon([h[0] for h in hits], [h[1] for h in hits])
    right = [
        slab((1.0, 0.875, 0.23), (1.0, 0.835, 0.79), X, 0.22, LINE),    # door front
        slab((1.0, -0.525, 0.23), (1.0, -0.545, 0.89), X, 0.22, LINE),  # door rear
        slab((0.9, -0.525, 0.235), (0.9, 0.875, 0.235), X, 0.35, LINE),  # door bottom
        slab((0.64, -0.82, 1.0), (0.64, -2.2, 0.9), Z, 0.3, LINE),      # engine lid side
    ]
    across = [
        front_lid,
        slab((-0.50, 2.3, 0.455), (0.50, 2.3, 0.455), Y, 0.5, LINE),    # bumper top, front
        slab((-0.86, -2.6, 0.648), (0.86, -2.6, 0.648), Y, 0.5, LINE),  # bumper top, rear
    ]
    out = []
    for i, c in enumerate(right + across):
        p = patch(ref, c, f"shut_{i}", M["trim"], SHUT)
        out.append(p)
        if i < len(right):
            out.append(mirror_x(p, p.name + "_l"))
    # The headlamp lids on the fender tops.
    p, n = down(ref, 0.63, 1.655)
    u = Vector(Y).cross(n).normalized()
    lid = outline_cut(ref, 0.29, 0.28, 0.03, (p, n, u, n.cross(u)), M, "lid")
    out += [lid, mirror_x(lid, "lid_l")]
    fuel = outline_cut(ref, 0.10, 0.095, 0.015, surface_frame(ref, (-2.0, -0.92, 0.74), (1, 0, 0)), M, "fuel")
    return out + [fuel]


def trim(ref, M):
    """Black chin and rear valance, the rubbing strip along the sides, door handles."""
    chin = patch(ref, prism(rounded_rect(2.0, 0.6, 0.05), (0, 2.0, 0.15), X, Y, Z, 0.045), "chin", M["trim"],
                 0.0012)
    # The dark band across the lower front that holds the mouth and the fog lamps.
    band = patch(ref, prism(rounded_rect(1.56, 0.13, 0.05, 4), (0, 2.4, 0.27), X, Z, Y, 0.55), "front_band",
                 M["trim"], 0.0012)
    valance = patch(ref, prism(rounded_rect(2.0, 0.5, 0.05), (0, -2.2, 0.225), X, Y, Z, 0.085), "valance",
                    M["trim"], 0.0012)
    strip = patch(ref, prism(rounded_rect(1.34, 0.016, 0.007, 3), (1.0, 0.18, 0.395), Y, Z, X, 0.25), "strip",
                  M["trim"], 0.0014)
    p, n, u, v = surface_frame(ref, (2.0, -0.43, 0.80), (-1, 0, 0))
    handle = patch(ref, prism(rounded_rect(0.11, 0.028, 0.012, 3), p, u, v, n, 0.1), "handle", M["satin"], 0.0012)
    return [chin, band, valance, strip, mirror_x(strip, "strip_l"), handle, mirror_x(handle, "handle_l")]


def slats(M):
    """A bar across the front mouth, and the scoops' grilles."""
    bar = prism(rounded_rect(0.94, 0.012, 0.004, 2), (0, 2.03, 0.265), X, Z, Y, 0.02, "slat", [M["satin"]])
    return [bar]


def exhaust(M):
    """Oval tips under the rear valance."""
    prof = [(0.034, -2.10), (0.034, -2.215), (0.037, -2.228), (0.042, -2.224), (0.043, -2.20), (0.043, -2.08)]
    tip = lathe("exhaust", prof, 28, [M["tip"]], axis="Y")
    inner = lathe("exhaust_in", [(0.0, -2.14), (0.034, -2.14)], 28, [M["trim"]], axis="Y")
    for o in (tip, inner):
        o.data.transform(Matrix.Translation((0.60, 0, 0.215)) @ Matrix.Scale(0.62, 4, Z))
    return [tip, inner, mirror_x(tip, "exhaust_l"), mirror_x(inner, "exhaust_in_l")]


def wipers(M):
    """Two wipers parked along the foot of the windscreen."""
    out = []
    for x0, x1 in ((-0.46, 0.06), (0.14, 0.62)):
        out.append(arm((x0, 0.775, 0.806), (x1, 0.765, 0.812), 0.012, 0.014, M["trim"], "wiper"))
    return out


def build(ref, M):
    """(wing, lights_brake parts, parts that join the body)"""
    w, stop = wing(M)
    return w, [stop], shut_lines(ref, M) + trim(ref, M) + slats(M) + exhaust(M) + wipers(M)
