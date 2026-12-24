"""Exterior details: the hoop rear wing, the tail's plate, valance and exhaust tips, shut lines and handles."""
import math

from mathutils import Vector

from kit import parts
from kit.common import airfoil, mesh_object, mirror_x, outward, patch, prism, rounded_rect, shade, slab, surface_frame


def hoop_path(y, foot_x, top_x, foot_z, top_z, r, n_arc=8, n_up=6, n_top=16):
    """Inverted-U centreline in the x-z plane at depth y, from the left foot to the right."""
    pts = []
    for i in range(n_up):
        f = i / n_up
        pts.append(Vector((-foot_x + (foot_x - top_x) * f, y, foot_z + (top_z - r - foot_z) * f)))
    for i in range(n_arc + 1):
        a = math.radians(180 - 90 * i / n_arc)
        pts.append(Vector((-top_x + r + r * math.cos(a), y, top_z - r + r * math.sin(a))))
    for i in range(1, n_top // 2 + 1):
        pts.append(Vector((-top_x + r + 2 * (top_x - r) * i / n_top, y, top_z)))
    # The right half, from beside the middle point down.
    return pts + [Vector((-p.x, p.y, p.z)) for p in reversed(pts[:-1])]


def wing(M):
    """Tall hoop wing over the deck: one airfoil swept up, across and down."""
    path = hoop_path(-1.985, 0.64, 0.70, 0.95, 1.215, 0.09)
    chord, alpha = 0.21, math.radians(9)
    D = Vector((0, -math.cos(alpha), math.sin(alpha)))      # leading edge to trailing edge
    foil = airfoil()
    verts, faces, centres = [], [], []
    for i, p in enumerate(path):
        t = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        d = (D - t * D.dot(t)).normalized()
        nrm = t.cross(Vector((0, 1, 0))).normalized()
        # Struts are slimmer than the blade.
        top = max(0.0, min(1.0, (p.z - 1.05) / 0.12))
        c = chord * (0.6 + 0.4 * top)
        for s, h in foil:
            verts.append(tuple(p + d * (s - 0.35) * c + nrm * h * c))
    m = len(foil)
    for i in range(len(path) - 1):
        for j in range(m):
            j2 = (j + 1) % m
            faces.append((i * m + j, i * m + j2, (i + 1) * m + j2, (i + 1) * m + j))
            centres.append((path[i] + path[i + 1]) / 2)
    faces = outward(verts, faces, lambda k: centres[k])
    ob = mesh_object("wing", verts, faces, [M["paint"]], smooth=False)
    shade(ob, 60)
    return ob


def shut_lines(ref, M):
    """Panel gaps for the doors, hood and hatch, cut as thin strips of the body surface."""
    X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
    right = [
        slab((0.8, 0.56, 0.235), (0.8, 0.56, 0.885), X),          # door front
        slab((0.8, -0.955, 0.235), (0.8, -0.955, 0.93), X),       # door rear
        slab((0.8, -0.955, 0.235), (0.8, 0.56, 0.235), X),        # door bottom
        slab((0.665, 0.65, 0.8), (0.665, 1.97, 0.8), Z),          # hood side
        slab((0.70, -1.72, 0.975), (0.70, -2.25, 0.975), Z, 0.05),  # hatch side
    ]
    across = [
        slab((-0.665, 0.65, 0.9), (0.665, 0.65, 0.9), Z),         # hood rear
        slab((-0.665, 1.97, 0.7), (0.665, 1.97, 0.7), Z),         # hood front
        slab((-0.70, -2.2, 0.885), (0.70, -2.2, 0.885), Y),       # hatch bottom
    ]
    out = []
    for i, c in enumerate(right + across):
        p = patch(ref, c, f"shut_{i}", M["trim"], 0.0006)
        out.append(p)
        if i < len(right):
            out.append(mirror_x(p, p.name + "_l"))
    return out


def handles(ref, M):
    p, n, u, v = surface_frame(ref, (2.0, -0.80, 0.805), (-1, 0, 0))
    h = patch(ref, prism(rounded_rect(0.13, 0.026, 0.012), p, u, v, n, 0.1), "handle", M["satin"], 0.0012)
    return [h, mirror_x(h, "handle_l")]


def aero(ref, M):
    """Black chin lip and corner ducts, cut from the body surface."""
    lip = patch(ref, prism(rounded_rect(2.0, 0.8, 0.05), (0, 2.15, 0.19), (1, 0, 0), (0, 1, 0), (0, 0, 1), 0.025),
                "lip", M["trim"], 0.0012)
    p, n, u, v = surface_frame(ref, (1.05, 2.9, 0.268), (-0.5, -1, 0))
    duct = patch(ref, prism(rounded_rect(0.15, 0.062, 0.026), p, u, v, n, 0.1), "duct", M["trim"], 0.0012)
    return [lip, duct, mirror_x(duct, "duct_l")]


def build(shell, ref, M):
    """(wing, parts of the body, what lies on the paint); cuts the tail's openings into the shell."""
    solid = parts.valance(shell, ref, 0.418, 0.74, 0.085, M) + parts.exhaust(shell, ref, 0.52, 0.392, 0.043, M)
    return (wing(M), solid,
            parts.plate(shell, ref, 0.565, "SUPERO", M) + shut_lines(ref, M) + handles(ref, M) + aero(ref, M))
