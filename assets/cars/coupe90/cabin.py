"""Cabin trim: roof lining and pillars, door cards, floor, cargo bay, front seats and 2+2 rear seats.

The body is single-sided, so from inside it is invisible; every view out of
the cabin must end on one of these surfaces or on glass.
"""
import bmesh
from mathutils import Vector

import body
from common import EYE, apply_modifiers, copy_object, loft, mirror_x, prism, rounded_rect, shade


def lining(ref, M):
    """Inner skin of the greenhouse, 25 mm inside the body, open at the windows."""
    L = copy_object(ref, "lining")
    glass = {i for i, m in enumerate(L.data.materials) if m == M["glass"]}
    bm = bmesh.new()
    bm.from_mesh(L.data)
    drop = []
    for f in bm.faces:
        c = f.calc_center_median()
        if f.material_index in glass or not (-2.15 < c.y < 0.45 and c.z > 0.84):
            drop.append(f)
    bmesh.ops.delete(bm, geom=drop, context="FACES")
    for f in bm.faces:
        f.material_index = 0
    bm.to_mesh(L.data)
    bm.free()
    L.data.materials.clear()
    for m in (M["dash"], M["lining"], M["plastic"]):
        L.data.materials.append(m)
    s = L.modifiers.new("skin", "SOLIDIFY")
    s.thickness, s.offset, s.use_rim = 0.025, -1, True
    s.material_offset, s.material_offset_rim = 1, 2
    apply_modifiers(L)
    bm = bmesh.new()
    bm.from_mesh(L.data)
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index == 0], context="FACES")
    for f in bm.faces:
        if f.material_index == 1 and f.calc_center_median().z < 1.12:
            f.material_index = 2
    bm.to_mesh(L.data)
    bm.free()
    # Smooth across the pillars, so they read as rounded trim rather than facets.
    shade(L, 60)
    return L


def glass_base(y):
    """Where the side glass meets the body, following the tail's curl-in behind the deck."""
    if y >= body.Y_TAIL0:
        return body.point(7, "main", y)
    t = (body.Y_TAIL0 - y) / (body.Y_TAIL0 - body.TAIL[7][0])
    return body.end_point(7, "tail", min(t, 1.0))


def side_trim(M):
    """Right-hand door card and rear quarter trim as one loft; armrest on the door only."""
    secs = []
    ys = [-2.02, -1.9, -1.7, -1.4, -1.12, -1.06, -0.98, -0.93, -0.85, -0.6, -0.3, 0.0, 0.25, 0.32, 0.45, 0.62]
    for y in ys:
        g = glass_base(y)
        gx, gz = g.x, g.z
        a = 1.0 if -0.85 <= y <= 0.25 else 0.0
        floor = 0.22 if y > -1.08 else 0.62
        secs.append([(x, y, z) for x, z in (
            (gx + 0.025, floor), (gx + 0.025, max(floor, 0.40)), (gx + 0.02, max(floor + 0.01, 0.52)),
            (gx + 0.02 - 0.055 * a, max(floor + 0.02, 0.545)), (gx + 0.02 - 0.06 * a, max(floor + 0.03, 0.585)),
            (gx + 0.02 - 0.02 * a, max(floor + 0.04, 0.60)), (gx + 0.015, max(floor + 0.05, 0.62)),
            (gx + 0.005, 0.78), (gx - 0.02, 0.86), (gx - 0.012, gz - 0.008))])

    def mats(faces, verts):
        out = []
        for f in faces:
            c = sum((verts[i] for i in f), Vector()) / len(f)
            out.append(1 if 0.63 < c.z < 0.84 and -0.93 < c.y < 0.3 else 0)
        return out
    door = loft("door_card", secs, [M["plastic"], M["cloth"]], closed=False, flip=True, face_mats=mats)
    speaker = prism(rounded_rect(0.13, 0.13, 0.06, 4), (glass_base(0.05).x + 0.02, 0.05, 0.33), (0, 1, 0),
                    (0, 0, 1), (1, 0, 0), 0.006, "speaker", [M["trim"]])
    pull = prism(rounded_rect(0.12, 0.022, 0.01, 2), (glass_base(-0.25).x - 0.005, -0.25, 0.70), (0, 1, 0),
                 (0, 0, 1), (1, 0, 0), 0.012, "door_pull", [M["satin"]])
    latch = prism(rounded_rect(0.07, 0.025, 0.008, 2), (glass_base(0.12).x + 0.008, 0.12, 0.72), (0, 1, 0),
                  (0, 0, 1), (1, 0, 0), 0.006, "door_latch", [M["chrome"]])
    return [door, speaker, pull, latch]


def floor(M):
    prof = [(-0.80, 0.22), (-0.20, 0.20), (-0.15, 0.24), (-0.13, 0.37), (-0.09, 0.41), (0.09, 0.41),
            (0.13, 0.37), (0.15, 0.24), (0.20, 0.20), (0.80, 0.22)]
    secs = []
    for i in range(12):
        y = -1.07 + 1.62 * i / 11
        rise = 0.0 if y < 0.26 else (y - 0.26) / 0.29 * 0.28     # toe board up to the firewall
        secs.append([(x, y, z + rise) for x, z in prof])
    firewall = prism(rounded_rect(1.6, 0.4, 0.02, 1), (0, 0.56, 0.65), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.01,
                     "firewall", [M["carpet"]])
    return [loft("floor", secs, [M["carpet"]], closed=False, flip=True), firewall]


def cargo(M):
    """Bulkhead behind the seats and the carpeted bay under the hatch."""
    return [prism(rounded_rect(1.56, 0.44, 0.02, 1), (0, -1.075, 0.41), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.012,
                  "bulkhead", [M["carpet"]]),
            prism(rounded_rect(1.46, 0.92, 0.10, 3), (0, -1.54, 0.62), (1, 0, 0), (0, 1, 0), (0, 0, 1), 0.012,
                  "cargo_floor", [M["carpet"]]),
            # Kept well inside the tail's rounded corners so its edges cannot show through.
            prism(rounded_rect(1.16, 0.30, 0.06, 3), (0, -1.99, 0.77), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.012,
                  "cargo_back", [M["carpet"]])]


def bolstered(w, back, side, mid):
    """Closed seat section across x: flat underside, bolsters at the sides."""
    h = w / 2
    return [(-h, back), (h, back), (h, back + 0.6 * (side - back)), (h - 0.015, side), (h - 0.05, side + 0.01),
            (h - 0.09, mid + 0.02), (0.06, mid), (-0.06, mid), (-(h - 0.09), mid + 0.02),
            (-(h - 0.05), side + 0.01), (-(h - 0.015), side), (-h, back + 0.6 * (side - back))]


def seat(x0, M):
    def insert(faces, verts):
        out = []
        for f in faces:
            c = sum((verts[i] for i in f), Vector()) / len(f)
            out.append(1 if abs(c.x - x0) < 0.13 and c.z > 0.32 and c.y > -1.0 else 0)
        return out
    cushion = []
    for i, y in enumerate((-0.71, -0.69, -0.55, -0.40, -0.28, -0.25)):
        zb = 0.30 + (y + 0.70) / 0.46 * 0.07
        k = 0.92 if i in (0, 5) else 1.0
        cushion.append([(x0 + a * k, y, zb + b * k) for a, b in bolstered(0.52, -0.12, 0.095, 0.025)])
    parts = [loft("cushion", cushion, [M["cloth"], M["cloth_insert"]], caps=True, face_mats=insert, sharp_angle=60)]
    b0, top = Vector((x0, -0.69, 0.30)), Vector((x0, -0.97, 0.98))
    axis = (top - b0).normalized()
    fwd = Vector((0, axis.z, -axis.y))
    back = []
    for i in range(9):
        s = i / 8
        w = 0.53 - 0.09 * s
        sec = bolstered(w, -0.06, 0.11 * (1 - 0.5 * s), 0.035)
        k = 0.94 if i in (0, 8) else 1.0
        p = b0 + (top - b0) * s
        back.append([p + Vector((a * k, 0, 0)) + fwd * (b * k) for a, b in sec])
    parts.append(loft("seat_back", back, [M["cloth"], M["cloth_insert"]], caps=True, face_mats=insert,
                      sharp_angle=60))
    rest = []
    for i, s in enumerate((1.04, 1.06, 1.15, 1.24, 1.26)):
        p = b0 + (top - b0) * s
        k = 0.85 if i in (0, 4) else 1.0
        rest.append([p + Vector((a * k, 0, 0)) + fwd * (b * k) for a, b in rounded_rect(0.25, 0.10, 0.04, 3)])
    parts.append(loft("headrest", rest, [M["cloth"]], caps=True, sharp_angle=60))
    return parts


def rear_seat(x0, M):
    """One of the two small rear seats on the cargo floor, its back under the hatch glass."""
    cushion = []
    for i, y in enumerate((-1.13, -1.15, -1.24, -1.33, -1.42, -1.44)):
        k = 0.92 if i in (0, 5) else 1.0
        cushion.append([(x0 + a * k, y, 0.68 + b * k) for a, b in bolstered(0.46, -0.04, 0.07, 0.02)])
    parts = [loft("rear_cushion", cushion, [M["cloth"]], caps=True, sharp_angle=60)]
    b0, top = Vector((x0, -1.43, 0.70)), Vector((x0, -1.60, 0.94))
    axis = (top - b0).normalized()
    fwd = Vector((0, axis.z, -axis.y))
    back = []
    for i in range(6):
        s = i / 5
        k = 0.94 if i in (0, 5) else 1.0
        p = b0 + (top - b0) * s
        back.append([p + Vector((a * k, 0, 0)) + fwd * (b * k)
                     for a, b in bolstered(0.46 - 0.04 * s, -0.05, 0.07, 0.02)])
    parts.append(loft("rear_back", back, [M["cloth"]], caps=True, sharp_angle=60))
    return parts


def build(ref, M):
    side = side_trim(M)
    side += [mirror_x(o, o.name + "_l") for o in side]
    seats = seat(EYE.x, M) + seat(-EYE.x, M) + rear_seat(0.28, M) + rear_seat(-0.28, M)
    return [lining(ref, M)] + side + floor(M) + cargo(M) + seats
