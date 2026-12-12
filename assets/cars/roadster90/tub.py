"""The cockpit's trim: the walls the openings left in the shell, door cards,
the two seats, belts, and the soft top folded on the shelf behind them.

The shell is single-sided, so every view out of the cockpit must end on one
of these surfaces, the dash, or the sky.
"""
import math

import bmesh
from mathutils import Matrix, Vector

from cabin import bolstered
from common import lathe, loft, mirror_x, prism, rounded_rect
from glass_lights import split_by_material
from layout import EYE, X_DOOR, Y_OPEN_REAR
from mirrors import arm
from shape import COCKPIT, X, Y, Z


def walls(body, M):
    """The cockpit's faces, out of the body: carpet on the floors and low down, vinyl above."""
    w = split_by_material(body, next(m for m in body.data.materials if m.name == COCKPIT), "walls")
    w.data.materials.clear()
    for m in (M["carpet"], M["vinyl"]):
        w.data.materials.append(m)
    bm = bmesh.new()
    bm.from_mesh(w.data)
    for f in bm.faces:
        c = f.calc_center_median()
        f.material_index = 1 if f.normal.z < 0.7 and c.z > 0.42 and c.y < 0.36 else 0
    bm.to_mesh(w.data)
    bm.free()
    return w


def door_card(M):
    """Right door's armrest, speaker, handle and window crank, on the flat wall at x = X_DOOR."""
    x = X_DOOR - 0.001
    rest = []
    for y, out in ((0.16, 0.0), (0.10, 0.030), (-0.05, 0.042), (-0.30, 0.042), (-0.40, 0.030), (-0.44, 0.0)):
        rest.append([(x - out * k, y, z) for k, z in ((0.0, 0.565), (0.85, 0.575), (1.0, 0.60), (0.95, 0.625),
                                                    (0.6, 0.637), (0.0, 0.64))])
    parts = [loft("armrest", rest, [M["vinyl"]], closed=False, sharp_angle=60)]
    grille = lathe("speaker", [(0.0, -0.006), (0.058, -0.006), (0.066, -0.002), (0.068, 0.0)], 24, [M["trim"]],
                   axis="X")
    grille.data.transform(Matrix.Translation((x, 0.24, 0.36)))
    parts.append(grille)
    parts.append(prism(rounded_rect(0.085, 0.022, 0.01, 2), (x - 0.004, 0.24, 0.69), Y, Z, X, 0.006, "door_handle",
                       [M["chrome"]]))
    hub = Vector((x - 0.012, -0.04, 0.50))
    parts.append(arm(hub, hub + Vector((-0.01, 0.07, -0.03)), 0.014, 0.008, M["chrome"], "crank"))
    parts.append(arm(hub + Vector((-0.012, 0.07, -0.03)), hub + Vector((-0.05, 0.07, -0.03)), 0.016, 0.016,
                     M["plastic"], "crank_knob"))
    return parts


def seat(x0, M):
    """Low bucket seat: bolstered cushion and back, the back's top rounded over, and a
    headrest on two posts."""
    def insert(faces, verts):
        out = []
        for f in faces:
            c = sum((verts[i] for i in f), Vector()) / len(f)
            out.append(1 if abs(c.x - x0) < 0.11 and c.z > 0.30 else 0)
        return out
    cushion = []
    for i, y in enumerate((-0.615, -0.595, -0.46, -0.30, -0.15, -0.115)):
        zb = 0.22 + (y + 0.60) / 0.48 * 0.06
        k = 0.92 if i in (0, 5) else 1.0
        cushion.append([(x0 + a * k, y, zb + b * k) for a, b in bolstered(0.50, -0.02, 0.10, 0.055)])
    parts = [loft("cushion", cushion, [M["seat"], M["seat_insert"]], caps=True, face_mats=insert, sharp_angle=60)]
    b0, axis = Vector((x0, -0.585, 0.27)), Vector((0, -0.263, 0.965)).normalized()
    fwd = Vector((0, axis.z, -axis.y))
    back = []
    # (share of the 0.62 m back, scale): the last few close the top over in a curve.
    for s, k in ((0.0, 0.94), (0.03, 1.0), (0.25, 1.0), (0.5, 1.0), (0.75, 1.0), (0.90, 0.99), (0.96, 0.95),
                 (0.99, 0.84), (1.0, 0.62)):
        w = 0.50 - 0.04 * s
        sec = bolstered(w, -0.07, 0.10 * (1 - 0.5 * s), 0.028)
        p = b0 + axis * 0.62 * s
        back.append([p + Vector((a * k, 0, 0)) + fwd * (b * k - 0.02 * (1 - k)) for a, b in sec])
    parts.append(loft("seat_back", back, [M["seat"], M["seat_insert"]], caps=True, face_mats=insert,
                      sharp_angle=60))
    rest = []
    for s, k in ((0.70, 0.8), (0.71, 0.96), (0.74, 1.0), (0.84, 1.0), (0.87, 0.96), (0.88, 0.8)):
        p = b0 + axis * s
        rest.append([p + Vector((a * k, 0, 0)) + fwd * (b * k - 0.02) for a, b in rounded_rect(0.25, 0.085, 0.04, 3)])
    parts.append(loft("headrest", rest, [M["seat"]], caps=True, sharp_angle=60))
    for sx in (-1, 1):
        parts.append(arm(b0 + axis * 0.60 + Vector((sx * 0.07, 0, 0)) - fwd * 0.02,
                         b0 + axis * 0.71 + Vector((sx * 0.07, 0, 0)) - fwd * 0.02, 0.011, 0.011, M["chrome"], "post"))
        parts.append(arm(Vector((x0 + sx * 0.21, -0.62, 0.205)), Vector((x0 + sx * 0.21, -0.08, 0.205)), 0.03,
                         0.02, M["satin"], "seat_rail"))
    return parts


def belt(sx, M):
    """The belt stowed down the wall behind the door, from its anchor to the floor."""
    a = Vector((sx * (X_DOOR - 0.03), -0.80, 0.83))
    b = Vector((sx * (X_DOOR - 0.05), -0.66, 0.25))
    return [arm(a, b, 0.046, 0.004, M["trim"], "belt"),
            arm(a + Vector((0, 0.0, 0.025)), a - Vector((0, 0, 0.03)), 0.05, 0.016, M["plastic"], "belt_loop")]


def folded_top(M):
    """The soft top folded on the shelf behind the seats in three pleats, tucked down at
    the ends."""
    y0, y1 = Y_OPEN_REAR + 0.015, -0.755
    secs = []
    n = 17
    for i in range(n):
        s = -1 + 2 * i / (n - 1)
        x = s * (X_DOOR - 0.06)
        end = max(0.0, (abs(s) - 0.80) / 0.20)               # 0 in the middle, 1 at the ends
        h = 0.27 * math.sqrt(max(0.0, 1 - end ** 2)) + 0.03
        yr = y0 + 0.10 * end ** 2                            # ends follow the opening's rounded corners
        sec = []
        for j in range(31):
            t = j / 30
            y = yr + (y1 - yr) * t
            # Three pleats, each a rounded hump with a crease between it and the next.
            pleat = math.sin(math.pi * ((t * 3) % 1.0 if j < 30 else 1.0)) ** 0.5
            sec.append((x, y, 0.655 + h * math.sin(math.pi * t) ** 0.6 * (0.84 + 0.16 * pleat)))
        secs.append(sec)
    return loft("folded_top", secs, [M["top"]], closed=False, sharp_angle=70)


def build(body, M):
    """Interior parts, the cockpit walls among them, taken out of body."""
    door = door_card(M)
    door += [mirror_x(o, o.name + "_l") for o in door]
    seats = seat(EYE.x, M) + seat(-EYE.x, M)
    return [walls(body, M)] + door + seats + belt(-1, M) + belt(1, M) + [folded_top(M)]

