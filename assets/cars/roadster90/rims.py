"""Wheels: a 60-series tire on a 14-inch alloy with seven teardrop windows,
one node per corner, origin at the wheel centre, spinning about x.

The face is a dished disc with the windows cut through it, so the brake disc
shows behind them. Calipers do not spin and go with the body.
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

from common import apply_modifiers, join, lathe, mesh_object, prism
from layout import AXLE_F, AXLE_R, RIM_R, TIRE_F, TIRE_R
from wheels import outward

WINDOWS = 7


def tire(name, R, w, M):
    """A tall, rounded sidewall: 60 series."""
    h, b = w / 2, RIM_R + 0.006
    prof = [(b, -h + 0.016), (b + 0.016, -h + 0.004), (R - 0.07, -h), (R - 0.03, -h + 0.006),
            (R - 0.008, -h + 0.024), (R, -h + 0.045), (R, h - 0.045), (R - 0.008, h - 0.024),
            (R - 0.03, h - 0.006), (R - 0.07, h), (b + 0.016, h - 0.004), (b, h - 0.016)]
    return lathe(name, prof, 48, [M["rubber"]])


def rim(name, w, M):
    """Barrel and flange; the outer lip stands just proud of the tire's bead."""
    h = w / 2
    prof = [(RIM_R + 0.012, h - 0.020), (RIM_R + 0.016, h - 0.008), (RIM_R + 0.012, h - 0.001),
            (RIM_R + 0.002, h - 0.002), (RIM_R - 0.006, h - 0.010), (RIM_R - 0.010, h - 0.020),
            (RIM_R - 0.010, -h + 0.02), (RIM_R - 0.03, -h + 0.02)]
    return lathe(name, prof, 48, [M["alloy"]], sharp_angle=55)


def face(name, w, M):
    """The dished face from the hub out to the barrel, with the windows cut through."""
    a = w / 2 - 0.022
    # Back face outwards, then the front face inwards, so the lathe's normals face out.
    prof = [(0.0, a - 0.034), (0.05, a - 0.034), (0.11, a - 0.040), (RIM_R - 0.014, a - 0.030),
            (RIM_R - 0.004, a - 0.030), (RIM_R - 0.004, a - 0.002), (RIM_R - 0.012, a - 0.004), (0.14, a - 0.014),
            (0.11, a - 0.016), (0.075, a - 0.012), (0.046, a - 0.006), (0.034, a - 0.002), (0.026, a + 0.004),
            (0.0, a + 0.004)]
    disc = lathe(name, prof, 42, [M["alloy"]], sharp_angle=40)
    for s in range(WINDOWS):
        phi = 2 * math.pi * s / WINDOWS
        er, et = Vector((0, math.cos(phi), math.sin(phi))), Vector((0, -math.sin(phi), math.cos(phi)))
        # Teardrop: wide outboard, narrow towards the hub.
        outline = [(0.128 + 0.026 * math.cos(t), 0.026 * math.sin(t)) for t in
                   (math.radians(-100 + 200 * i / 12) for i in range(13))]
        outline += [(0.070 + 0.010 * math.cos(t), 0.010 * math.sin(t)) for t in
                    (math.radians(80 + 200 * i / 10) for i in range(11))]
        c = prism(outline, (a - 0.02, 0, 0), er, et, Vector((1, 0, 0)), 0.06)
        c.data.materials.append(M["trim"])
        m = disc.modifiers.new("w", "BOOLEAN")
        m.operation, m.object, m.solver, m.material_mode = "DIFFERENCE", c, "EXACT", "TRANSFER"
        apply_modifiers(disc)
        bpy.data.objects.remove(c)
    return disc


def nuts(name, w, M):
    """Four nuts round a plain centre cap."""
    a = w / 2 - 0.022 + 0.004
    cap = lathe(name + "_cap", [(0.025, a), (0.024, a + 0.008), (0.018, a + 0.013), (0.0, a + 0.014)], 24,
                [M["alloy"]], sharp_angle=40)
    verts, faces, centres = [], [], []
    for s in range(4):
        phi = 2 * math.pi * (s + 0.5) / 4
        c = Vector((0, math.cos(phi), math.sin(phi))) * 0.050
        base = len(verts)
        for x in (a - 0.004, a + 0.008):
            for i in range(6):
                t = 2 * math.pi * i / 6
                verts.append(tuple(c + Vector((x, 0.0085 * math.cos(t), 0.0085 * math.sin(t)))))
        faces += [(base + i, base + (i + 1) % 6, base + 6 + (i + 1) % 6, base + 6 + i) for i in range(6)]
        faces.append(tuple(base + 6 + i for i in range(6)))
        centres += [c + Vector((a, 0, 0))] * 7
    faces = outward(verts, faces, lambda i: centres[i])
    return [cap, mesh_object(name, verts, faces, [M["chrome"]], smooth=False)]


def disc(name, M):
    prof = [(0.05, -0.035), (0.117, -0.035), (0.117, -0.016), (0.05, -0.016), (0.05, -0.035)]
    return lathe(name, prof, 28, [M["brake"]], sharp_angle=40)


def wheel(name, spec, M, x, y):
    R, w = spec["radius"], spec["width"]
    parts = [tire(name, R, w, M), rim(name + "_rim", w, M), face(name + "_face", w, M),
             disc(name + "_disc", M)] + nuts(name + "_nut", w, M)
    ob = join(name, parts)
    if x < 0:
        ob.data.transform(Matrix.Scale(-1, 4, (1, 0, 0)))
        bm = bmesh.new()
        bm.from_mesh(ob.data)
        bmesh.ops.reverse_faces(bm, faces=bm.faces)
        bm.to_mesh(ob.data)
        bm.free()
    ob.location = (x, y, R)
    return ob


def caliper(spec, M, x, y):
    """A single-piston caliper behind the disc, towards the rear of the wheel, fixed to the body."""
    R, side = spec["radius"], 1 if x > 0 else -1
    verts = []
    for ang in [math.radians(a) for a in range(160, 201, 8)]:
        for r in (0.085, 0.126):
            for a in (-0.062, -0.008):
                verts.append((x + side * a, y + r * math.cos(ang), R + r * math.sin(ang)))
    faces = []
    for j in range(5):
        b, c = j * 4, (j + 1) * 4
        faces += [(b, b + 1, c + 1, c), (b + 2, c + 2, c + 3, b + 3), (b, c, c + 2, b + 2),
                  (b + 1, b + 3, c + 3, c + 1)]
    faces += [(0, 2, 3, 1), (20, 21, 23, 22)]
    centre = Vector((x - side * 0.035, y - 0.105, R))
    return mesh_object("caliper", verts, outward(verts, faces, lambda i: centre), [M["metal"]], smooth=False)


def build(M):
    """(wheel nodes, calipers for the body)"""
    wheels, calipers = [], []
    for name, spec, y in (("wheel_f", TIRE_F, AXLE_F), ("wheel_r", TIRE_R, AXLE_R)):
        for side, sx in (("l", -1), ("r", 1)):
            x = sx * spec["half_track"]
            wheels.append(wheel(name + side, spec, M, x, y))
            calipers.append(caliper(spec, M, x, y))
    return wheels, calipers
