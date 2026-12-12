"""Wheels: tire, a flat five-spoke forged rim with swept windows, hub and disc.

Each wheel's origin is its centre and it spins about its x axis: 205/50R15
front and 225/50R16 rear, as the spec has them. Calipers do not spin, so
they are returned separately and go with the body.
"""
import math

import bmesh
from mathutils import Matrix, Vector

from common import boolean, join, lathe, mesh_object, prism, shade
from layout import AXLE_F, AXLE_R, TIRE_F, TIRE_R
from wheels import caliper, outward

SPOKES = 5


def rounded(poly, passes=3):
    """Chaikin corner cutting: rounds a closed outline's corners."""
    for _ in range(passes):
        out = []
        for i, a in enumerate(poly):
            b = poly[(i + 1) % len(poly)]
            out += [(0.75 * a[0] + 0.25 * b[0], 0.75 * a[1] + 0.25 * b[1]),
                    (0.25 * a[0] + 0.75 * b[0], 0.25 * a[1] + 0.75 * b[1])]
        poly = out
    return poly


def tire(name, spec, M):
    R, h, b = spec["radius"], spec["width"] / 2, spec["rim"] + 0.004
    prof = [(b, -h + 0.012), (b + 0.02, -h + 0.002), (R - 0.04, -h), (R - 0.013, -h + 0.008),
            (R - 0.002, -h + 0.03), (R, -h + 0.05), (R, h - 0.05), (R - 0.002, h - 0.03),
            (R - 0.013, h - 0.008), (R - 0.04, h), (b + 0.02, h - 0.002), (b, h - 0.012)]
    return lathe(name, prof, 56, [M["rubber"]])


def barrel(name, spec, M):
    r, h = spec["rim"], spec["width"] / 2
    prof = [(r + 0.016, h - 0.028), (r + 0.019, h - 0.013), (r + 0.015, h - 0.004), (r + 0.006, h - 0.002),
            (r - 0.004, h - 0.008), (r - 0.008, h - 0.02), (r - 0.008, -h + 0.02), (r - 0.03, -h + 0.02)]
    return lathe(name, prof, 56, [M["alloy"]], sharp_angle=55)


def face(name, spec, M):
    """The spoked face: a slightly dished disc with five swept windows cut through it."""
    r, h = spec["rim"] - 0.006, spec["width"] / 2
    a0 = h - 0.034
    # A closed loop, inwards across the front: lathe puts the outside on the left.
    prof = [(0.058, a0 - 0.008), (0.058, a0 - 0.016), (r * 0.55, a0 - 0.010), (r, a0 + 0.002), (r, a0 + 0.012),
            (r * 0.55, a0 + 0.004), (0.066, a0), (0.058, a0 - 0.008)]
    disc = lathe(name, prof, 50, [M["alloy"], M["brake"]], smooth=False)
    for s in range(SPOKES):
        phi = 2 * math.pi * s / SPOKES
        r0, r1 = 0.082, r - 0.018
        # A window: narrow at the hub, wide at the rim, its outer edge swept on round.
        pts = [(r0, phi - 0.23), (r0, phi + 0.23), (r1, phi + 0.56), (r1, phi - 0.22)]
        poly = rounded([(rr * math.cos(t), rr * math.sin(t)) for rr, t in pts])
        cut = prism(poly, (a0, 0, 0), (0, 1, 0), (0, 0, 1), (1, 0, 0), 0.06)
        # The window's walls take the cutter's dark finish, so the opening reads from any angle.
        cut.data.materials.append(M["brake"])
        boolean(disc, cut)
    shade(disc, 50)
    return disc


def hub(name, spec, M):
    """Centre boss with five lug nuts."""
    a0 = spec["width"] / 2 - 0.034
    # Inwards across the front: lathe puts the outside on the left.
    boss = lathe(name, [(0.062, a0 - 0.02), (0.06, a0), (0.05, a0 + 0.004), (0.03, a0 + 0.006),
                        (0.0, a0 + 0.006)], 40, [M["alloy"]], sharp_angle=40)
    verts, faces, centres = [], [], []
    for s in range(SPOKES):
        phi = 2 * math.pi * (s + 0.5) / SPOKES
        c = Vector((0, math.cos(phi), math.sin(phi))) * 0.038
        base = len(verts)
        for a in (a0, a0 + 0.014):
            for i in range(6):
                t = 2 * math.pi * i / 6
                verts.append(tuple(c + Vector((a, 0.0095 * math.cos(t), 0.0095 * math.sin(t)))))
        for i in range(6):
            faces.append((base + i, base + (i + 1) % 6, base + 6 + (i + 1) % 6, base + 6 + i))
        faces.append(tuple(base + 6 + i for i in range(6)))
        centres += [c + Vector((a0 + 0.007, 0, 0))] * 7
    nuts = mesh_object(name + "_nut", verts, outward(verts, faces, lambda i: centres[i]), [M["chrome"]],
                       smooth=False)
    return [boss, nuts]


def disc(name, M):
    prof = [(0.085, -0.045), (0.141, -0.045), (0.141, -0.02), (0.085, -0.02), (0.085, -0.045)]
    return lathe(name, prof, 32, [M["brake"]], sharp_angle=40)


def backing(name, spec, M):
    """A dark disc behind the brake, so the windows read as openings rather than more silver."""
    return lathe(name, [(spec["rim"] - 0.01, -0.06), (0.0, -0.06)], 32, [M["trim"]], smooth=False)


def wheel(name, spec, M, x, y):
    parts = [tire(name, spec, M), barrel(name + "_rim", spec, M), face(name + "_face", spec, M),
             *hub(name + "_hub", spec, M), disc(name + "_disc", M), backing(name + "_back", spec, M)]
    ob = join(name, parts)
    if x < 0:
        ob.data.transform(Matrix.Scale(-1, 4, (1, 0, 0)))
        bm = bmesh.new()
        bm.from_mesh(ob.data)
        bmesh.ops.reverse_faces(bm, faces=bm.faces)
        bm.to_mesh(ob.data)
        bm.free()
    ob.location = (x, y, spec["radius"])
    return ob


def build(M):
    wheels, calipers = [], []
    for name, spec, y in (("wheel_f", TIRE_F, AXLE_F), ("wheel_r", TIRE_R, AXLE_R)):
        for side, sx in (("l", -1), ("r", 1)):
            x = sx * spec["half_track"]
            wheels.append(wheel(name + side, spec, M, x, y))
            calipers.append(caliper(spec, M, x, y))
    return wheels, calipers
