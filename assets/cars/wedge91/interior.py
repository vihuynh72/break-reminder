"""Cabin trim: roof lining and pillars, door cards, floor, the bulkhead and its
window behind the seats, the engine bay seen through it, and two seats.

The body is single-sided, so from inside it is invisible; every view out of
the cabin must end on one of these surfaces or on glass.
"""
import bmesh
from mathutils import Vector

import shell
from cabin import bolstered
from common import apply_modifiers, copy_object, loft, mesh_object, mirror_x, prism, rounded_rect, shade
from shell import subdivide
from layout import EYE

BULKHEAD_Y = -0.66


def lining(ref, M):
    """Inner skin of the canopy and the deck over the engine, 25 mm inside the body,
    open at the windows."""
    L = copy_object(ref, "lining")
    glass = {i for i, m in enumerate(L.data.materials) if m == M["glass"]}
    bm = bmesh.new()
    bm.from_mesh(L.data)
    drop = []
    for f in bm.faces:
        c = f.calc_center_median()
        cabin = -0.98 < c.y < 0.80 and c.z > 0.83
        deck = -1.75 < c.y <= -0.98 and c.z > 0.86 and abs(c.x) < 0.80
        if f.material_index in glass or not (cabin or deck):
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
        c = f.calc_center_median()
        if f.material_index == 1 and (c.z < 1.06 or c.y < shell.Y_GLASS_END):
            f.material_index = 2
    bm.to_mesh(L.data)
    bm.free()
    shade(L, 60)
    return L


def glass_base(y):
    """Where the side glass meets the body."""
    r = shell.ROWS[12]
    return Vector((r["fx"](y), y, r["fz"](y)))


def door_card(M):
    """Right-hand door card, with its armrest and pull, from the dash back to the bulkhead."""
    secs = []
    ys = [-0.68, -0.60, -0.52, -0.45, -0.30, -0.10, 0.10, 0.30, 0.45, 0.58, 0.70, 0.80]
    for y in ys:
        g = glass_base(y)
        gx, gz = g.x, g.z
        a = 1.0 if -0.40 <= y <= 0.50 else 0.0                 # armrest
        secs.append([(x, y, z) for x, z in (
            (gx + 0.06, 0.17), (gx + 0.065, 0.36), (gx + 0.055, 0.50), (gx + 0.05 - 0.06 * a, 0.53),
            (gx + 0.045 - 0.075 * a, 0.575), (gx + 0.04 - 0.03 * a, 0.60), (gx + 0.035, 0.63), (gx + 0.012, 0.78),
            (gx - 0.012, gz - 0.035), (gx - 0.012, gz - 0.006))])

    def mats(faces, verts):
        out = []
        for f in faces:
            c = sum((verts[i] for i in f), Vector()) / len(f)
            out.append(1 if 0.63 < c.z < 0.80 and -0.45 < c.y < 0.55 else 0)
        return out
    door = loft("door_card", secs, [M["plastic"], M["leather"]], closed=False, flip=True, face_mats=mats)
    gx = glass_base(0.0).x
    pocket = prism(rounded_rect(0.42, 0.10, 0.03, 3), (gx + 0.05, 0.10, 0.27), (0, 1, 0), (0, 0, 1), (1, 0, 0),
                   0.012, "pocket", [M["trim"]])
    pull = prism(rounded_rect(0.13, 0.024, 0.01, 2), (glass_base(-0.15).x + 0.002, -0.15, 0.675), (0, 1, 0),
                 (0, 0, 1), (1, 0, 0), 0.014, "door_pull", [M["satin"]])
    latch = prism(rounded_rect(0.07, 0.026, 0.009, 2), (glass_base(0.33).x + 0.03, 0.33, 0.70), (0, 1, 0),
                  (0, 0, 1), (1, 0, 0), 0.006, "door_latch", [M["metal"]])
    speaker = prism(rounded_rect(0.12, 0.12, 0.055, 4), (gx + 0.055, 0.55, 0.40), (0, 1, 0), (0, 0, 1),
                    (1, 0, 0), 0.006, "speaker", [M["trim"]])
    return [door, pocket, pull, latch, speaker]


def floor(M):
    prof = [(-0.78, 0.18), (-0.20, 0.17), (-0.14, 0.20), (0.14, 0.20), (0.20, 0.17), (0.78, 0.18)]
    secs = []
    for i in range(12):
        y = BULKHEAD_Y + (1.08 - BULKHEAD_Y) * i / 11
        rise = 0.0 if y < 0.86 else (y - 0.86) / 0.22 * 0.26       # toe board up to the firewall
        narrow = 1.0 if y < 0.80 else 0.72                            # between the front wheel wells
        secs.append([(x * narrow, y, z + rise) for x, z in prof])
    firewall = prism(rounded_rect(1.1, 0.24, 0.02, 1), (0, 1.08, 0.56), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.01,
                     "firewall", [M["carpet"]])
    return [loft("floor", secs, [M["carpet"]], closed=False, flip=True), firewall]


def bulkhead(M):
    """Carpeted wall behind the seats with a window into the engine bay above it."""
    wall = prism(rounded_rect(1.52, 0.70, 0.04, 2), (0, BULKHEAD_Y, 0.525), (1, 0, 0), (0, 0, 1), (0, 1, 0),
                 0.012, "bulkhead", [M["carpet"]])
    shelf = prism(rounded_rect(1.40, 0.10, 0.02, 2), (0, BULKHEAD_Y + 0.04, 0.865), (1, 0, 0), (0, 1, 0),
                  (0, 0, 1), 0.01, "shelf", [M["plastic"]])
    # One pane facing the engine bay, away from the driver, as the game
    # draws glass: its outside reflects, its inside is a faint tint.
    outline = rounded_rect(1.12, 0.22, 0.05, 4)
    window = mesh_object("rear_window", [(a, BULKHEAD_Y - 0.01, 0.985 + b) for a, b in outline],
                         [tuple(range(len(outline)))], [M["glass"]], smooth=False)
    return [wall, shelf, window]


def engine_bay(M):
    """The engine as seen through the rear glass: a block with two cam covers and a plenum."""
    parts = [prism(rounded_rect(1.5, 1.0, 0.05, 2), (0, -1.22, 0.30), (1, 0, 0), (0, 1, 0), (0, 0, 1), 0.01,
                   "bay_floor", [M["trim"]]),
             prism(rounded_rect(0.62, 0.62, 0.08, 3), (0, -1.05, 0.53), (1, 0, 0), (0, 1, 0), (0, 0, 1), 0.17,
                   "block", [M["metal"]])]
    for sx in (-1, 1):
        parts.append(prism(rounded_rect(0.16, 0.60, 0.05, 3), (sx * 0.20, -1.05, 0.74), (1, 0, 0), (0, 1, 0),
                           (0, 0, 1), 0.035, "cam_cover", [M["satin"]]))
    parts.append(prism(rounded_rect(0.20, 0.56, 0.06, 3), (0, -1.02, 0.80), (1, 0, 0), (0, 1, 0), (0, 0, 1),
                       0.05, "plenum", [M["plastic"]]))
    return parts


def seat(x0, M):
    """A leather bucket with a high, narrowing back that carries the headrest."""
    def insert(faces, verts):
        out = []
        for f in faces:
            c = sum((verts[i] for i in f), Vector()) / len(f)
            out.append(1 if abs(c.x - x0) < 0.12 else 0)
        return out
    cushion = []
    for i, y in enumerate((-0.21, -0.19, -0.06, 0.10, 0.24, 0.27)):
        zb = 0.27 + (y + 0.19) / 0.46 * 0.05
        k = 0.92 if i in (0, 5) else 1.0
        cushion.append([(x0 + a * k, y, zb + b * k) for a, b in bolstered(0.50, -0.09, 0.105, 0.03)])
    parts = [loft("cushion", cushion, [M["leather"], M["leather_insert"]], caps=True, face_mats=insert,
                  sharp_angle=60)]
    b0, top = Vector((x0, -0.20, 0.27)), Vector((x0, -0.50, 0.98))
    axis = (top - b0).normalized()
    fwd = Vector((0, axis.z, -axis.y))
    back = []
    n = 12
    for i in range(n + 1):
        s = i / n
        w = 0.52 - 0.08 * s - 0.16 * max(0.0, (s - 0.66) / 0.34) ** 0.6   # waist below the headrest
        side = 0.12 * (1 - 0.45 * s)
        k = 0.9 if i in (0, n) else 1.0
        p = b0 + (top - b0) * s
        back.append([p + Vector((a * k, 0, 0)) + fwd * (b * k) for a, b in bolstered(w, -0.07, side, 0.035)])
    parts.append(loft("seat_back", back, [M["leather"], M["leather_insert"]], caps=True, face_mats=insert,
                      sharp_angle=60))
    # Leather is soft: round off the lofts' corners.
    for p in parts:
        subdivide(p, 1)
        shade(p)
    return parts


def build(ref, M):
    side = door_card(M)
    side += [mirror_x(o, o.name + "_l") for o in side]
    seats = seat(EYE.x, M) + seat(-EYE.x, M)
    return [lining(ref, M)] + side + floor(M) + bulkhead(M) + engine_bay(M) + seats
