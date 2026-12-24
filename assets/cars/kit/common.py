"""Helpers every car's part scripts share: materials, meshes, outlines, curves.

Blender axes: x right, y forward, z up. The glTF export turns this into
x right, y up, car facing -z.
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
from mathutils.interpolate import poly_3d_calc


def srgb(h):
    """'#rrggbb' to linear RGB."""
    def lin(c):
        c /= 255
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    h = h.lstrip("#")
    return tuple(lin(int(h[i:i + 2], 16)) for i in (0, 2, 4))


_mats = {}


def mat(name, color="#808080", metallic=0.0, rough=0.5, alpha=1.0, emit=None, coat=0.0, specular=0.5):
    """Principled material, created once per name."""
    if name in _mats:
        return _mats[name]
    m = bpy.data.materials.new(name)
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*srgb(color), 1)
    b.inputs["Metallic"].default_value = metallic
    b.inputs["Roughness"].default_value = rough
    b.inputs["Specular IOR Level"].default_value = specular
    if coat:
        b.inputs["Coat Weight"].default_value = coat
        b.inputs["Coat Roughness"].default_value = 0.03
    if alpha < 1:
        b.inputs["Alpha"].default_value = alpha
        m.surface_render_method = "BLENDED"
    if emit:
        b.inputs["Emission Color"].default_value = (*srgb(emit[0]), 1)
        b.inputs["Emission Strength"].default_value = emit[1]
    m.diffuse_color = (*srgb(color), alpha)
    _mats[name] = m
    return m


def materials():
    """What most cars are made of, by short name; wheels.py and lamps.py bring their own."""
    return dict(
        paint=mat("paint", "#8a0a0a", rough=0.3, coat=0.3),
        trim=mat("trim_black", "#121212", rough=0.55),
        satin=mat("trim_satin", "#1c1c1e", rough=0.35),
        glass=mat("glass", "#0d1418", rough=0.03, alpha=0.45),
        chrome=mat("chrome", "#e8e8e8", metallic=1.0, rough=0.08),
        mirror=mat("mirror_glass", "#c8ccd0", metallic=1.0, rough=0.02),
        dash=mat("interior_dash", "#1e1f21", rough=0.7),
        plastic=mat("interior_plastic", "#2a2b2e", rough=0.6),
        cloth=mat("interior_cloth", "#3a3b3f", rough=0.95),
        cloth_insert=mat("interior_cloth_insert", "#55575c", rough=0.95),
        lining=mat("interior_lining", "#8c8a85", rough=0.95),
        carpet=mat("interior_carpet", "#1a1a1b", rough=1.0),
        leather=mat("interior_leather", "#1b1b1c", rough=0.45),
        dial=mat("dial_face", "#0b0b0c", rough=0.5),
        marking=mat("dial_marking", "#f2f2f2", rough=0.5, emit=("#f2f2f2", 0.35)),
        redline=mat("dial_redline", "#e01010", rough=0.5),
        needle=mat("needle", "#ff4a10", rough=0.4, emit=("#ff4a10", 0.6)),
        metal=mat("metal", "#8a8c8f", metallic=1.0, rough=0.35),
    )


def link(ob):
    bpy.context.scene.collection.objects.link(ob)
    return ob


def mesh_object(name, verts, faces, mats, face_mats=None, smooth=True, sharp_angle=None):
    """Object from vertex and face lists. face_mats indexes mats per face."""
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(v) for v in verts], [], [tuple(f) for f in faces])
    for m in mats:
        me.materials.append(m)
    if face_mats is not None:
        me.polygons.foreach_set("material_index", face_mats)
    me.validate()
    me.update()
    ob = link(bpy.data.objects.new(name, me))
    if smooth:
        shade(ob, sharp_angle)
    return ob


def shade(ob, sharp_angle=None):
    """Smooth shading, with hard edges above sharp_angle degrees."""
    ob.data.shade_smooth()
    if sharp_angle is not None:
        ob.data.set_sharp_from_angle(angle=math.radians(sharp_angle))


def tint(ob, shades):
    """How much of its color each vertex of ob keeps, 0 to 1: one number for all or a list. The
    bake of the shade multiplies it in (see ao.py), so whatever carries tints must all be joined
    from parts that do."""
    a = ob.data.attributes.new("tint", "FLOAT", "POINT")
    n = len(ob.data.vertices)
    a.data.foreach_set("value", [shades] * n if isinstance(shades, float) else shades)
    return ob


def borrow_normals(ob, source, reach=0.002, spread=30):
    """Gives ob the smooth normals of `source` wherever its faces lie on it, within `reach` and turned
    by less than `spread` degrees. A cut leaves long thin triangles round it that bend the light;
    with the uncut skin's own normals no reflection shows where it was cut."""
    s = source.data
    tree = BVHTree.FromPolygons([v.co for v in s.vertices], [p.vertices for p in s.polygons])
    theirs = [Vector(n.vector) for n in s.corner_normals]
    me = ob.data
    out = [Vector(n.vector) for n in me.corner_normals]
    least = math.cos(math.radians(spread))
    for p in me.polygons:
        for c in p.loop_indices:
            co = me.vertices[me.loops[c].vertex_index].co
            # From a little inside the face, so that a corner on an edge asks the right side of it.
            at, normal, face, _ = tree.find_nearest(co.lerp(p.center, 0.02), 0.05)
            if face is None or (at - co).length > reach + 0.03 * (p.center - co).length or normal.dot(p.normal) < least:
                continue
            q = s.polygons[face]
            shares = poly_3d_calc([s.vertices[v].co for v in q.vertices], at)
            out[c] = sum((theirs[k] * w for k, w in zip(q.loop_indices, shares)), Vector()).normalized()
    me.normals_split_custom_set(out)


def join(name, obs):
    """Join objects into the first one and rename it."""
    obs = [o for o in obs if o is not None]
    with bpy.context.temp_override(active_object=obs[0], selected_editable_objects=obs):
        bpy.ops.object.join()
    obs[0].name = name
    obs[0].data.name = name
    return obs[0]


def apply_modifiers(ob):
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(ob.evaluated_get(dg))
    old = ob.data
    ob.modifiers.clear()
    ob.data = me
    bpy.data.meshes.remove(old)
    return ob


def boolean(ob, cutter, op="DIFFERENCE", keep=False):
    """Cuts ob with a closed solid; the cut's own faces keep the solid's material."""
    m = ob.modifiers.new("bool", "BOOLEAN")
    m.operation, m.object, m.solver, m.material_mode = op, cutter, "EXACT", "TRANSFER"
    apply_modifiers(ob)
    # A cut can leave a triangle without area, over which the next cut stumbles.
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=1e-5)
    bm.to_mesh(ob.data)
    bm.free()
    if not keep:
        bpy.data.objects.remove(cutter)


def set_origin(ob, point):
    """Move the object's origin to point (world) without moving its mesh."""
    point = Vector(point)
    ob.data.transform(Matrix.Translation(-point))
    ob.matrix_world = Matrix.Translation(point) @ ob.matrix_world


def tri_count(ob):
    return sum(len(p.vertices) - 2 for p in ob.data.polygons)


def copy_object(ob, name):
    c = link(ob.copy())
    c.data = ob.data.copy()
    c.name = c.data.name = name
    return c


def mirror_x(ob, name):
    """Mirrored copy across x = 0, normals kept outward."""
    c = copy_object(ob, name)
    c.data.transform(Matrix.Scale(-1, 4, (1, 0, 0)))
    c.data.flip_normals()
    c.data.update()
    return c


def both_sides(make):
    """make() builds the right-hand part; returns (right, left)."""
    r = make()
    return r, mirror_x(r, r.name + "_l")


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


def closed_mesh(name, verts, faces, mats):
    """Mesh object with normals made consistent and outward (faces must close a volume)."""
    ob = mesh_object(name, verts, faces, mats, smooth=False)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(ob.data)
    bm.free()
    return ob


def prism(outline, origin, u, v, n, depth=0.3, name="cutter", mats=()):
    """Closed prism: outline (list of (a, b)) in the plane origin + a*u + b*v, extruded +-depth along n."""
    o, u, v, n = Vector(origin), Vector(u), Vector(v), Vector(n)
    N = len(outline)
    verts = [o + u * a + v * b + n * d for d in (-depth, depth) for a, b in outline]
    faces = [tuple(range(N)), tuple(range(2 * N - 1, N - 1, -1))]
    faces += [(i, (i + 1) % N, N + (i + 1) % N, N + i) for i in range(N)]
    return closed_mesh(name, verts, faces, list(mats))


def circle(r, n=32, cx=0.0, cy=0.0):
    return [(cx + r * math.cos(2 * math.pi * i / n), cy + r * math.sin(2 * math.pi * i / n)) for i in range(n)]


def rounded_rect(w, h, r, n=6):
    """Rounded rectangle outline centred on the origin, counter-clockwise."""
    pts = []
    for cx, cy, a0 in ((w / 2 - r, h / 2 - r, 0), (-w / 2 + r, h / 2 - r, 90),
                       (-w / 2 + r, -h / 2 + r, 180), (w / 2 - r, -h / 2 + r, 270)):
        for i in range(n + 1):
            a = math.radians(a0 + 90 * i / n)
            pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    return pts


def airfoil(n=14, t=0.16):
    """Closed airfoil loop, chord 0..1 from the leading edge, thickness as a share of chord."""
    def half(x):
        return 5 * t * (0.2969 * math.sqrt(x) - 0.126 * x - 0.3516 * x * x + 0.2843 * x ** 3 - 0.1036 * x ** 4)
    xs = [(1 - math.cos(math.pi * i / n)) / 2 for i in range(n + 1)]
    # Cambered downwards: the wing pushes the tail down.
    upper = [(x, half(x) - 0.025 * math.sin(math.pi * x)) for x in reversed(xs)]
    lower = [(x, -half(x) - 0.025 * math.sin(math.pi * x)) for x in xs[1:-1]]
    return upper + lower


def slab(p0, p1, axis, depth=0.35, w=0.0032):
    """Thin box from p0 to p1 (a line in the plane normal to axis), thick w, +-depth along axis."""
    p0, p1, n = Vector(p0), Vector(p1), Vector(axis)
    u = (p1 - p0)
    L = u.length
    u.normalize()
    v = n.cross(u)
    mid = (p0 + p1) / 2
    return prism([(-L / 2, -w / 2), (L / 2, -w / 2), (L / 2, w / 2), (-L / 2, w / 2)], mid, u, v, n, depth)


def surface_frame(ref, origin, direction, up=(0, 0, 1)):
    """Where a ray hits ref: (point, outward normal, u, v) with u level and v roughly up."""
    ok, p, n, _ = ref.ray_cast(Vector(origin), Vector(direction).normalized())
    assert ok, f"ray from {origin} missed the body"
    u = Vector(up).cross(n).normalized()
    return p, n, u, n.cross(u)


def patch(ref, cutter, name, material, offset):
    """The part of ref's surface inside cutter, lifted offset along its normals."""
    cut = mat("_cutter")
    cutter.data.materials.clear()
    cutter.data.materials.append(cut)
    p = copy_object(ref, name)
    boolean(p, cutter, "INTERSECT")
    bm = bmesh.new()
    bm.from_mesh(p.data)
    cut_idx = [i for i, m in enumerate(p.data.materials) if m == cut]
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index in cut_idx], context="FACES")
    for f in bm.faces:
        f.material_index = 0
    bm.normal_update()
    for v in bm.verts:
        v.co += v.normal * offset
    bm.to_mesh(p.data)
    bm.free()
    p.data.materials.clear()
    p.data.materials.append(material)
    shade(p)
    return p


def on_surface(ref, outline, frame, name, material, offset):
    """The part of ref's surface under an outline drawn in a `surface_frame`."""
    p, n, u, v = frame
    return patch(ref, prism(outline, p, u, v, n, 0.15), name, material, offset)


def split_by_material(ob, material, name):
    """Move the faces of ob that use material into a new object."""
    new = copy_object(ob, name)
    idx = {i for i, m in enumerate(ob.data.materials) if m == material}
    for target, keep in ((new, True), (ob, False)):
        bm = bmesh.new()
        bm.from_mesh(target.data)
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if (f.material_index in idx) != keep], context="FACES")
        bm.to_mesh(target.data)
        bm.free()
    for f in new.data.polygons:
        f.material_index = 0
    new.data.materials.clear()
    new.data.materials.append(material)
    return new


def loft(name, sections, mats, closed=True, caps=False, flip=False, face_mats=None, sharp_angle=40):
    """Quads between consecutive sections (equal-length point lists).

    A face's normal is (next section - this) x (next point - this); flip reverses
    it. caps closes the first and last sections (closed sections only).
    """
    n = len(sections[0])
    verts = [Vector(p) for s in sections for p in s]
    faces = []
    for i in range(len(sections) - 1):
        for j in range(n if closed else n - 1):
            j2 = (j + 1) % n
            faces.append((i * n + j, (i + 1) * n + j, (i + 1) * n + j2, i * n + j2))
    if caps:
        last = (len(sections) - 1) * n
        faces += [tuple(range(n)), tuple(range(last + n - 1, last - 1, -1))]
    if flip:
        faces = [f[::-1] for f in faces]
    ob = mesh_object(name, verts, faces, mats, face_mats(faces, verts) if face_mats else None, smooth=False)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    if caps:
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(ob.data)
    bm.free()
    shade(ob, sharp_angle)
    return ob


def text_mesh(name, body, size, mats, bold=0.0):
    """Flat text, centred on the origin, in the x-z plane facing -y, its strokes `bold` wider to each
    side. Its curves are coarse: it is for numerals a few millimetres high, whose curves at the
    default cost a tenth of a car."""
    cu = bpy.data.curves.new(name, "FONT")
    cu.body = body
    cu.size = size
    cu.resolution_u = 2
    cu.offset = bold
    cu.align_x = "CENTER"
    cu.align_y = "CENTER"
    tmp = link(bpy.data.objects.new(name + "_tmp", cu))
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(tmp.evaluated_get(dg))
    bpy.data.objects.remove(tmp)
    bpy.data.curves.remove(cu)
    me.transform(Matrix.Rotation(math.radians(90), 4, "X"))
    me.materials.clear()
    for m in mats:
        me.materials.append(m)
    return link(bpy.data.objects.new(name, me))


# ---- curves -------------------------------------------------------------

class Smooth:
    """Monotone cubic through (x, y) keys (Fritsch-Carlson), straight beyond the ends.

    A key written (x, y, "k") is a crease: each side keeps its own slope.
    """

    def __init__(self, keys):
        keys = sorted(keys, key=lambda k: k[0])
        self.x = [k[0] for k in keys]
        self.y = [k[1] for k in keys]
        kink = [len(k) > 2 for k in keys]
        n = len(keys)
        d = [(self.y[i + 1] - self.y[i]) / (self.x[i + 1] - self.x[i]) for i in range(n - 1)]
        ml, mr = [0.0] * n, [0.0] * n
        if n > 1:
            ml[0] = mr[0] = d[0]
            ml[-1] = mr[-1] = d[-1]
        for i in range(1, n - 1):
            if kink[i]:
                ml[i], mr[i] = d[i - 1], d[i]
            else:
                ml[i] = mr[i] = 0.0 if d[i - 1] * d[i] <= 0 else (d[i - 1] + d[i]) / 2
        for i in range(n - 1):
            if d[i] == 0:
                mr[i] = ml[i + 1] = 0.0
                continue
            a, b = mr[i] / d[i], ml[i + 1] / d[i]
            s = a * a + b * b
            if s > 9:
                t = 3 / math.sqrt(s)
                mr[i], ml[i + 1] = t * a * d[i], t * b * d[i]
        self.ml, self.mr = ml, mr

    def __call__(self, x):
        xs, ys = self.x, self.y
        if len(xs) == 1:
            return ys[0]
        if x <= xs[0]:
            return ys[0] + self.mr[0] * (x - xs[0])
        if x >= xs[-1]:
            return ys[-1] + self.ml[-1] * (x - xs[-1])
        lo, hi = 0, len(xs) - 1
        while hi - lo > 1:
            mid = (lo + hi) // 2
            if xs[mid] <= x:
                lo = mid
            else:
                hi = mid
        h = xs[hi] - xs[lo]
        t = (x - xs[lo]) / h
        t2, t3 = t * t, t * t * t
        return ((2 * t3 - 3 * t2 + 1) * ys[lo] + (t3 - 2 * t2 + t) * h * self.mr[lo]
                + (-2 * t3 + 3 * t2) * ys[hi] + (t3 - t2) * h * self.ml[hi])


def catmull(p0, p1, p2, p3, n):
    """n points from p1 (included) towards p2 (excluded), centripetal Catmull-Rom."""
    p0, p1, p2, p3 = (Vector(p) for p in (p0, p1, p2, p3))

    def tj(ti, a, b):
        return ti + max((b - a).length, 1e-6) ** 0.5
    t0 = 0.0
    t1 = tj(t0, p0, p1)
    t2 = tj(t1, p1, p2)
    t3 = tj(t2, p2, p3)
    out = []
    for i in range(n):
        t = t1 + (t2 - t1) * i / n
        a1 = (t1 - t) / (t1 - t0) * p0 + (t - t0) / (t1 - t0) * p1
        a2 = (t2 - t) / (t2 - t1) * p1 + (t - t1) / (t2 - t1) * p2
        a3 = (t3 - t) / (t3 - t2) * p2 + (t - t2) / (t3 - t2) * p3
        b1 = (t2 - t) / (t2 - t0) * a1 + (t - t0) / (t2 - t0) * a2
        b2 = (t3 - t) / (t3 - t1) * a2 + (t - t1) / (t3 - t1) * a3
        out.append((t2 - t) / (t2 - t1) * b1 + (t - t1) / (t2 - t1) * b2)
    return out


def lathe(name, profile, segments, mats, face_mats=None, axis="X", smooth=True, sharp_angle=None, tints=None):
    """Revolve a (radius, axial) profile around an axis through the origin.

    The outside of the surface is on the left of the profile's direction in
    the (axial, radius) plane. face_mats gives a material index per interval,
    tints a shade per point of the profile (see `tint`).
    """
    def put(r, a, c, s):
        return {"X": (a, r * c, r * s), "Y": (r * s, a, r * c), "Z": (r * c, r * s, a)}[axis]
    n = len(profile)
    ax = Vector(put(0, 1, 1, 0))
    verts, faces, fm = [], [], []
    for s in range(segments):
        ang = 2 * math.pi * s / segments
        verts += [put(r, a, math.cos(ang), math.sin(ang)) for r, a in profile]
    for s in range(segments):
        s2 = (s + 1) % segments
        mid = 2 * math.pi * (s + 0.5) / segments
        for i in range(n - 1):
            (r0, a0), (r1, a1) = profile[i], profile[i + 1]
            if r0 == r1 == 0 or (r0, a0) == (r1, a1):
                continue
            # Left normal of (da, dr) is (-dr, da): radial part da, axial part -dr.
            want = Vector(put(1, 0, math.cos(mid), math.sin(mid))) * (a1 - a0) - ax * (r1 - r0)
            f = [s * n + i, s * n + i + 1, s2 * n + i + 1, s2 * n + i]
            p = [Vector(verts[k]) for k in f]
            got = (p[2] - p[0]).cross(p[3] - p[1])
            if got.length < 1e-12:
                got = (p[1] - p[0]).cross(p[2] - p[0])
            faces.append(f if got.dot(want) >= 0 else f[::-1])
            fm.append(face_mats[i] if face_mats else 0)
    ob = mesh_object(name, verts, faces, mats, fm, smooth=False)
    if tints:
        tint(ob, list(tints) * segments)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-7)
    bm.to_mesh(ob.data)
    bm.free()
    if smooth:
        shade(ob, sharp_angle)
    return ob
