"""Parts of the cabin: the roof's lining, seat sections, the six-speed gear lever, and a driver's figure."""
import math

import bmesh
from mathutils import Matrix, Vector

from kit.common import apply_modifiers, copy_object, join, lathe, loft, mat, mesh_object, shade, text_mesh


def smoothstep(a, b, x):
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def yawed(outline, cx, cy, z, yaw):
    c, s = math.cos(yaw), math.sin(yaw)
    return [(cx + a * c - b * s, cy + a * s + b * c, z) for a, b in outline]


def lining(ref, M, inside, roof="lining", hard=0.0):
    """Inner skin of the greenhouse, 25 mm inside the body and open at the windows, over the faces
    whose centres are `inside`: M[roof] with plastic round the openings, and below the height `hard`."""
    L = copy_object(ref, "lining")
    glass = {i for i, m in enumerate(L.data.materials) if m == M["glass"]}
    bm = bmesh.new()
    bm.from_mesh(L.data)
    drop = [f for f in bm.faces if f.material_index in glass or not inside(f.calc_center_median())]
    bmesh.ops.delete(bm, geom=drop, context="FACES")
    for f in bm.faces:
        f.material_index = 0
    bm.to_mesh(L.data)
    bm.free()
    L.data.materials.clear()
    for m in (M["dash"], M[roof], M["plastic"]):
        L.data.materials.append(m)
    s = L.modifiers.new("skin", "SOLIDIFY")
    s.thickness, s.offset, s.use_rim = 0.025, -1, True
    s.material_offset, s.material_offset_rim = 1, 2
    apply_modifiers(L)
    bm = bmesh.new()
    bm.from_mesh(L.data)
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index == 0], context="FACES")
    # Cut along that height first: between whole faces the seam would zigzag.
    bmesh.ops.bisect_plane(bm, geom=[*bm.verts, *bm.edges, *bm.faces], plane_co=(0, 0, hard), plane_no=(0, 0, 1))
    for f in bm.faces:
        if f.material_index == 1 and f.calc_center_median().z < hard:
            f.material_index = 2
    bm.to_mesh(L.data)
    bm.free()
    # Smooth across the pillars, so they read as rounded trim rather than facets.
    shade(L, 60)
    return L


def bolstered(w, back, side, mid):
    """Closed seat section across x: flat underside, bolsters at the sides."""
    h = w / 2
    return [(-h, back), (h, back), (h, back + 0.6 * (side - back)), (h - 0.015, side), (h - 0.05, side + 0.01),
            (h - 0.09, mid + 0.02), (0.06, mid), (-0.06, mid), (-(h - 0.09), mid + 0.02),
            (-(h - 0.05), side + 0.01), (-(h - 0.015), side), (-h, back + 0.6 * (side - back))]


def gear_lever(M, pivot):
    """A lever's node, its origin at the pivot, with the six-speed gate pattern on the knob."""
    rod = lathe("rod", [(0.0, 0.0), (0.008, 0.0), (0.007, 0.15), (0.0, 0.16)], 12, [M["chrome"]], axis="Z")
    knob = lathe("knob", [(0.0, 0.142), (0.012, 0.145), (0.022, 0.158), (0.025, 0.172), (0.024, 0.185),
                          (0.019, 0.194), (0.0, 0.197)], 28, [M["leather"]], axis="Z")
    # Gate: R 1 3 5 across the top, 2 4 6 below; seen from behind the lever, forward is up.
    cols, top, bot, z, lw = (-0.0125, -0.0042, 0.0042, 0.0125), 0.0065, -0.0065, 0.1972, 0.0006
    lines = [((cols[0], 0), (cols[3], 0)), ((cols[0], 0), (cols[0], top))]
    lines += [((c, bot), (c, top)) for c in cols[1:]]
    verts, faces = [], []
    for p0, p1 in lines:
        p0, p1 = Vector((*p0, z)), Vector((*p1, z))
        d = (p1 - p0).normalized() * lw
        s = Vector((-d.y, d.x, 0))
        b = len(verts)
        verts += [p0 - d - s, p1 + d - s, p1 + d + s, p0 - d + s]
        faces.append((b, b + 1, b + 2, b + 3))
    gate = mesh_object("gate", verts, faces, [M["marking"]], smooth=False)
    parts = [rod, knob, gate]
    for label, x, y in (("R", cols[0], top), ("1", cols[1], top), ("3", cols[2], top), ("5", cols[3], top),
                        ("2", cols[1], bot), ("4", cols[2], bot), ("6", cols[3], bot)):
        t = text_mesh("gear", label, 0.0052, [M["marking"]])
        t.data.transform(Matrix.Translation((x, y + (0.0038 if y > 0 else -0.0038), z + 0.0001)) @
                         Matrix.Rotation(math.radians(-90), 4, "X"))
        parts.append(t)
    lever = join("gear_lever", parts)
    lever.matrix_world = Matrix.Translation(pivot)
    return lever


def mannequin(eye, wheel):
    """Who drives a car seen from outside: head, shoulders and arms to the steering wheel at `wheel`,
    for a driver whose eyes are at `eye`."""
    skin, hair, cloth = (mat("figure_" + n, c, rough=0.9)
                         for n, c in (("skin", "#6b4c3a"), ("hair", "#17130f"), ("shirt", "#20242b")))
    head = eye + Vector((0, -0.085, 0.012))

    def ring(at, wide, deep, n=8):
        return [at + Vector((wide * math.cos(2 * math.pi * k / n), deep * math.sin(2 * math.pi * k / n), 0))
                for k in range(n)]

    def hairy(faces, verts):
        """The crown and the back of the head."""
        return [int(sum(verts[v].z - 0.9 * (verts[v].y - head.y) for v in f) / len(f) > head.z + 0.035) for f in faces]
    # Height, half width, half depth; the body's have how far forward too.
    skull = [ring(head + Vector((0, 0, z)), a, b) for z, a, b in (
        (-0.125, 0.030, 0.040), (-0.085, 0.058, 0.078), (-0.01, 0.076, 0.097), (0.055, 0.070, 0.090), (0.105, 0.036, 0.046))]
    body = [ring(head + Vector((0, y, z)), a, b) for z, y, a, b in (
        (-0.66, 0.10, 0.17, 0.12), (-0.40, 0.02, 0.17, 0.11), (-0.25, -0.01, 0.215, 0.10), (-0.18, -0.01, 0.16, 0.075),
        (-0.145, 0.0, 0.055, 0.055), (-0.08, 0.0, 0.048, 0.05))]
    parts = [loft("figure", skull, [skin, hair], caps=True, sharp_angle=80, face_mats=hairy),
             loft("figure", body, [cloth], caps=True, sharp_angle=80)]
    for side in (-1, 1):
        shoulder, elbow = (head + Vector((side * x, y, z)) for x, y, z in ((0.20, 0.0, -0.24), (0.25, 0.14, -0.43)))
        arm = zip((shoulder, elbow, wheel + Vector((side * 0.17, -0.02, 0.02))), (0.055, 0.045, 0.035))
        parts.append(loft("figure", [ring(p, r, r, 5) for p, r in arm], [cloth], caps=True, sharp_angle=80))
    return join("figure", parts)
