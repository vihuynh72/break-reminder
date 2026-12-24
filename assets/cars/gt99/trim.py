"""Exterior trim laid on the body: shut lines, window surrounds, handles and badges' absence.

Lines are ribbons dropped onto the clean shell by ray casts, so they follow
its curves and stay a fixed width wherever they run.
"""
import math

from mathutils import Vector

import shell
from kit.common import mesh_object, mirror_x, patch, prism, rounded_rect, surface_frame
from layout import AXLE_F, AXLE_R, TIRE


def rounded_poly(pts, r, n=4):
    """Closed outline through pts (counter-clockwise (a, b) pairs) with each corner rounded by r."""
    out = []
    N = len(pts)
    for i in range(N):
        p0, p1, p2 = (Vector(pts[(i + j) % N]) for j in (-1, 0, 1))
        a, b = (p0 - p1).normalized(), (p2 - p1).normalized()
        half = a.angle(b) / 2
        d = min(r / math.tan(half), (p0 - p1).length / 2, (p2 - p1).length / 2)
        rr = d * math.tan(half)
        s, e = p1 + a * d, p1 + b * d
        c = p1 + (a + b).normalized() * (rr / math.sin(half))
        a0 = math.atan2(s.y - c.y, s.x - c.x)
        a1 = math.atan2(e.y - c.y, e.x - c.x)
        da = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
        out += [(c.x + rr * math.cos(a0 + da * j / n), c.y + rr * math.sin(a0 + da * j / n)) for j in range(n + 1)]
    return out


def ribbon(ref, line, toward, width, material, name="line", offset=0.0007):
    """A strip width wide along line (points just off the surface), each point dropped
    onto ref by a ray along toward, lifted offset along the surface normal. A negative
    offset puts it inside the shell, facing in."""
    toward = Vector(toward).normalized()
    hits = []
    for p in line:
        ok, h, n, _ = ref.ray_cast(Vector(p) - toward * 0.4, toward)
        if ok:
            hits.append((h, n))
    verts, faces = [], []
    for i, (h, n) in enumerate(hits):
        a = hits[max(i - 1, 0)][0]
        b = hits[min(i + 1, len(hits) - 1)][0]
        side = n.cross(b - a).normalized() * width / 2
        verts += [h - side + n * offset, h + side + n * offset]
    for i in range(len(hits) - 1):
        f = (2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1)
        e = (verts[f[1]] - verts[f[0]]).cross(verts[f[3]] - verts[f[0]])
        faces.append(f if e.dot(hits[i][1]) * offset > 0 else f[::-1])
    return mesh_object(name, verts, faces, [material])


def polyline(pts, step=0.02):
    """pts resampled to about step apart."""
    out = []
    for a, b in zip(pts, pts[1:]):
        a, b = Vector(a), Vector(b)
        n = max(1, int((b - a).length / step))
        out += [a + (b - a) * i / n for i in range(n)]
    return out + [Vector(pts[-1])]


def section_line(k, frac, y0, y1, step=0.02):
    """Points a share frac of the way from control point k to k+1, from y0 to y1, just outside."""
    n = max(2, int(abs(y1 - y0) / step))
    out = []
    for i in range(n + 1):
        y = y0 + (y1 - y0) * i / n
        a, b = shell.point(k, "main", y), shell.point(k + 1, "main", y)
        out.append(a + (b - a) * frac + Vector((0.03, 0, 0)))
    return out


def shut_lines(ref, M):
    """Panel gaps on the right side and across the car; the side ones are mirrored."""
    t = M["gap"]
    X, Z = (-1, 0, 0), (0, 0, -1)
    right = [
        ribbon(ref, polyline([(0.95, 0.955, 0.25), (0.95, 0.955, 0.93)]), X, 0.004, t, "door_front"),
        ribbon(ref, polyline([(0.95, -0.43, 0.25), (0.95, -0.43, 0.94)]), X, 0.004, t, "door_rear"),
        ribbon(ref, polyline([(0.95, -0.43, 0.25), (0.95, 0.955, 0.25)]), X, 0.004, t, "door_bottom"),
        ribbon(ref, polyline([(0.712, 1.03, 1.2), (0.712, 2.14, 1.2)]), Z, 0.004, t, "hood_side"),
        ribbon(ref, polyline([(0.60, -1.40, 1.2), (0.60, -2.215, 1.2)]), Z, 0.004, t, "deck_side"),
        ribbon(ref, polyline([(0.375, -2.6, 0.965), (0.375, -2.6, 0.745)]), (0, 1, 0), 0.004, t, "lid_side"),
        ribbon(ref, polyline([(0.95, -1.70, 0.71), (0.95, -2.02, 0.71)]), X, 0.004, t, "bumper_rear_side"),
    ]
    across = [
        ribbon(ref, polyline([(-0.712, 1.03, 1.2), (0.712, 1.03, 1.2)]), Z, 0.004, t, "hood_rear"),
        ribbon(ref, polyline([(-0.60, -1.40, 1.2), (0.60, -1.40, 1.2)]), Z, 0.004, t, "deck_front"),
        ribbon(ref, polyline([(-0.375, -2.6, 0.745), (0.375, -2.6, 0.745)]), (0, 1, 0), 0.004, t, "lid_bottom"),
        ribbon(ref, polyline([(-0.86, -2.6, 0.715), (0.86, -2.6, 0.715)]), (0, 1, 0), 0.004, t, "bumper_rear"),
        ribbon(ref, polyline([(-0.80, 2.6, 0.655), (0.80, 2.6, 0.655)]), (0, -1, 0), 0.004, t, "bumper_front"),
    ]
    # The lid's top corners turn down over the deck's rear edge into its sides.
    edge = [Vector((0.60, -2.2, 1.2))] + [Vector((0.60 - 0.225 * i / 8, -2.30 - 0.1 * i / 8, 1.0 - 0.035 * i / 8))
                                          for i in range(9)]
    right.append(ribbon(ref, polyline(edge, 0.01), (0, 0.6, -0.8), 0.004, t, "lid_corner"))
    return right + [mirror_x(o, o.name + "_l") for o in right] + across


def window_trim(ref, M):
    """Satin black surrounds: along the top of the side glass, the belt, and the quarter
    window's leaning rear edge."""
    s = M["satin"]
    X = (-1, 0, 0)
    top = ribbon(ref, section_line(9, 0.12, shell.Y_COWL - 0.02, -1.0), X, 0.016, s, "dlo_top")
    belt = ribbon(ref, section_line(7, 0.03, shell.Y_COWL, -1.02), X, 0.012, s, "belt")
    zs = [0.962 + i * 0.01 for i in range(29)]
    edge = [(0.95, shell.quarter_glass_rear(z), z) for z in zs]
    rear = ribbon(ref, edge, X, 0.036, s, "quarter_edge")
    parts = [top, belt, rear]
    return parts + [mirror_x(o, o.name + "_l") for o in parts]


def handles(ref, M):
    """Door pulls, and the filler flap's outline on the right rear quarter."""
    p, n, u, v = surface_frame(ref, (2.0, -0.30, 0.835), (-1, 0, 0))
    h = patch(ref, prism(rounded_rect(0.15, 0.03, 0.012), p, u, v, n, 0.1), "handle", M["satin"], 0.0015)
    flap = [(0.95, -1.62 + a, 0.86 + b) for a, b in rounded_rect(0.14, 0.12, 0.02, 3)]
    f = ribbon(ref, polyline(flap + flap[:1], 0.01), (-1, 0, 0), 0.003, M["gap"], "fuel_flap")
    return [h, mirror_x(h, "handle_l"), f]


def arch_lips(ref, M):
    """A rolled lip standing proud round each arch, so the flares read from the side."""
    out = []
    for y in (AXLE_F, AXLE_R):
        ring = [(1.5, y + (shell.ARCH_R + 0.016) * math.cos(a), TIRE["radius"] + (shell.ARCH_R + 0.016) * math.sin(a))
                for a in (math.radians(-8 + 196 * i / 48) for i in range(49))]
        lip = ribbon(ref, ring, (-1, 0, 0), 0.026, M["paint"], "arch_lip", offset=0.005)
        out += [lip, mirror_x(lip, "arch_lip_l")]
    return out


def build(ref, M):
    return shut_lines(ref, M) + window_trim(ref, M) + handles(ref, M) + arch_lips(ref, M)
