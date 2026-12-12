"""Cabin trim: roof lining and pillars, door cards, floor, front buckets, the rear
bench, the parcel shelf, belts and sun visors.

The body is single-sided, so from inside it is invisible; every view out of
the cabin must end on one of these surfaces or on glass.
"""
import bmesh
from mathutils import Vector

import shell
from cabin import bolstered
from common import apply_modifiers, copy_object, loft, mat, mirror_x, prism, rounded_rect, shade
from layout import EYE
from mirrors import arm
from trim import ribbon


def face_towards(ob, point):
    """Turns every face of ob to look at point."""
    for p in ob.data.polygons:
        if p.normal.dot(Vector(point) - p.center) < 0:
            p.flip()
    ob.data.update()
    return ob


def lining(ref, M):
    """Inner skin of the greenhouse, 25 mm inside the body, open at the windows."""
    L = copy_object(ref, "lining")
    glass = {i for i, m in enumerate(L.data.materials) if m == M["glass"]}
    bm = bmesh.new()
    bm.from_mesh(L.data)
    drop = []
    for f in bm.faces:
        c = f.calc_center_median()
        if f.material_index in glass or not (-1.42 < c.y < 0.30 and c.z > 0.90):
            drop.append(f)
    bmesh.ops.delete(bm, geom=drop, context="FACES")
    for f in bm.faces:
        f.material_index = 0
    bm.to_mesh(L.data)
    bm.free()
    L.data.materials.clear()
    for m in (M["dash"], M["headliner"], M["plastic"]):
        L.data.materials.append(m)
    s = L.modifiers.new("skin", "SOLIDIFY")
    s.thickness, s.offset, s.use_rim = 0.025, -1, True
    s.material_offset, s.material_offset_rim = 1, 2
    apply_modifiers(L)
    bm = bmesh.new()
    bm.from_mesh(L.data)
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index == 0], context="FACES")
    bm.to_mesh(L.data)
    bm.free()
    shade(L, 60)
    return L


def a_pillar(M):
    """The right A-pillar's trim, a rounded cover from the dash up to the header."""
    secs = []
    for i in range(17):
        y = 0.995 - (0.995 - 0.25) * i / 16
        p9, p10 = shell.point(9, "main", y), shell.point(10, "main", y)
        along = shell.point(9, "main", y + 0.01) - shell.point(9, "main", y - 0.01)
        t = (p10 - p9).normalized()
        n = along.cross(t).normalized()
        if n.x > 0:
            n = -n
        mid = (p9 + p10) / 2
        secs.append([p9 + n * 0.004 - t * 0.006, p9 + n * 0.03 + t * 0.008, mid + n * 0.045,
                     p10 + n * 0.03 - t * 0.008, p10 + n * 0.004 + t * 0.006])
    return face_towards(loft("a_pillar", secs, [M["headliner"]], closed=False, sharp_angle=70), (0, 0.4, 0.9))


def quarter_edge(ref, M):
    """Inside, a strip along the quarter window's leaning rear edge, as outside."""
    edge = [(0.4, shell.quarter_glass_rear(z), z) for z in (0.962 + i * 0.01 for i in range(29))]
    return ribbon(ref, edge, (1, 0, 0), 0.036, M["headliner"], "quarter_edge_in", offset=-0.027)


def side_trim(M):
    """Right door card and rear quarter trim as one loft; the armrest on the door only."""
    secs = []
    ys = [-1.40, -1.30, -1.1, -0.9, -0.62, -0.52, -0.47, -0.43, -0.36, -0.15, 0.1, 0.35, 0.55, 0.62, 0.8, 0.97]
    for y in ys:
        g = shell.point(7, "main", y)
        gx, gz = g.x, g.z
        a = 1.0 if -0.36 <= y <= 0.55 else 0.0
        floor = 0.22 if y > -1.05 else 0.40
        secs.append([(x, y, z) for x, z in (
            (gx - 0.02, floor), (gx - 0.02, max(floor, 0.40)), (gx - 0.03, max(floor + 0.01, 0.52)),
            (gx - 0.03 - 0.055 * a, max(floor + 0.02, 0.555)), (gx - 0.03 - 0.06 * a, max(floor + 0.03, 0.595)),
            (gx - 0.03 - 0.02 * a, max(floor + 0.04, 0.615)), (gx - 0.035, max(floor + 0.05, 0.635)),
            (gx - 0.03, 0.80), (gx - 0.045, 0.875), (gx - 0.03, gz - 0.008))])

    def mats(faces, verts):
        out = []
        for f in faces:
            c = sum((verts[i] for i in f), Vector()) / len(f)
            out.append(1 if 0.64 < c.z < 0.87 and -0.43 < c.y < 0.62 else 0)
        return out
    door = loft("door_card", secs, [M["plastic"], M["cloth"]], closed=False, flip=True, face_mats=mats)
    gx = lambda y: shell.point(7, "main", y).x
    speaker = prism(rounded_rect(0.14, 0.14, 0.065, 4), (gx(0.45) - 0.025, 0.45, 0.33), (0, 1, 0),
                    (0, 0, 1), (1, 0, 0), 0.006, "speaker", [M["trim"]])
    pull = prism(rounded_rect(0.13, 0.024, 0.01, 2), (gx(0.0) - 0.035, 0.0, 0.71), (0, 1, 0),
                 (0, 0, 1), (1, 0, 0), 0.012, "door_pull", [M["satin"]])
    latch = prism(rounded_rect(0.07, 0.025, 0.008, 2), (gx(0.40) - 0.032, 0.40, 0.735), (0, 1, 0),
                  (0, 0, 1), (1, 0, 0), 0.006, "door_latch", [M["chrome"]])
    switch = prism(rounded_rect(0.09, 0.04, 0.01, 2), (gx(0.22) - 0.09, 0.22, 0.602), (0, 1, 0),
                   (1, 0, 0), (0, 0, 1), 0.004, "window_switch", [M["satin"]])
    return [door, speaker, pull, latch, switch]


def floor(M):
    prof = [(-0.80, 0.22), (-0.20, 0.20), (-0.16, 0.24), (-0.14, 0.36), (-0.10, 0.40), (0.10, 0.40),
            (0.14, 0.36), (0.16, 0.24), (0.20, 0.20), (0.80, 0.22)]
    secs = []
    for i in range(14):
        y = -1.30 + 2.25 * i / 13
        rise = 0.0 if y < 0.55 else (y - 0.55) / 0.40 * 0.32     # toe board up to the firewall
        secs.append([(x, y, z + rise) for x, z in prof])
    firewall = prism(rounded_rect(1.6, 0.42, 0.02, 1), (0, 0.97, 0.72), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.01,
                     "firewall", [M["carpet"]])
    return [loft("floor", secs, [M["carpet"]], closed=False, flip=True), firewall]


def seat(x0, M):
    """A sports bucket: deep side bolsters on cushion and back, and a separate headrest."""
    def insert(faces, verts):
        out = []
        for f in faces:
            c = sum((verts[i] for i in f), Vector()) / len(f)
            out.append(1 if abs(c.x - x0) < 0.12 and c.z > 0.40 else 0)
        return out
    cushion = []
    for i, y in enumerate((0.11, 0.09, -0.04, -0.18, -0.31, -0.34)):
        zb = 0.355 + (y + 0.34) / 0.45 * 0.05
        k = 0.92 if i in (0, 5) else 1.0
        cushion.append([(x0 + a * k, y, zb + b * k) for a, b in bolstered(0.53, -0.12, 0.11, 0.025)])
    parts = [loft("cushion", cushion, [M["cloth"], M["cloth_insert"]], caps=True, face_mats=insert, sharp_angle=60)]
    b0, top = Vector((x0, -0.33, 0.36)), Vector((x0, -0.60, 0.98))
    axis = (top - b0).normalized()
    fwd = Vector((0, axis.z, -axis.y))
    back = []
    for i in range(10):
        s = i / 9
        w = 0.55 - 0.10 * s + 0.03 * max(0.0, 1 - abs(s - 0.75) / 0.2)    # shoulder wings
        sec = bolstered(w, -0.06, 0.13 * (1 - 0.45 * s), 0.035)
        k = 0.94 if i in (0, 9) else 1.0
        p = b0 + (top - b0) * s
        back.append([p + Vector((a * k, 0, 0)) + fwd * (b * k) for a, b in sec])
    parts.append(loft("seat_back", back, [M["cloth"], M["cloth_insert"]], caps=True, face_mats=insert,
                      sharp_angle=60))
    rest = []
    for i, s in enumerate((1.05, 1.07, 1.16, 1.25, 1.27)):
        p = b0 + (top - b0) * s
        k = 0.85 if i in (0, 4) else 1.0
        rest.append([p + Vector((a * k, 0, 0)) + fwd * (b * k) for a, b in rounded_rect(0.26, 0.11, 0.045, 3)])
    parts.append(loft("headrest", rest, [M["cloth"]], caps=True, sharp_angle=60))
    for sx in (-0.07, 0.07):
        parts.append(arm(b0 + (top - b0) * 0.98 + Vector((sx, 0, 0)), b0 + (top - b0) * 1.06 + Vector((sx, 0, 0)),
                         0.012, 0.012, M["chrome"], "headrest_post"))
    return parts


def rear_bench(M):
    """Two shaped places under the rear glass, and the shelf behind them."""
    parts = []
    for x0 in (-0.30, 0.30):
        cushion = []
        for i, y in enumerate((-0.78, -0.80, -0.92, -1.05, -1.17, -1.19)):
            k = 0.92 if i in (0, 5) else 1.0
            cushion.append([(x0 + a * k, y, 0.38 + b * k) for a, b in bolstered(0.50, -0.14, 0.07, 0.02)])
        parts.append(loft("rear_cushion", cushion, [M["cloth"]], caps=True, sharp_angle=60))
        b0, top = Vector((x0, -1.17, 0.38)), Vector((x0, -1.32, 0.93))
        axis = (top - b0).normalized()
        fwd = Vector((0, axis.z, -axis.y))
        back = []
        for i in range(6):
            s = i / 5
            k = 0.94 if i in (0, 5) else 1.0
            p = b0 + (top - b0) * s
            back.append([p + Vector((a * k, 0, 0)) + fwd * (b * k)
                         for a, b in bolstered(0.50 - 0.05 * s, -0.06, 0.07, 0.02)])
        parts.append(loft("rear_back", back, [M["cloth"]], caps=True, sharp_angle=60))
    parts.append(prism(rounded_rect(1.50, 0.20, 0.03, 2), (0, -1.38, 0.955), (1, 0, 0), (0, 1, 0), (0, 0, 1),
                       0.012, "parcel_shelf", [M["carpet"]]))
    parts.append(prism(rounded_rect(1.50, 0.62, 0.02, 1), (0, -1.30, 0.64), (1, 0, 0), (0, 0, 1), (0, 1, 0),
                       0.012, "bulkhead", [M["carpet"]]))
    return parts


def belts_and_visors(M):
    parts = []
    for sx in (-1, 1):
        parts.append(arm((sx * 0.735, -0.48, 1.16), (sx * 0.60, -0.40, 0.30), 0.046, 0.004, M["trim"], "belt"))
        parts.append(prism(rounded_rect(0.06, 0.03, 0.01, 2), (sx * 0.74, -0.475, 1.165), (0, 1, 0), (0, 0, 1),
                           (sx, 0, 0), 0.01, "belt_anchor", [M["plastic"]]))
        visor = prism(rounded_rect(0.36, 0.15, 0.03, 3), (sx * 0.37, 0.15, 1.288), (1, 0, 0), (0, 1, 0.12),
                      (0, -0.12, 1), 0.009, "visor", [M["headliner"]])
        parts.append(visor)
    return parts


def build(ref, M):
    M["headliner"] = mat("headliner", "#444446", rough=0.95)
    side = side_trim(M) + [a_pillar(M), quarter_edge(ref, M)]
    side += [mirror_x(o, o.name + "_l") for o in side]
    seats = seat(EYE.x, M) + seat(-EYE.x, M) + rear_bench(M)
    return [lining(ref, M)] + side + floor(M) + seats + belts_and_visors(M)
