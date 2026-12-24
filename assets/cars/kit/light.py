"""Lighter versions of a finished car, for those that others drive:

    <id>-near.glb   about 20,000 triangles: `body`, `glass` and four wheels
    <id>-mid.glb    about 6,000: `body` and four wheels, windows and lamps painted on
    <id>-far.glb    about 1,500: `body` alone, on its wheels

A car with headlamps that pop up has them as the finished one does, `popup_left` and `popup_right`,
shut, with `open_deg`; in the far version they are raised, for only their light tells there.

Every mesh wears one material, `car`, and is laid out as traffic's cars are (traffic_view/body.rs): a
corner's color is its surface's, linear, times the baked shade, and the color's alpha says what the
surface is, numbered as in SURFACES. The uv is a plate's or a wheel's own; a lamp's is one spot, so
that it lights evenly; all else has the body's number, 0. The `body` node's custom property `plan` is
what the shader needs to draw the cabin behind painted glass and the gaps of the doors, 16 numbers
as `plan` in body.rs gives them.

The near version is the finished model made simpler, most of it kept at the tail and in the lamps.
The other two are the skin before anything was cut into it, with what one sees at each spot painted
onto it: from just outside, straight in, down to the lamps in their pockets.
"""
import json
import math
import struct

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
from mathutils.interpolate import poly_3d_calc

from kit import cabin, wheels
from kit.common import boolean, circle, copy_object, mat, prism, srgb
from kit.simplify import simplify

PAINT, TRIM, METAL, GLASS, HEAD, TAIL, LEFT, RIGHT, WHEEL, PLATE, GRILLE = SURFACES = range(11)
NEAR, MID, FAR = 20000, 6000, 1500
# What a material is, if not trim in its own color; the lamps' and the glass's colors are traffic's.
IS = dict(paint=(PAINT, "#ffffff"), glass=(GLASS, "#c4d0cf"), lamp_head=(HEAD, "#ffffff"), lamp_tail=(TAIL, "#8c0505"),
          lamp_brake=(TAIL, "#8c0505"), lamp_reverse=(TRIM, "#9ea1a6"), plate=(PLATE, "#b8babd"))
SIGNAL = "#8c3305"
LENSES = ("lamp_head", "lamp_tail", "lamp_brake", "lamp_turn", "lamp_reverse", "reflector", "lamp_riser")
SHINY = ("chrome", "rim", "rim_lip", "lamp_reflector", "exhaust_tip", "metal", "mirror_glass")
DARK = (TRIM, (0.004, 0.004, 0.004))
# Where on a lamp's uv the shader has it lit evenly.
SPOT = {HEAD: (0.33, 0.6), TAIL: (0.5, 0.5)}


class Soup:
    """Triangles in the car's frame: `points`, and for each triangle its three points' numbers, its
    material's name, and its corners' normals and shade."""

    def __init__(self):
        self.points, self.tris, self.names, self.normals, self.shades = [], [], [], [], []

    def take(self, ob, but=()):
        me, m = ob.data, ob.matrix_world
        turn = m.to_3x3()
        me.calc_loop_triangles()
        shade = me.color_attributes.get("ao")
        names = [x.name.split(".")[0] for x in me.materials]
        normals = me.corner_normals
        at = {}
        for t in me.loop_triangles:
            name = names[t.material_index]
            if name in but:
                continue
            tri = []
            for v in t.vertices:
                p = m @ me.vertices[v].co
                key = (round(p.x, 5), round(p.y, 5), round(p.z, 5))
                if key not in at:
                    at[key] = len(self.points)
                    self.points.append(tuple(p))
                tri.append(at[key])
            self.tris.append(tuple(tri))
            self.names.append(name)
            self.normals.append([(turn @ normals[c].vector).normalized() for c in t.loops])
            self.shades.append([shade.data[v].color[0] if shade else 1.0 for v in t.vertices])
        return self

    def tree(self):
        return BVHTree.FromPolygons([Vector(p) for p in self.points], self.tris)

    def pieces(self):
        """The triangles' numbers by piece: those joined through common points."""
        root = list(range(len(self.points)))

        def find(v):
            while root[v] != v:
                root[v] = root[root[v]]
                v = root[v]
            return v
        for a, b, c in self.tris:
            root[find(b)] = root[find(c)] = find(a)
        out = {}
        for k, t in enumerate(self.tris):
            out.setdefault(find(t[0]), []).append(k)
        return list(out.values())

    def only(self, keep):
        out = Soup()
        out.points = self.points
        for k in keep:
            out.tris.append(self.tris[k])
            out.names.append(self.names[k])
            out.normals.append(self.normals[k])
            out.shades.append(self.shades[k])
        return out


def _width(soup, piece):
    """A flat strip's width: twice its area over its edge's length; a closed piece has none."""
    ends, area = {}, 0.0
    for k in piece:
        a, b, c = (Vector(soup.points[v]) for v in soup.tris[k])
        area += (b - a).cross(c - a).length / 2
        t = soup.tris[k]
        for e in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])):
            e = (min(e), max(e))
            ends[e] = ends.get(e, 0) + 1
    edge = sum((Vector(soup.points[a]) - Vector(soup.points[b])).length for (a, b), n in ends.items() if n == 1)
    return 2 * area / edge if edge > 0 else math.inf


def _surface(name, x, colors):
    """(what a material's faces are, their color, linear)"""
    if name == "lamp_turn":
        return (LEFT if x < 0 else RIGHT), srgb(SIGNAL)
    if name in IS:
        return IS[name][0], srgb(IS[name][1])
    return (METAL if name in SHINY else TRIM), colors[name]


def _colors():
    out = {}
    for m in bpy.data.materials:
        b = m.node_tree and m.node_tree.nodes.get("Principled BSDF")
        if b:
            out[m.name.split(".")[0]] = tuple(b.inputs["Base Color"].default_value)[:3]
    return out


# ---- the painted skin -------------------------------------------------------------------

def _worth_painting(soup):
    """What still tells on a painted car: no bezels, nor anything else smaller than a hand or thinner
    than a thumb but the lenses themselves."""
    keep = []
    for piece in soup.pieces():
        name = soup.names[piece[0]]
        area = sum((b - a).cross(c - a).length / 2 for a, b, c in ((Vector(soup.points[v]) for v in soup.tris[k]) for k in piece))
        if name in LENSES or (area > 0.004 and _width(soup, piece) > 0.02 and name != "chrome"):
            keep += piece
    return soup.only(keep)


def _painted(shell, outside, layout, colors, bowls):
    """The uncut skin with its wheel arches, as (points, faces, tags), each face tagged with what one
    sees there: fine triangles only where one color meets another. `bowls`: a lamp's bowl at the nose
    is lens too, for a headlamp glows whole from afar."""
    ob = copy_object(shell, "painted")
    ob.data.materials.append(mat("_arch"))
    w = layout.WHEELS
    for size, y, r in ((w["front"], w["axle_f"], layout.ARCH[0]), (w["rear"], w["axle_r"], layout.ARCH[1])):
        for side in (1, -1):
            # From just inside the wheel out past the skin.
            inner = size["half_track"] - size["width"] / 2 - 0.05
            c = prism(circle(r, 24), (side * (inner + 0.4), y, size["radius"]), (0, 1, 0), (0, 0, 1), (1, 0, 0), 0.4)
            c.data.materials.append(mat("_arch"))
            boolean(ob, c)
    arch = [i for i, m in enumerate(ob.data.materials) if m.name == "_arch"]
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bpy.data.objects.remove(ob)
    bmesh.ops.triangulate(bm, faces=bm.faces)
    tree = outside.tree()
    tail, nose = w["axle_r"] - 0.45, w["axle_f"] + 0.45

    def see(p, n):
        """What shows at p on the skin: the first thing met from 12 mm outside, looking in; at the
        nose and the tail more from ahead or behind than square to the skin, as lamps are seen."""
        if abs(n.y) > 0.2 and (p.y > nose or p.y < tail):
            n = (n + Vector((0, math.copysign(1.5, n.y), 0))).normalized()
        _, _, k, far = tree.ray_cast(p + n * 0.012, -n, 0.16)
        if k is None:
            return DARK
        name = outside.names[k]
        if name == "lamp_reflector":
            name = "lamp_head" if p.y > 0 and bowls else "lamp_reverse"
        # The steps between a tail lamp's rings are red like them.
        return _surface("lamp_tail" if name == "lamp_riser" else name, p.x, colors)
    label = bm.faces.layers.int.new("label")
    known, tags = {}, []

    def number(tag):
        if tag not in known:
            known[tag] = len(known) + 1
            tags.append(tag)
        return known[tag]
    for f in bm.faces:
        f[label] = number(DARK) if f.material_index in arch else 0
    for _ in range(9):
        fresh = [f for f in bm.faces if not f[label]]
        split = set()
        for f in fresh:
            c, n = f.calc_center_median(), f.normal
            looks = [number(see(c, n))] + [number(see(c.lerp(v.co, 0.7), n)) for v in f.verts]
            edge = max(f.edges, key=lambda e: e.calc_length())
            fine = 0.013 if c.y < tail or c.y > nose else 0.035
            if len(set(looks)) == 1 or edge.calc_length() < fine:
                f[label] = max(set(looks), key=lambda k: (looks.count(k), -k))
            else:
                split.add(edge)
        if not split:
            break
        for e in split:
            for f in e.link_faces:
                f[label] = f[label] if f.material_index in arch else 0
        bmesh.ops.subdivide_edges(bm, edges=sorted(split, key=lambda e: e.index), cuts=1)
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3])
        bm.verts.index_update()
        bm.edges.index_update()
        bm.faces.index_update()
    # Specks and spikes go: a small face that its neighbors outvote joins them.
    for _ in range(2):
        change = []
        for f in bm.faces:
            near = [g[label] for e in f.edges for g in e.link_faces if g is not f]
            most = max(near, key=near.count, default=f[label])
            if most != f[label] and near.count(most) > 1 and f.calc_area() < 7e-4:
                change.append((f, most))
        for f, most in change:
            f[label] = most
    # Where the colors meet along the fine triangles their line zigzags: it is drawn straight.
    line = {}
    for e in bm.edges:
        if len(e.link_faces) == 2 and e.link_faces[0][label] != e.link_faces[1][label]:
            for v in e.verts:
                line.setdefault(v, []).append(e.other_vert(v))
    zigzag = [(v, *ends) for v, ends in line.items() if len(ends) == 2 and all((v.co - o.co).length < 0.03 for o in ends)]
    for _ in range(5):
        for v, co in [(v, v.co.lerp((a.co + b.co) / 2, 0.5)) for v, a, b in zigzag]:
            v.co = co
    bm.verts.index_update()
    out = ([tuple(v.co) for v in bm.verts], [tuple(v.index for v in f.verts) for f in bm.faces],
           [(*tags[max(f[label], 1) - 1], True) for f in bm.faces])
    bm.free()
    return out


def _standing(soup, shell):
    """The pieces that stand out of the skin by more than 3 cm: wing, mirrors, tailpipes, a
    windscreen's frame, the seats of an open car."""
    tree = BVHTree.FromPolygons([v.co for v in shell.data.vertices], [p.vertices for p in shell.data.polygons])
    keep = []
    for piece in soup.pieces():
        far = 0.0
        for v in {v for k in piece for v in soup.tris[k]}:
            p = Vector(soup.points[v])
            at, n, _, _ = tree.find_nearest(p)
            far = max(far, (p - at).dot(n))
        if far > 0.03:
            keep += piece
    return soup.only(keep)


# ---- dressing: normals, shade, color, uv ------------------------------------------------------

def _at(soup, k, spot):
    """(normal, shade) at a spot on triangle k."""
    shares = poly_3d_calc([Vector(soup.points[v]) for v in soup.tris[k]], spot)
    return (sum((n * s for n, s in zip(soup.normals[k], shares)), Vector()), sum(a * s for a, s in zip(soup.shades[k], shares)))


def _lent(p, trees):
    """(normal, shade) of the nearest spot on any of the (soup, tree) pairs, or None."""
    best = min(((*tree.find_nearest(p, 0.12), soup) for soup, tree in trees), key=lambda f: math.inf if f[2] is None else f[3])
    at, _, k, _, soup = best
    return None if k is None else _at(soup, k, at)


def _dress(mesh, soups, skin=None):
    """Corners for a simplified mesh, which the nearest spot on the `soups` it was made from lends its
    normals and its shade; what is painted on the skin takes the skin's own normals."""
    points, faces, tags = mesh
    trees = [(s, s.tree()) for s in soups]
    skin = [(skin, skin.tree())] if skin else None
    plates = [points[v] for f, t in zip(faces, tags) if t[0] == PLATE for v in f]
    if plates:
        lo, hi = ([f(p[i] for p in plates) for i in (0, 2)] for f in (min, max))
    out, met = [], {}
    for f, tag in zip(faces, tags):
        corners = [Vector(points[v]) for v in f]
        middle = sum(corners, Vector()) / 3
        flat = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalized()
        row = []
        for v, p in zip(f, corners):
            # From a little inside the face, so that a corner on an edge asks the right side of it.
            inner = p.lerp(middle, 0.06)
            lent = _lent(inner, trees)
            normal, shade = lent or (flat, 1.0)
            if tag[2]:
                normal = (_lent(inner, skin) or (flat, 1.0))[0]
                # The nearest paint may lie hidden under a lid: the shade is that of what one sees.
                soup, tree = trees[0]
                spot, _, k, _ = tree.ray_cast(inner + normal * 0.04, -normal, 0.08)
                if k is not None and (tag[0] == PAINT) == (soup.names[k] == "paint"):
                    shade = _at(soup, k, spot)[1]
            normal = normal.normalized() if normal.length > 0.1 and normal.normalized().dot(flat) > 0.35 else flat
            # Corners that meet at a point are one, but for a sharp edge between them.
            groups = met.setdefault((v, tag), [])
            group = next((g for g in groups if g[0].normalized().dot(normal) > 0.9), None)
            if group is None:
                group = [Vector(), 0.0, 0]
                groups.append(group)
            group[0], group[1], group[2] = group[0] + normal, group[1] + shade, group[2] + 1
            uv = SPOT.get(tag[0], (0.0, 0.0))
            if tag[0] == PLATE:
                uv = ((p.x - lo[0]) / (hi[0] - lo[0]), (p.z - lo[1]) / (hi[1] - lo[1]))
            row.append((p, group, uv, tag))
        out.append(row)

    def corner(p, group, uv, tag):
        lit = tag[0] in (HEAD, TAIL, LEFT, RIGHT, GLASS, PLATE)
        return p, group[0].normalized(), uv, (*(c * (1.0 if lit else group[1] / group[2]) for c in tag[1]), float(tag[0]))
    return [[corner(*c) for c in row] for row in out]


def _raw(soup, colors):
    """Corners of a soup as it is."""
    out = []
    for t, name, normals, shades in zip(soup.tris, soup.names, soup.normals, soup.shades):
        what, color = _surface(name, soup.points[t[0]][0], colors)
        out.append([(Vector(soup.points[v]), n, (0.0, 0.0), (*(c * s for c in color), float(what)))
                    for v, n, s in zip(t, normals, shades)])
    return out


def _wheel(size, side, at, n):
    """A wheel whose spokes the shader draws: uv is the place on its face, the rim's edge at 0.7 and
    the tread at 1. Fewer than ten sides are a flat face and as much of the tread as the arch shows."""
    R, w = size["radius"], size["width"]
    scale = 0.7 / ((size["rim"] + 0.0165) / R) / R
    fine, edge = n >= 10, size["rim"] + 0.0165
    prof = [(-w / 2, R), (w / 2 - 0.003, R)]
    if fine:
        prof = [(-w / 2 + 0.012, R), (w / 2 - 0.028, R), (w / 2 - 0.002, 0.94 * R), (w / 2 - 0.004, edge), (w / 2 - 0.034, 0.92 * edge)]
    rings = [[Vector((side * x, r * math.cos(a), r * math.sin(a))) for x, r in prof]
             for a in (2 * math.pi * k / n for k in range(n + 1))]
    out = []

    def add(corners, normals):
        if (corners[1] - corners[0]).cross(corners[2] - corners[0]).dot(sum(normals, Vector())) < 0:
            corners, normals = corners[::-1], normals[::-1]
        out.append([(p + at, m, (-p.y * scale, p.z * scale), (1.0, 1.0, 1.0, float(WHEEL))) for p, m in zip(corners, normals)])
    hub = Vector((side * (w / 2 - (0.040 if fine else 0.003)), 0, 0))
    for k in range(n):
        hidden = not fine and rings[k][0].z + rings[k + 1][0].z > 0.4 * R
        for i in range(0 if hidden else len(prof) - 1):
            quad = [rings[k][i], rings[k + 1][i], rings[k + 1][i + 1], rings[k][i + 1]]
            (x0, r0), (x1, r1) = prof[i], prof[i + 1]
            normals = []
            for p in quad:
                radial = Vector((0, p.y, p.z)).normalized()
                normals.append((Vector((side * (r0 - r1), 0, 0)) + radial * (x1 - x0)).normalized())
            add([quad[0], quad[1], quad[2]], normals[:3])
            add([quad[0], quad[2], quad[3]], [normals[0], *normals[2:]])
        out_ = Vector((side, 0, 0))
        add([hub, rings[k][-1], rings[k + 1][-1]], [out_] * 3)
    return out


# ---- the file ------------------------------------------------------------------------------

def _write(path, nodes):
    """A .glb of (name, place, corners, custom properties): Blender's own exporter holds colors to 0
    to 1, and the surfaces' numbers go past that."""
    lost = {HEAD, TAIL, LEFT, RIGHT, PLATE} - {int(tri[0][3][3]) for n in nodes for tri in n[2]}
    assert not lost, f"{path} shows no surface {lost}"
    chunks, views, accessors, meshes, out = [], [], [], [], []

    def put(rows, kind, wide, target, ends=False):
        a = np.asarray(rows, kind)
        views.append(dict(buffer=0, byteOffset=sum(map(len, chunks)), byteLength=a.nbytes, target=target))
        chunks.append(a.tobytes() + b"\0" * (-a.nbytes % 4))
        accessors.append(dict(bufferView=len(views) - 1, count=len(a), type=wide,
                              componentType={np.float32: 5126, np.uint16: 5123}[kind],
                              **(dict(min=a.min(0).tolist(), max=a.max(0).tolist()) if ends else {})))
        return len(accessors) - 1
    for name, place, corners, extras in nodes:
        rows, at, index = [], {}, []
        for tri in corners:
            for p, n, uv, color in tri:
                # The glTF is y up, the car facing -z.
                row = (p.x, p.z, -p.y, n.x, n.z, -n.y, *uv, *color)
                key = tuple(round(v, 4) for v in row)
                if key not in at:
                    at[key] = len(rows)
                    rows.append(row)
                index.append(at[key])
        a = np.array(rows, np.float32)
        parts = dict(POSITION=put(a[:, :3], np.float32, "VEC3", 34962, True), NORMAL=put(a[:, 3:6], np.float32, "VEC3", 34962),
                     TEXCOORD_0=put(a[:, 6:8], np.float32, "VEC2", 34962), COLOR_0=put(a[:, 8:], np.float32, "VEC4", 34962))
        assert len(rows) < 65536, name
        meshes.append(dict(name=name, primitives=[dict(attributes=parts, material=0,
                                                       indices=put(index, np.uint16, "SCALAR", 34963))]))
        out.append(dict(name=name, mesh=len(meshes) - 1, translation=[place[0], place[2], -place[1]],
                        **(dict(extras=extras) if extras else {})))
    blob = b"".join(chunks)
    head = json.dumps(dict(
        asset=dict(version="2.0", generator="assets/cars/kit/light.py"), scene=0, scenes=[dict(nodes=list(range(len(out))))],
        nodes=out, meshes=meshes, materials=[dict(name="car", pbrMetallicRoughness=dict(metallicFactor=0.0))],
        accessors=accessors, bufferViews=views, buffers=[dict(byteLength=len(blob))]), separators=(",", ":")).encode()
    head += b" " * (-len(head) % 4)
    with open(path, "wb") as f:
        f.write(struct.pack("<III", 0x46546C67, 2, 28 + len(head) + len(blob)))
        f.write(struct.pack("<II", len(head), 0x4E4F534A) + head + struct.pack("<II", len(blob), 0x004E4942) + blob)
    print(f"exported {path}: {sum(len(n[2]) for n in nodes)} triangles in {len(nodes)} meshes:",
          ", ".join(f"{n[0]} {len(n[2])}" for n in nodes))


def _plan(glass, layout):
    """The cabin's ends, the windows' foot and head; half its width, its row of seats and none behind
    it, no wall; the doors' lines; the trunk's gap: along the car as the glTF has it, z to the back."""
    ys, zs, xs = ([p[i] for p in glass.points] for i in (1, 2, 0))
    none = 99.0
    front, back = layout.DOORS
    return [round(v, 3) for v in (-max(ys), -min(ys), min(zs), max(zs), max(map(abs, xs)), -(layout.EYE.y - 0.27), none, 0.0,
                                  -front, -back, none, none, *layout.GATE, 0.0)]


def export(path, shell, layout):
    """Writes the three versions of the car now in the scene, finished and shaded, beside `path`, its
    file without `.glb`. `shell` is its skin with nothing cut into it, closed and smooth; `layout`
    has its EYE, its WHEELS (what wheels.fit takes), the ARCH radii front and rear, the DOORS' lines
    along the car, front and rear, and the GATE's gap: half its width, its foot and its top."""
    have = bpy.data.objects
    w = layout.WHEELS
    lamps = [o for o in have if o.name.startswith("lights_")]
    popups = [have[name] for name in ("popup_left", "popup_right") if name in have]

    def seen_from_outside(but):
        """Every piece but those too thin for any of these versions to show, shut lines and ribs, and
        paint that lies in the dark under something."""
        soup = Soup()
        for name in ("body", "wing", "mirror_left", "mirror_right"):
            if name in have:
                soup.take(have[name], but)
        for ob in lamps:
            soup.take(ob, but)
        return soup.only([k for piece in soup.pieces() if _width(soup, piece) > 0.008 for k in piece
                          if soup.names[k] != "paint" or max(soup.shades[k]) > 0.35])
    outside = seen_from_outside(("heater_line", "plate_ink", "plate_band"))
    glass = Soup().take(have["glass"])
    inside = Soup().take(have["interior"], but=("dial_marking", "dial_redline", "needle", "lcd", "lcd_bar", "lcd_frame"))
    inside.take(have["steering_wheel"])
    figure = cabin.mannequin(layout.EYE, have["steering_wheel"].location)
    inside.take(figure)
    colors = _colors()
    skin = Soup().take(shell)
    tail = w["axle_r"] - 0.35

    # ---- near
    def matters(soup, names, k):
        c = [sum(soup.points[v][i] for v in soup.tris[k]) / 3 for i in range(3)]
        worth = 5.0 if c[1] < tail else 1.0
        if names[k].startswith("lamp_"):
            return worth * 8
        a, b, d = (soup.points[v] for v in soup.tris[k])
        down = (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0]) < 0
        return 0.1 if down and c[2] < 0.35 else 0.3 * worth if names[k].startswith(("trim", "intake", "caliper")) else worth

    def lighten(soup, targets, weigh=True):
        tags = [(*_surface(n, soup.points[t[0]][0], colors), False) for n, t in zip(soup.names, soup.tris)]
        return simplify(soup.points, soup.tris, tags, targets,
                        (lambda k: matters(soup, soup.names, k)) if weigh else (lambda k: 1.0))

    def popup(ob, n, plain=True):
        """A pop-up headlamp in n triangles, its corners about its hinge, shut: 3 mm higher than the
        finished car's, clear of a hood made coarser. Plain, its lens is a flat disc."""
        hinge = ob.matrix_world.translation - Vector((0, 0, 0.003))
        soup = Soup().take(ob, ("lamp_head", "lamp_housing", "chrome") if plain else ())
        out = [[(p - hinge, *rest) for p, *rest in tri]
               for tri in _dress(lighten(soup, (n - 10 if plain else n,), weigh=False)[0], [soup])]
        if plain:
            # Raised, the lamp looks straight ahead.
            up = Matrix.Rotation(math.radians(ob["open_deg"]), 3, "X")
            others = {m.name.split(".")[0] for m in ob.data.materials} - {"lamp_head"}
            lens = [up @ (Vector(p) - hinge) for p in Soup().take(ob, others).points]
            lo, hi = (Vector([f(p[i] for p in lens) for i in range(3)]) for f in (min, max))
            ring = [Vector((x, hi.y, z)) for x, z in circle((hi.x - lo.x) / 2, 12, (lo.x + hi.x) / 2, (lo.z + hi.z) / 2)]
            what, color = _surface("lamp_head", 0, colors)
            out += [[(p @ up, Vector((0, 1, 0)) @ up, SPOT[what], (*color, float(what))) for p in (ring[0], ring[k + 1], ring[k])]
                    for k in range(1, 11)]
        return out
    near_wheels = []
    for name, size, y in (("wheel_f", w["front"], w["axle_f"]), ("wheel_r", w["rear"], w["axle_r"])):
        ob = wheels.wheel("light_" + name, size, w["design"], _wheel_materials(), w.get("nuts", 5), fine=False)
        ob.location = (0, 0, 0)
        bpy.context.view_layer.update()
        right = _raw(Soup().take(ob), colors)
        bpy.data.objects.remove(ob)
        left = [[(Vector((-p.x, p.y, p.z)), Vector((-n.x, n.y, n.z)), uv, c) for p, n, uv, c in tri][::-1] for tri in right]
        near_wheels += [(name + "l", (-size["half_track"], y, size["radius"]), left, None),
                        (name + "r", (size["half_track"], y, size["radius"]), right, None)]
    panes = _dress(lighten(glass, (460,), weigh=False)[0], [glass])
    room = _dress(lighten(inside, (1900,), weigh=False)[0], [inside])
    moving = near_wheels + [(ob.name, ob.location, popup(ob, 320, plain=False), dict(open_deg=ob["open_deg"])) for ob in popups]
    left_over = NEAR - sum(len(n[2]) for n in moving) - len(panes) - len(room)
    shown = _dress(lighten(outside, (left_over,))[0], [outside])
    plan = dict(plan=_plan(glass, layout))
    _write(path + "-near.glb", [("body", (0, 0, 0), shown + room, plan), ("glass", (0, 0, 0), panes, None)] + moving)

    # ---- mid and far
    whole = seen_from_outside(("heater_line", "frit", "plate_ink", "plate_band"))
    whole.take(have["glass"])
    for ob in popups:                                                 # their lids, shut
        whole.take(ob, [m.name.split(".")[0] for m in ob.data.materials if m.name != "paint"])
    # Where the headlamps pop up, the lamps in the bumper are only small ones to park with.
    points, faces, tags = _painted(shell, _worth_painting(whole), layout, colors, bowls=not popups)
    stand = _standing(whole, shell)
    # The driver, and the seats and dash of an open car, stand out of its skin; a closed one hides them.
    stand_in = _standing(inside, shell)
    for soup in (stand, stand_in):
        base = {}
        for t, name in zip(soup.tris, soup.names):
            for v in t:
                if v not in base:
                    base[v] = len(points)
                    points.append(soup.points[v])
            faces.append(tuple(base[v] for v in t))
            tags.append((*_surface(name, soup.points[t[0]][0], colors), False))

    def worth(k):
        c = [sum(points[v][i] for v in faces[k]) / 3 for i in range(3)]
        if tags[k][0] == HEAD:
            return 40.0                              # small, but all that tells of a car's front at night
        fine = tags[k][0] in (TAIL, LEFT, RIGHT, PLATE, METAL)
        return (4.0 if c[1] < tail else 1.0) * (3.0 if fine else 1.0) * (0.15 if c[2] < 0.24 else 1.0)
    moving = [(f"wheel_{end}{side_}", (side * size["half_track"], y, size["radius"]), _wheel(size, side, Vector(), 20), None)
              for end, size, y in (("f", w["front"], w["axle_f"]), ("r", w["rear"], w["axle_r"]))
              for side_, side in (("l", -1), ("r", 1))]
    fixed = [t for _, place, _, _ in moving
             for t in _wheel(w["front"] if place[1] > 0 else w["rear"], 1 if place[0] > 0 else -1, Vector(place), 8)]
    moving += [(ob.name, ob.location, popup(ob, 70), dict(open_deg=ob["open_deg"])) for ob in popups]
    for ob in popups:
        up = Matrix.Rotation(math.radians(ob["open_deg"]), 3, "X")
        fixed += [[(up @ p + ob.location, up @ m, *rest) for p, m, *rest in t] for t in popup(ob, 30)]
    mid, far = simplify(points, faces, tags, (MID - sum(len(n[2]) for n in moving), FAR - len(fixed)), worth)
    _write(path + "-mid.glb", [("body", (0, 0, 0), _dress(mid, [whole, inside], skin), plan)] + moving)
    _write(path + "-far.glb", [("body", (0, 0, 0), _dress(far, [whole, inside], skin) + fixed, plan)])
    bpy.data.objects.remove(figure)


def _wheel_materials():
    """The wheels' materials as the car has them, by the names wheels.py uses."""
    names = dict(rubber="rubber", rim="rim", rim_lip="rim_lip", brake="brake_disc")
    return {short: bpy.data.materials[name] for short, name in names.items() if name in bpy.data.materials}
