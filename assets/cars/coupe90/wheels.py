"""Wheels: tire, five-spoke rim, hub and brake disc, one node per corner.

Each wheel's origin is its centre and it spins about its x axis. Sizes come
from spec.rs: 235/45R17 front, 255/40R17 rear. Calipers do not spin, so they
are returned separately and go with the body.
"""
import math

import bmesh
from mathutils import Matrix, Vector

from common import AXLE_F, AXLE_R, RIM_R, TIRE_F, TIRE_R, join, lathe, mesh_object, shade

SPOKES = 5


def tire(name, R, w, M):
    h = w / 2
    b = RIM_R + 0.004
    prof = [(b, -h + 0.012), (b + 0.02, -h + 0.002), (R - 0.045, -h), (R - 0.014, -h + 0.008),
            (R - 0.002, -h + 0.03), (R, -h + 0.05), (R, h - 0.05), (R - 0.002, h - 0.03),
            (R - 0.014, h - 0.008), (R - 0.045, h), (b + 0.02, h - 0.002), (b, h - 0.012)]
    return lathe(name, prof, 72, [M["rubber"]])


def rim(name, w, M):
    h = w / 2
    prof = [(0.222, h - 0.030), (0.2265, h - 0.014), (0.2245, h - 0.005), (0.216, h - 0.003),
            (0.207, h - 0.009), (0.203, h - 0.02), (0.203, -h + 0.02), (0.18, -h + 0.02)]
    return lathe(name, prof, 72, [M["alloy"]], sharp_angle=55)


def outward(verts, faces, centre_of):
    """Flip faces so each normal points away from centre_of(face index)."""
    out = []
    for i, f in enumerate(faces):
        p = [Vector(verts[k]) for k in f]
        n = (p[1] - p[0]).cross(p[2] - p[0])
        if len(p) == 4:
            n = (p[2] - p[0]).cross(p[3] - p[1])
        c = sum(p, Vector()) / len(p)
        out.append(f if n.dot(c - centre_of(i)) >= 0 else f[::-1])
    return out


def spokes(name, w, M):
    """Five dished spokes, wider at the rim, with rounded front edges."""
    h = w / 2
    verts, faces, centres = [], [], []
    radii = [0.055, 0.08, 0.11, 0.14, 0.17, 0.195, 0.212]
    for s in range(SPOKES):
        phi = 2 * math.pi * s / SPOKES + math.pi / 2
        er = Vector((0, math.cos(phi), math.sin(phi)))
        et = Vector((0, -math.sin(phi), math.cos(phi)))
        base = len(verts)
        ring_centres = []
        for r in radii:
            f = (r - radii[0]) / (radii[-1] - radii[0])
            W = 0.042 + 0.026 * f
            af = h - 0.052 + 0.03 * f ** 1.5           # front face, dished outwards to the rim
            th = 0.03
            sec = [(-W / 2, af - th), (-W / 2, af - 0.008), (-W / 2 + 0.004, af - 0.002), (-W / 2 + 0.012, af),
                   (W / 2 - 0.012, af), (W / 2 - 0.004, af - 0.002), (W / 2, af - 0.008), (W / 2, af - th)]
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
    ob = mesh_object(name, verts, faces, [M["alloy"]], smooth=False)
    shade(ob, 50)
    return ob


def hub(name, w, M):
    h = w / 2
    a0 = h - 0.05
    prof = [(0.0, a0 + 0.016), (0.03, a0 + 0.014), (0.05, a0 + 0.008), (0.062, a0 + 0.002),
            (0.066, a0 - 0.01), (0.066, a0 - 0.04)]
    return lathe(name, prof, 40, [M["alloy"]], sharp_angle=40)


def nuts(name, w, M):
    h = w / 2
    a0 = h - 0.05
    verts, faces, centres = [], [], []
    for s in range(SPOKES):
        phi = 2 * math.pi * (s + 0.5) / SPOKES + math.pi / 2
        c = Vector((0, math.cos(phi), math.sin(phi))) * 0.05
        base = len(verts)
        for a in (a0, a0 + 0.016):
            for i in range(6):
                t = 2 * math.pi * i / 6
                verts.append(tuple(c + Vector((a, 0.011 * math.cos(t), 0.011 * math.sin(t)))))
        for i in range(6):
            i2 = (i + 1) % 6
            faces.append((base + i, base + i2, base + 6 + i2, base + 6 + i))
        faces.append(tuple(base + 6 + i for i in range(6)))
        centres += [c + Vector((a0 + 0.008, 0, 0))] * 7
    faces = outward(verts, faces, lambda i: centres[i])
    return mesh_object(name, verts, faces, [M["chrome"]], smooth=False)


def disc(name, M):
    prof = [(0.09, -0.045), (0.16, -0.045), (0.16, -0.017), (0.09, -0.017), (0.09, -0.045)]
    return lathe(name, prof, 48, [M["brake"]], sharp_angle=40)


def wheel(name, spec, M, x, y):
    R, w = spec["radius"], spec["width"]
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


def caliper(spec, M, x, y):
    """A block straddling the back of the disc, fixed to the body."""
    R = spec["radius"]
    side = 1 if x > 0 else -1
    verts, faces = [], []
    a_in, a_out = -0.075, -0.005
    for k, ang in enumerate([math.radians(a) for a in range(155, 206, 10)]):
        for r in (0.125, 0.178):
            for a in (a_in, a_out):
                verts.append((x + side * a, y + r * math.cos(ang), R + r * math.sin(ang)))
    n = 4
    for j in range(5):
        b, c = j * n, (j + 1) * n
        faces += [(b + 0, b + 1, c + 1, c + 0), (b + 2, c + 2, c + 3, b + 3),
                  (b + 0, c + 0, c + 2, b + 2), (b + 1, b + 3, c + 3, c + 1)]
    faces += [(0, 2, 3, 1), (20, 21, 23, 22)]
    centre = Vector((x + side * (a_in + a_out) / 2, y - 0.15, R))
    faces = outward(verts, faces, lambda i: centre)
    return mesh_object("caliper", verts, faces, [M["caliper"]], smooth=False)


def build(M):
    wheels, calipers = [], []
    for name, spec, y in (("wheel_f", TIRE_F, AXLE_F), ("wheel_r", TIRE_R, AXLE_R)):
        for side, sx in (("l", -1), ("r", 1)):
            x = sx * spec["half_track"]
            wheels.append(wheel(name + side, spec, M, x, y))
            calipers.append(caliper(spec, M, x, y))
    return wheels, calipers
