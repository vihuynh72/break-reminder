"""The deep front bumper's openings, the splitter, the rear diffuser and the wheel-arch liners.

Openings are holes cut in the shell with a dark pocket behind each, so the
car is never seen through; the main intake and the grille carry a mesh.
"""
import math

from mathutils import Vector

from kit.common import mat, mesh_object, mirror_x, patch, prism, rounded_rect
from layout import AXLE_F, AXLE_R, HALF_TRACK_F, HALF_TRACK_R, TIRE
from shell import ARCH_R
from trim import rounded_poly

FRONT = (0, 1, 0)
GRILLE = rounded_poly([(-0.27, 0.714), (0.27, 0.714), (0.27, 0.766), (-0.27, 0.766)], 0.012)
INTAKE = rounded_poly([(-0.345, 0.300), (0.345, 0.300), (0.330, 0.520), (-0.330, 0.520)], 0.03)
DUCT = rounded_poly([(0.50, 0.305), (0.74, 0.315), (0.725, 0.430), (0.515, 0.430)], 0.022)
SLOT = rounded_poly([(0.44, 0.500), (0.60, 0.500), (0.60, 0.566), (0.452, 0.566)], 0.012)


def mirrored(outline):
    return [(-a, b) for a, b in reversed(outline)]


def openings():
    """Every hole in the front, as seen from ahead."""
    out = [GRILLE, INTAKE]
    for o in (DUCT, SLOT):
        out += [o, mirrored(o)]
    return out


def cutters(M):
    """Prisms reaching 9 cm into the nose: cut, they leave a dark pocket behind each hole."""
    M["intake"] = mat("intake", "#0a0a0b", rough=0.9)
    return [prism(o, (0, 2.3, 0), (1, 0, 0), (0, 0, 1), FRONT, 0.13, mats=[M["intake"]]) for o in openings()]


def lattice(name, x0, x1, z0, z1, y, M, pitch=0.026, w=0.0035):
    """Diamond mesh of flat bars facing forward, clipped to a rectangle."""
    verts, faces = [], []

    def bar(p, q):
        d = (q - p).normalized()
        s = Vector((-d.z, 0, d.x)) * w / 2
        b = len(verts)
        verts.extend([p - s, q - s, q + s, p + s])
        faces.append((b, b + 3, b + 2, b + 1))

    for sign in (1, -1):
        c = -(x1 - x0) - (z1 - z0)
        while c < (x1 - x0) + (z1 - z0):
            # The line x - x0 = sign * (z - z0) + c, clipped to the box.
            pts = []
            for z in (z0, z1):
                x = x0 + sign * (z - z0) + c
                if x0 <= x <= x1:
                    pts.append(Vector((x, y, z)))
            for x in (x0, x1):
                z = z0 + sign * (x - x0 - c)
                if z0 < z < z1:
                    pts.append(Vector((x, y, z)))
            if len(pts) >= 2:
                bar(pts[0], pts[1])
            c += pitch
    ob = mesh_object(name, verts, faces, [M["satin"]], smooth=False)
    for p in ob.data.polygons:
        if p.normal.y < 0:
            p.flip()
    return ob


def grilles(M):
    return [lattice("intake_mesh", -0.33, 0.33, 0.31, 0.51, 2.235, M),
            lattice("grille_mesh", -0.26, 0.26, 0.718, 0.762, 2.185, M, pitch=0.02)]


def splitter(ref, M):
    """A black blade under the bumper, standing a little proud of it, and the lip it hangs from."""
    def out(origin, d):
        ok, p, n, _ = ref.ray_cast(Vector(origin), Vector(d))
        return (p.x + n.x * 0.03, p.y + n.y * 0.03)
    side = [out((1.5, y, 0.215), (-1, 0, 0)) for y in (1.95, 2.0, 2.04)]
    corner = [out((0.62 + 0.4 * math.cos(a), 2.0 + 0.4 * math.sin(a), 0.215),
                  (-math.cos(a), -math.sin(a), 0)) for a in (math.radians(10 + 70 * i / 8) for i in range(9))]
    face = [out((x, 3.0, 0.215), (0, -1, 0)) for x in (0.6 - 1.2 * i / 12 for i in range(13))]
    right = side + corner
    outline = right + face + [(-a, b) for a, b in reversed(right)]
    blade = prism(outline, (0, 0, 0.162), (1, 0, 0), (0, 1, 0), (0, 0, 1), 0.005, "splitter", [M["trim"]])
    lip = patch(ref, prism(rounded_rect(2.0, 0.8, 0.05), (0, 2.2, 0.21), (1, 0, 0), (0, 1, 0), (0, 0, 1), 0.04),
                "lip", M["trim"], 0.0012)
    return [blade, lip]


def diffuser(ref, M):
    under = patch(ref, prism(rounded_rect(2.0, 0.6, 0.05), (0, -2.4, 0.30), (1, 0, 0), (0, 1, 0), (0, 0, 1), 0.065),
                  "diffuser", M["trim"], 0.0012)
    fins = [prism(rounded_rect(0.006, 0.07, 0.002, 1), (x, -2.21, 0.255), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.08,
                  "fin", [M["trim"]]) for x in (-0.24, -0.08, 0.08, 0.24)]
    return [under] + fins


def liner(x_in, x_out, y, M, n=28):
    """The arch's roof and inner wall, dark, facing the wheel."""
    z0 = TIRE["radius"]
    r = ARCH_R - 0.004
    verts, faces = [], []
    angs = [math.radians(-15 + 210 * i / n) for i in range(n + 1)]
    for a in angs:
        for x in (x_in, x_out):
            verts.append((x, y + r * math.cos(a), z0 + r * math.sin(a)))
    for i in range(n):
        faces.append((2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1))
    # The wall: a fan from the axle line to the arch, facing out.
    c = len(verts)
    verts.append((x_in, y, z0 - 0.05))
    faces += [(c, 2 * (i + 1), 2 * i) for i in range(n)]
    ob = mesh_object("liner", verts, faces, [M["intake"]], smooth=False)
    # Faces must look at the wheel: flip any whose normal points away from the arch's centre.
    me = ob.data
    for p in me.polygons:
        to_axis = Vector((x_out, y, z0)) - p.center
        if p.index >= n:
            to_axis = Vector((1, 0, 0))
        if p.normal.dot(to_axis) < 0:
            p.flip()
    me.update()
    return ob


def liners(M):
    out = []
    for y, half in ((AXLE_F, HALF_TRACK_F), (AXLE_R, HALF_TRACK_R)):
        right = liner(half - 0.17, 0.865, y, M)
        out += [right, mirror_x(right, "liner_l")]
    return out


def build(ref, M):
    """Parts that join the body (call after the openings are cut)."""
    return grilles(M) + splitter(ref, M) + diffuser(ref, M) + liners(M)
