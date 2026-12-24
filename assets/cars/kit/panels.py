"""Cutting the skin into panels: gaps with rounded edges, openings with walls and lips, and
normals that ignore all of it.

A cut never disturbs a reflection, because every point left on the skin takes its normal from
the finer copy of the skin, not from the faces the cut left round it. Each object carries its
normals in the corner attribute `nrm`; `finish` turns them into the mesh's own at the end.

A gap is three things: a slot cut through the skin, and in it a strip that rolls the paint over
each edge and folds down into the dark. Panels are therefore islands of their own, joined only
by the strips, all with points a few centimetres apart: a later dent bends them together.
"""
import math

import bmesh
import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree
from mathutils.interpolate import poly_3d_calc

from kit.common import apply_modifiers, closed_mesh, copy_object, mat, mesh_object, prism, tint

# A gap's width, the rolled edge beside it, its depth. A line of 7 mm is hardly a pixel wide from the
# chase view and would break into dashes, so the paint darkens towards it over the rolled edges. Their
# inner lips are nearly black, or one that faces up would give the sky back as a white dotted line.
GAP, ROLL, DEEP = .0075, .0045, .014
SHADES = (.95, .08)

NAMES = "nrm"


def carve(ob, cutter, op="DIFFERENCE"):
    """A boolean whose new faces keep the cutter's material, however many the object has."""
    m = ob.modifiers.new("carve", "BOOLEAN")
    m.operation, m.object, m.solver, m.material_mode = op, cutter, "MANIFOLD", "TRANSFER"
    before = len(ob.data.polygons)
    apply_modifiers(ob)
    # A cutter that crosses itself makes the solver throw the solid away without a word.
    assert op == "INTERSECT" or len(ob.data.polygons) > before / 2, f"{cutter.name} destroyed {ob.name}"
    bpy.data.objects.remove(cutter)


class Skin:
    """A skin to cut and the fine copy that knows its true shape. nose_y is where the turn of the
    nose starts, the point `nose` looks at."""

    def __init__(self, ob, fine, nose_y=0.0):
        self.ob, self.nose_y = ob, nose_y
        me = fine.data
        self.points = [v.co.copy() for v in me.vertices]
        self.normals = [v.normal.copy() for v in me.vertices]
        self.polys = [tuple(p.vertices) for p in me.polygons]
        self.tree = BVHTree.FromPolygons(self.points, self.polys)
        self.fine = fine

    def _smooth(self, co, index):
        poly = self.polys[index]
        w = poly_3d_calc([self.points[i] for i in poly], co)
        return sum((self.normals[i] * k for i, k in zip(poly, w)), Vector()).normalized()

    def nearest(self, co):
        """The point of the skin nearest co and its normal there."""
        p, _, i, _ = self.tree.find_nearest(co)
        return p, self._smooth(p, i)

    def ray(self, origin, direction):
        p, _, i, _ = self.tree.ray_cast(Vector(origin), Vector(direction).normalized())
        assert p, f"a ray from {tuple(origin)} missed the skin"
        return p, self._smooth(p, i)

    def side(self, y, z, s=1):
        return self.ray((s * 3, y, z), (-s, 0, 0))

    def top(self, x, y):
        return self.ray((x, y, 3), (0, 0, -1))

    def rear(self, x, z):
        return self.ray((x, -4, z), (0, 1, 0))

    def front(self, x, z):
        return self.ray((x, 4, z), (0, -1, 0))

    def nose(self, bearing, z):
        """At a bearing round the turn of the nose, from the side (0) to dead ahead (90)."""
        c, s = math.cos(math.radians(bearing)), math.sin(math.radians(bearing))
        return self.ray((4 * c, self.nose_y + 4 * s, z), (-c, -s, 0))

    def wrap(self, *runs, s=1, step=.04, closed=False):
        """Drawn runs, each (look, [(a, b), ...]), laid on the skin one after the other, or on its
        other side if s is -1: (points, normals)."""
        got = []
        for look, outline in runs:
            got += [getattr(self, look)(a, b) for a, b in resample(outline, step if look != "nose" else 3.5)]
        out = [got[0]]
        for g in got[1:]:
            if (g[0] - out[-1][0]).length > .004:
                out.append(g)
        if closed and (out[0][0] - out[-1][0]).length < .004:
            out.pop()
        flip = Vector((s, 1, 1))
        return [p * flip for p, _ in out], [n * flip for _, n in out]

    def cut(self, cutter):
        carve(self.ob, cutter)

    def tag_normals(self, material):
        """Gives what is left of the skin, the faces in its own material, its true normals."""
        me = self.ob.data
        out = _attribute(self.ob)
        own = {i for i, m in enumerate(me.materials) if m == material}
        for f in me.polygons:
            if f.material_index not in own:
                continue
            c = f.center
            for li in f.loop_indices:
                co = me.vertices[me.loops[li].vertex_index].co
                # A hair inside the face, so that a sharp edge keeps a normal for each side.
                _, n = self.nearest(co.lerp(c, .06))
                out.data[li].vector = n if n.dot(f.normal) > .2 else f.normal


def _attribute(ob):
    a = ob.data.attributes
    return a.get(NAMES) or a.new(NAMES, "FLOAT_VECTOR", "CORNER")


def finish(ob):
    """Makes the normals gathered in `nrm` the mesh's own; a corner without one keeps its shading."""
    me = ob.data
    a = me.attributes.get(NAMES)
    if not a:
        return
    plain = [c.vector.copy() for c in me.corner_normals]
    me.shade_smooth()
    me.normals_split_custom_set([v.vector.normalized() if v.vector.length > .5 else plain[i]
                                 for i, v in enumerate(a.data)])
    me.attributes.remove(me.attributes[NAMES])


def rounded(corners, closed=False, n=4):
    """A polyline through (a, b[, radius]) corners, each rounded by its radius."""
    pts = [Vector(c[:2]) for c in corners]
    radius = [c[2] if len(c) > 2 else 0 for c in corners]
    out = []
    N = len(pts)
    for i, p in enumerate(pts):
        r = radius[i]
        if not r or (not closed and i in (0, N - 1)):
            out.append(tuple(p))
            continue
        a, b = (pts[i - 1] - p), (pts[(i + 1) % N] - p)
        reach = min(r / max(math.tan(a.angle(b) / 2), 1e-3), a.length * .49, b.length * .49)
        p0, p1 = p + a.normalized() * reach, p + b.normalized() * reach
        for k in range(n + 1):
            t = k / n
            out.append(tuple(p0 * (1 - t) ** 2 + p * 2 * t * (1 - t) + p1 * t * t))
    return out


def resample(outline, step):
    """The polyline with no stretch longer than step."""
    out = [Vector(outline[0])]
    for p in outline[1:]:
        p = Vector(p)
        d = p - out[-1]
        if d.length < 1e-6:
            continue
        n = max(1, math.ceil(d.length / step - .2))
        out += [out[-1] + d * (k / n) for k in range(1, n + 1)]
    return [tuple(p) for p in out]


def frame(points, normals, closed):
    """For each point the direction across the path, lying on the skin, stretched at corners."""
    N, out = len(points), []
    for i in range(N):
        a = points[i] - points[i - 1] if closed or i else None
        b = points[(i + 1) % N] - points[i] if closed or i < N - 1 else None
        ca = normals[i].cross(a).normalized() if a and a.length > 1e-9 else None
        cb = normals[i].cross(b).normalized() if b and b.length > 1e-9 else None
        c = ((ca or cb) + (cb or ca)).normalized()
        out.append(c / max(c.dot(cb or ca), .5))
    return out


def tube(points, normals, across, lo, hi, up, down, closed, material):
    """A closed ribbon from lo to hi across the path, from up over the skin to down under it."""
    N = len(points)
    verts = [p + c * s + n * h for s, h in ((lo, up), (hi, up), (hi, -down), (lo, -down))
             for p, n, c in zip(points, normals, across)]
    faces = []
    for i in range(N if closed else N - 1):
        j = (i + 1) % N
        for a, b in ((0, 1), (1, 2), (2, 3), (3, 0)):
            faces.append((a * N + i, a * N + j, b * N + j, b * N + i))
    if not closed:
        faces += [(0, N, 2 * N, 3 * N), (4 * N - 1, 3 * N - 1, 2 * N - 1, N - 1)]
    return closed_mesh("slot", verts, faces, [material])


def strip(points, normals, across, profile, closed, materials, name="strip", shades=None):
    """A band along the path. profile: (across, height, lean of the normal in degrees towards
    +across, material index of the face after it), ...; shades, how light each of its lines is."""
    N, P = len(points), len(profile)
    verts, vn = [], []
    for s, h, lean, _ in profile:
        c, t = math.cos(math.radians(lean)), math.sin(math.radians(lean))
        for p, n, a in zip(points, normals, across):
            verts.append(p + a * s + n * h)
            vn.append((n * c + a.normalized() * t).normalized())
    faces, fm = [], []
    for k in range(P - 1):
        for i in range(N if closed else N - 1):
            j = (i + 1) % N
            f = [k * N + i, k * N + j, (k + 1) * N + j, (k + 1) * N + i]
            n = (verts[f[2]] - verts[f[0]]).cross(verts[f[3]] - verts[f[1]])
            w = vn[f[0]] + vn[f[2]] + vn[f[1]] + vn[f[3]]
            faces.append(f if n.dot(w) >= 0 else f[::-1])
            fm.append(profile[k][3])
    ob = mesh_object(name, verts, faces, materials, fm, smooth=False)
    a = _attribute(ob)
    for loop, d in zip(ob.data.loops, a.data):
        d.vector = vn[loop.vertex_index]
    return tint(ob, [s for s in shades for _ in points]) if shades else ob


def gap(skin, points, normals, M, closed=False, width=GAP, roll=ROLL, deep=DEEP):
    """Cuts a gap along a path on the skin. Returns the strip that lines it."""
    across = frame(points, normals, closed)
    w = width / 2
    skin.cut(tube(points, normals, across, -w - roll, w + roll, .01, deep + .012, closed, mat("_slot")))
    edge = w + roll + .0012
    profile = [(-edge, -.0003, 0, 0), (-w, -.0026, 62, 1), (0, -deep, 0, 1), (w, -.0026, -62, 0), (edge, -.0003, 0, 0)]
    # The dark walls look across the slot, the rolled edges up out of it: two strips, each with its normals.
    out = [strip(points, normals, across, [profile[0], profile[1]], closed, [M["paint"], M["trim"]], shades=SHADES),
           strip(points, normals, across, [profile[3], profile[4]], closed, [M["paint"], M["trim"]], shades=SHADES[::-1])]
    walls = [(-w, -.0026, 80, 1), (0, -deep, 0, 1), (w, -.0026, -80, 1)]
    out.append(strip(points, normals, across, walls, closed, [M["paint"], M["trim"]], shades=(.5, .1, .5)))
    return out


def edge(points, normals, M, closed=True, inside=1, roll=.006, turn=.02, material="paint", wall="paint"):
    """The rolled edge round an opening cut along the path: from the skin over the roll and down the
    opening's side by turn. inside says on which side of the path the hole is."""
    across = [a * inside for a in frame(points, normals, closed)]
    P = [(-.0014, -.0003, 0, 0), (roll * .45, -roll * .16, 32, 0), (roll, -roll * .85, 72, 1), (roll, -turn, 88, 1)]
    return strip(points, normals, across, P, closed, [M[material], M[wall]], "edge", (1, .85, .25, .08))


def keep_only(ob, material):
    """Leaves only the faces in one material."""
    keep = {i for i, m in enumerate(ob.data.materials) if m == material}
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index not in keep], context="FACES")
    bm.to_mesh(ob.data)
    bm.free()


def drop_slots(ob):
    """Takes out the walls the slots left in the skin: the strips line them."""
    me = ob.data
    slot = {i for i, m in enumerate(me.materials) if m and m.name.startswith("_slot")}
    if not slot:
        return
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index in slot], context="FACES")
    bm.to_mesh(me)
    bm.free()


def sheet(name, at, us, vs, materials, tint=None, flip=False):
    """A smooth surface over a grid: at(u, v) -> (point, normal or None); its faces look along the
    normals, or without them where the grid's own winding says."""
    got = [[at(u, v) for u in us] for v in vs]
    verts = [Vector(p) for row in got for p, _ in row]
    W = len(us)
    faces = [(r * W + c, r * W + c + 1, (r + 1) * W + c + 1, (r + 1) * W + c) for r in range(len(vs) - 1) for c in range(W - 1)]
    normals = [n for row in got for _, n in row]
    if normals[0] is not None:
        fixed = []
        for f in faces:
            n = (verts[f[2]] - verts[f[0]]).cross(verts[f[3]] - verts[f[1]])
            fixed.append(f if n.dot(sum((Vector(normals[i]) for i in f), Vector())) >= 0 else f[::-1])
        faces = fixed
    elif flip:
        faces = [f[::-1] for f in faces]
    ob = mesh_object(name, verts, faces, materials, smooth=True)
    if normals[0] is not None:
        a = _attribute(ob)
        for loop, d in zip(ob.data.loops, a.data):
            d.vector = Vector(normals[loop.vertex_index]).normalized()
    return ob


def surface(skin, ref, cutter, material, sink=0.0, name="surface"):
    """The part of the uncut skin inside a cutter, sink deeper than it was, with the skin's own normals."""
    cutter.data.materials.clear()
    cutter.data.materials.append(mat("_slot"))
    piece = copy_object(ref, name)
    carve(piece, cutter, "INTERSECT")
    keep_only(piece, ref.data.materials[0])
    me = piece.data
    me.materials.clear()
    me.materials.append(material)
    me.polygons.foreach_set("material_index", [0] * len(me.polygons))
    a = _attribute(piece)
    lie = [skin.nearest(v.co) for v in me.vertices]
    for loop, d in zip(me.loops, a.data):
        d.vector = lie[loop.vertex_index][1]
    for v, (_, normal) in zip(me.vertices, lie):
        v.co -= normal * sink
    me.update()
    return piece


def inlay(skin, ref, runs, material, sink=.0015, s=1, name="inlay"):
    """Another material set into the skin inside a closed outline seen from `side`, `top`, `rear`
    or `front`: the skin is cut away there and its own shape put back, sink deeper."""
    look, outline = runs
    o, u, v, n = {"side": ((s * 1.2, 0, 0), (0, 1, 0), (0, 0, 1), (1, 0, 0)), "top": ((0, 0, 1.2), (s, 0, 0), (0, 1, 0), (0, 0, 1)),
                  "rear": ((0, -2.6, 0), (s, 0, 0), (0, 0, 1), (0, 1, 0)), "front": ((0, 2.6, 0), (s, 0, 0), (0, 0, 1), (0, 1, 0))}[look]
    piece = surface(skin, ref, prism(outline, o, u, v, n, 1.0), material, sink, name)
    c = prism(outline, o, u, v, n, 1.0)
    c.data.materials.append(mat("_slot"))
    skin.cut(c)
    return piece


# ---- the inside of an opening ----------------------------------------------------------------

def face_in(ob, middle):
    """Turns every face towards a point: the inside of a hollow."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    flip = [f for f in bm.faces if f.normal.dot(middle - f.calc_center_median()) < 0]
    bmesh.ops.reverse_faces(bm, faces=flip)
    bm.to_mesh(ob.data)
    bm.free()


def face_out(ob, middle):
    """Turns every face away from a point."""
    face_in(ob, middle)
    ob.data.flip_normals()


def side_of(points, across):
    """1 if the across directions of a closed path point into it, else -1."""
    middle = sum(points, Vector()) / len(points)
    return 1 if sum((middle - p).dot(a) for p, a in zip(points, across)) > 0 else -1


def inset(outline, d):
    """A closed outline moved d inwards."""
    pts = [Vector(p) for p in outline]
    area = sum(a.x * b.y - b.x * a.y for a, b in zip(pts, pts[1:] + pts[:1]))
    out = []
    for i, p in enumerate(pts):
        a, b = (p - pts[i - 1]), (pts[(i + 1) % len(pts)] - p)
        if a.length < 1e-7 or b.length < 1e-7:
            continue
        na, nb = (Vector((-v.y, v.x)).normalized() * (1 if area > 0 else -1) for v in (a, b))
        n = (na + nb).normalized()
        out.append(p + n * d / max(n.dot(nb), .4))
    # Round a corner tighter than d the moved points would tie a loop: they come too close to the outline.
    near = lambda q: min((q - a - (b - a) * min(max((q - a).dot(b - a) / max((b - a).length_squared, 1e-12), 0), 1)).length
                         for a, b in zip(pts, pts[1:] + pts[:1]))
    return [tuple(q) for q in out if near(q) > d * .985]
