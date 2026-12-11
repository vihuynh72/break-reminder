"""The three mirrors: housings, and flat glass quads the game textures with live views.

Each quad faces the driver's eye, aimed so the eye sees along the given
direction behind the car. UVs run 0..1, u to the viewer's right, v up; the
node's origin is the quad centre.
"""
import bmesh
from mathutils import Vector

from common import EYE, mesh_object, prism, rounded_rect, set_origin, shade

UP = Vector((0, 0, 1))


def aim(centre, look):
    """Normal, right and up of a mirror at centre that shows the eye the direction look."""
    d = (Vector(centre) - EYE).normalized()
    n = (Vector(look).normalized() - d).normalized()
    u = UP.cross(n).normalized()
    return n, u, n.cross(u)


def quad(name, c, n, u, v, w, h, material):
    c = Vector(c)
    verts = [c - u * w / 2 - v * h / 2, c + u * w / 2 - v * h / 2, c + u * w / 2 + v * h / 2, c - u * w / 2 + v * h / 2]
    ob = mesh_object(name, verts, [(0, 1, 2, 3)], [material], smooth=False)
    uv = ob.data.uv_layers.new(name="UVMap")
    for loop, co in zip(ob.data.loops, ((0, 0), (1, 0), (1, 1), (0, 1))):
        uv.data[loop.index].uv = co
    set_origin(ob, c)
    return ob


def pod(name, c, n, u, v, w, h, depth, material, r=0.024):
    """Housing behind a mirror glass: open rim round the glass, rounded nose forward."""
    c = Vector(c)
    outline = rounded_rect(w + 0.02, h + 0.02, r, 4)
    rings = [(-0.004, 0.0), (-0.004, 0.9), (0.006, 0.95), (0.007, 1.0)]
    for i in range(1, 9):
        t = i / 8
        rings.append((-depth * t, (1 - t ** 2.2) ** (1 / 2.2)))
    m = len(outline)
    verts = [c + n * o + (u * a + v * b) * s for o, s in rings for a, b in outline]
    faces = [(j * m + i, j * m + (i + 1) % m, (j + 1) * m + (i + 1) % m, (j + 1) * m + i)
             for j in range(len(rings) - 1) for i in range(m)]
    ob = mesh_object(name, verts, faces, [material], smooth=False)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=1e-7)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(ob.data)
    bm.free()
    shade(ob, 45)
    return ob


def arm(p0, p1, w, h, material, name="arm"):
    p0, p1 = Vector(p0), Vector(p1)
    n = (p1 - p0).normalized()
    u = UP.cross(n).normalized() if abs(n.z) < 0.9 else Vector((1, 0, 0))
    ob = prism(rounded_rect(w, h, min(w, h) * 0.45, 3), (p0 + p1) / 2, u, n.cross(u), n,
               (p1 - p0).length / 2, name, [material])
    shade(ob, 45)
    return ob


def build(M):
    """(mirror quads by node name, housings for the body, housing for the interior)"""
    quads, outside, inside = {}, [], []
    for side, sx, x, z in (("left", -1, 0.965, 0.932), ("right", 1, 1.02, 0.935)):
        # Placed by ray casts from the eye: the right one sits further out to clear the
        # A-pillar trim and the dash top, about 50 degrees right of straight ahead. The
        # arm runs low, under the glass as the driver sees it.
        c = Vector((sx * x, 0.43, z))
        n, u, v = aim(c, (sx * 0.10, -1, -0.02))
        quads["mirror_" + side] = quad("mirror_" + side, c + n * 0.001, n, u, v, 0.18, 0.10, M["mirror"])
        outside.append(pod("mirror_pod", c, n, u, v, 0.18, 0.10, 0.09, M["paint"]))
        outside.append(arm((sx * 0.75, 0.50, 0.865), (sx * (x - 0.035), 0.475, z - 0.045), 0.07, 0.026, M["trim"]))
    # High and forward under the glass, so it hangs above the road ahead, not over it.
    c = Vector((0.0, -0.03, 1.14))
    n, u, v = aim(c, (0, -1, -0.02))
    quads["mirror_center"] = quad("mirror_center", c + n * 0.001, n, u, v, 0.24, 0.066, M["mirror"])
    inside.append(pod("rear_view_pod", c, n, u, v, 0.24, 0.066, 0.035, M["plastic"], r=0.02))
    inside.append(arm(c + v * 0.03 - n * 0.02, (0, -0.12, 1.215), 0.02, 0.012, M["plastic"]))
    return quads, outside, inside
