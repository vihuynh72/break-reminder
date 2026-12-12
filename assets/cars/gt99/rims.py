"""Wheels: 245/40R18 tire, six-spoke rim, hub, nuts and drilled disc, one node per corner.

Each wheel's origin is its centre and it spins about its x axis. Calipers do
not spin, so they are returned separately and go with the body.
"""
import math

import bmesh
from mathutils import Matrix, Vector

from common import join, lathe, mat, mesh_object, shade
from layout import AXLE_F, AXLE_R, HALF_TRACK_F, HALF_TRACK_R, RIM_R, TIRE
from wheels import outward

SPOKES = 6
LIP = RIM_R + 0.008


def tire(name, R, w, M):
    h = w / 2
    b = RIM_R + 0.004
    # A low, square-shouldered sidewall: 40 series on a nine-inch rim.
    prof = [(b, -h + 0.014), (b + 0.018, -h + 0.003), (R - 0.040, -h), (R - 0.012, -h + 0.007),
            (R - 0.002, -h + 0.026), (R, -h + 0.045), (R, h - 0.045), (R - 0.002, h - 0.026),
            (R - 0.012, h - 0.007), (R - 0.040, h), (b + 0.018, h - 0.003), (b, h - 0.014)]
    return lathe(name, prof, 60, [M["rubber"]])


def rim(name, w, M):
    """Barrel and lip; the spokes start a little inside the lip."""
    h = w / 2
    prof = [(LIP - 0.004, h - 0.032), (LIP + 0.002, h - 0.016), (LIP, h - 0.006), (LIP - 0.008, h - 0.004),
            (LIP - 0.016, h - 0.010), (LIP - 0.020, h - 0.022), (LIP - 0.020, -h + 0.02), (LIP - 0.045, -h + 0.02)]
    return lathe(name, prof, 60, [M["wheel"]], sharp_angle=55)


def spokes(name, w, M):
    """Six straight spokes, tapering to the rim, their faces dished back to the hub."""
    h = w / 2
    verts, faces, centres = [], [], []
    radii = [0.058, 0.08, 0.11, 0.14, 0.17, 0.198, LIP - 0.016]
    for s in range(SPOKES):
        phi = 2 * math.pi * s / SPOKES + math.pi / 2
        er = Vector((0, math.cos(phi), math.sin(phi)))
        et = Vector((0, -math.sin(phi), math.cos(phi)))
        base = len(verts)
        ring_centres = []
        for r in radii:
            f = (r - radii[0]) / (radii[-1] - radii[0])
            W = 0.072 - 0.022 * f
            af = h - 0.062 + 0.044 * f ** 1.3          # dished: the hub sits well behind the lip
            th = 0.034
            sec = [(-W / 2, af - th), (-W / 2, af - 0.008), (-W / 2 + 0.005, af - 0.001), (-W / 2 + 0.012, af),
                   (W / 2 - 0.012, af), (W / 2 - 0.005, af - 0.001), (W / 2, af - 0.008), (W / 2, af - th)]
            for t, a in sec:
                verts.append(tuple(Vector((a, 0, 0)) + er * r + et * t))
            ring_centres.append(Vector((af - th / 2, 0, 0)) + er * r)
        n = 8
        for j in range(len(radii) - 1):
            for i in range(n):
                i2 = (i + 1) % n
                faces.append((base + j * n + i, base + j * n + i2, base + (j + 1) * n + i2, base + (j + 1) * n + i))
                centres.append(ring_centres[j] * 0.5 + ring_centres[j + 1] * 0.5)
    faces = outward(verts, faces, lambda i: centres[i])
    ob = mesh_object(name, verts, faces, [M["wheel"]], smooth=False)
    shade(ob, 50)
    return ob


def hub(name, w, M):
    a0 = w / 2 - 0.062
    prof = [(0.0, a0 + 0.012), (0.022, a0 + 0.011), (0.034, a0 + 0.006), (0.034, a0 + 0.012),
            (0.052, a0 + 0.008), (0.066, a0 + 0.0), (0.068, a0 - 0.012), (0.068, a0 - 0.04)]
    return lathe(name, prof, 36, [M["wheel"]], sharp_angle=40)


def nuts(name, w, M):
    a0 = w / 2 - 0.062
    verts, faces, centres = [], [], []
    for s in range(5):
        phi = 2 * math.pi * (s + 0.5) / 5 + math.pi / 2
        c = Vector((0, math.cos(phi), math.sin(phi))) * 0.05
        base = len(verts)
        for a in (a0 + 0.004, a0 + 0.02):
            for i in range(6):
                t = 2 * math.pi * i / 6
                verts.append(tuple(c + Vector((a, 0.0105 * math.cos(t), 0.0105 * math.sin(t)))))
        for i in range(6):
            i2 = (i + 1) % 6
            faces.append((base + i, base + i2, base + 6 + i2, base + 6 + i))
        faces.append(tuple(base + 6 + i for i in range(6)))
        centres += [c + Vector((a0 + 0.012, 0, 0))] * 7
    faces = outward(verts, faces, lambda i: centres[i])
    return mesh_object(name, verts, faces, [M["chrome"]], smooth=False)


def disc(name, M):
    """Ventilated disc: two faces with the vanes' dark gap between them."""
    prof = [(0.095, -0.055), (0.162, -0.055), (0.162, -0.023), (0.095, -0.023), (0.095, -0.055)]
    d = lathe(name, prof, 44, [M["brake"]], sharp_angle=40)
    bell = lathe(name + "_bell", [(0.0, -0.02), (0.095, -0.02), (0.095, -0.04)], 32, [M["trim"]], sharp_angle=40)
    return join(name, [d, bell])


def wheel(name, M, x, y):
    R, w = TIRE["radius"], TIRE["width"]
    parts = [tire(name, R, w, M), rim(name + "_rim", w, M), spokes(name + "_sp", w, M),
             hub(name + "_hub", w, M), nuts(name + "_nut", w, M), disc(name + "_disc", M)]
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


def caliper(M, x, y, front):
    """A four-piston block over the back of the disc, fixed to the body."""
    R = TIRE["radius"]
    side = 1 if x > 0 else -1
    verts, faces = [], []
    a_in, a_out = -0.082, -0.002
    span = range(150, 211, 10) if front else range(160, 201, 10)
    angs = [math.radians(a) for a in span]
    for ang in angs:
        for r in (0.120, 0.178):
            for a in (a_in, a_out):
                verts.append((x + side * a, y + r * math.cos(ang), R + r * math.sin(ang)))
    n, m = 4, len(angs) - 1
    for j in range(m):
        b, c = j * n, (j + 1) * n
        faces += [(b + 0, b + 1, c + 1, c + 0), (b + 2, c + 2, c + 3, b + 3),
                  (b + 0, c + 0, c + 2, b + 2), (b + 1, b + 3, c + 3, c + 1)]
    last = m * n
    faces += [(0, 2, 3, 1), (last, last + 1, last + 3, last + 2)]
    centre = Vector((x + side * (a_in + a_out) / 2, y - 0.15, R))
    faces = outward(verts, faces, lambda i: centre)
    ob = mesh_object("caliper", verts, faces, [M["caliper"]], smooth=False)
    shade(ob, 40)
    return ob


def build(M):
    M["wheel"] = mat("wheel_alloy", "#5c5e60", metallic=1.0, rough=0.32)
    M["caliper"] = mat("caliper_gold", "#a8741e", metallic=0.3, rough=0.4)
    wheels, calipers = [], []
    for name, half, y, front in (("wheel_f", HALF_TRACK_F, AXLE_F, True), ("wheel_r", HALF_TRACK_R, AXLE_R, False)):
        for side, sx in (("l", -1), ("r", 1)):
            x = sx * half
            wheels.append(wheel(name + side, M, x, y))
            calipers.append(caliper(M, x, y, front))
    return wheels, calipers
