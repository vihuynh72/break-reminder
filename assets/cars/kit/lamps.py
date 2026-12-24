"""Lamps with depth: a pocket cut into the body along its skin, a reflector or projector in it that
looks straight ahead, and a clear cover that closes it; and round rear lamps whose ridged rings and
domed middle light apart; and headlamps that rise out of the hood.

The game lights whatever wears `lamp_head`, `lamp_tail`, `lamp_brake`, `lamp_turn` or `lamp_reverse`
in one even color, so what is meant to stay dark between lit parts, the ridges' risers, bulb caps
and bezels, wears something else. A unit is a dict from a role to its objects: the roles `head`,
`tail`, `brake`, `turn` and `reverse` are lenses, `reflex` a red reflector, `unit` all else that never
lights, `cover` the glass.
"""
import math

import bmesh
from mathutils import Matrix, Vector

from kit.common import (apply_modifiers, boolean, circle, join, lathe, mat, mesh_object, mirror_x, on_surface, prism,
                        rounded_rect)

LENSES = dict(head="head", tail="tail", brake="brake_lamp", turn="turn", reverse="reverse", reflex="reflex")
CLEAR, SMOKED = 0.14, 0.55     # the share of the windows' tint a lamp's cover has


def materials(M):
    """The lamps' own materials, added to the car's."""
    M["head"] = mat("lamp_head", "#d9dde2", metallic=0.6, rough=0.12)
    # Behind a cover, which has the gloss: with one of their own they would show the sky, not red.
    M["tail"] = mat("lamp_tail", "#8c0606", rough=0.35, specular=0.12)
    M["brake_lamp"] = mat("lamp_brake", "#a00808", rough=0.30, specular=0.12)
    M["turn"] = mat("lamp_turn", "#b4560c", rough=0.35, specular=0.12)
    # A bright bowl by day, not a white spot.
    M["reverse"] = mat("lamp_reverse", "#c4c8cc", metallic=0.85, rough=0.18)
    M["housing"] = mat("lamp_housing", "#1d1f21", metallic=0.6, rough=0.32)
    M["reflector"] = mat("lamp_reflector", "#c9ccd0", metallic=1.0, rough=0.16)
    M["riser"] = mat("lamp_riser", "#1c0304", rough=0.5, specular=0.1)
    M["reflex"] = mat("reflector", "#6a0a08", rough=0.2)
    return M


# ---- in the lamp's own frame: +z looks out of the car, the front edge lies at z = 0 ------------

def _bands(name, bands, M, segments, facets=False):
    """Turned parts from (material, profile) pairs, each profile (radius, height) from outside in.
    With `facets` every piece is flat, and the light breaks up on them."""
    return [lathe(name, prof, segments, [M[m]], axis="Z", smooth=not facets, sharp_angle=32) for m, prof in bands]


def projector(r, M, segments=20):
    """A glass lens in a bright shroud."""
    unit = _bands("projector", [("reflector", [(r, 0.0), (0.95 * r, -0.05 * r), (0.76 * r, -0.36 * r)]),
                                ("trim", [(0.76 * r, -0.36 * r), (0.70 * r, -0.28 * r), (0.63 * r, -0.36 * r)])], M, segments)
    lens = _bands("lens", [("head", [(0.63 * r, -0.36 * r), (0.55 * r, -0.17 * r), (0.32 * r, -0.05 * r), (0.0, -0.01 * r)])],
                  M, segments)
    return dict(unit=unit, head=lens)


def reflector(r, M, lit="head", segments=20):
    """A deep bowl whose middle glows round the capped bulb."""
    deep = 0.72 * r
    z = lambda s: deep * (s * s - 1)          # noqa: E731  (a parabola, its focus on the bulb)
    unit = _bands("bowl", [("reflector", [(r, 0.0), (0.88 * r, z(0.88)), (0.74 * r, z(0.74))])], M, segments, facets=True)
    unit += _bands("cap", [("trim", [(0.17 * r, -0.62 * deep), (0.17 * r, -0.30 * deep), (0.11 * r, -0.22 * deep),
                                     (0.0, -0.22 * deep)])], M, 10)
    lens = _bands("lens", [(LENSES[lit], [(0.74 * r, z(0.74)), (0.52 * r, z(0.52)), (0.30 * r, z(0.30)), (0.0, z(0.0))])],
                  M, segments, facets=True)
    return {"unit": unit, lit: lens}


def drum(r, M, ring="tail", centre="brake", segments=24):
    """A round rear lamp: a thin bright bezel, a ring of three faceted ridges, their risers dark, and
    a domed middle in a bezel of its own."""
    unit = [("chrome", [(r + 0.0035, -0.002), (r + 0.0035, 0.002), (r + 0.001, 0.0035), (r - 0.001, 0.0015), (0.975 * r, -0.010)])]
    lit = []
    step = 0.128 * r
    edge = 0.975 * r
    for k in range(3):
        a, b = edge - k * step, edge - (k + 1) * step
        unit.append(("riser", [(a, -0.012), (a - 0.16 * step, -0.004)]))
        lit.append((LENSES[ring], [(a - 0.16 * step, -0.004), (b, -0.012)]))
    inner = edge - 3 * step
    unit.append(("chrome", [(inner, -0.012), (inner - 0.004, -0.001), (inner - 0.008, -0.013)]))
    c = inner - 0.008
    unit.append(("riser", [(0.46 * c, -0.0035), (0.40 * c, -0.007)]))
    middle = [(LENSES[centre], [(c, -0.013), (0.78 * c, -0.007), (0.46 * c, -0.0035)]),
              (LENSES[centre], [(0.40 * c, -0.007), (0.24 * c, -0.001), (0.0, 0.0005)])]
    return merge({"unit": _bands("drum", unit, M, segments), ring: _bands("ring", lit, M, segments, facets=True)},
                 {centre: _bands("centre", middle, M, segments, facets=True)})


def stud(r, M, lit="brake", segments=24):
    """A domed lens in a bright bezel, to stand in a flat lamp."""
    unit = [("chrome", [(r + 0.004, -0.012), (r + 0.004, 0.0), (r + 0.0015, 0.0015), (r, -0.004)]),
            ("riser", [(0.62 * r, 0.0015), (0.55 * r, -0.002)])]
    lens = [(LENSES[lit], [(r, -0.004), (0.85 * r, -0.0005), (0.62 * r, 0.0015)]),
            (LENSES[lit], [(0.55 * r, -0.002), (0.32 * r, 0.004), (0.0, 0.0055)])]
    return {"unit": _bands("stud", unit, M, segments), lit: _bands("lens", lens, M, segments)}


def sealed(r, M, segments=24):
    """A round headlamp behind one ribbed glass, in a bright ring."""
    unit = [("chrome", [(r + 0.007, -0.006), (r + 0.007, 0.004), (r + 0.003, 0.007), (r, 0.003)])]
    lens, step = [], r / 4
    for k in range(4):
        a, b = r - k * step, r - (k + 1) * step
        rise = 0.014 * (1 - (a / r) ** 2)
        unit += [("housing", [(a, 0.003 + rise), (a - 0.0022, 0.0055 + rise)])] if k else []
        lens.append(("head", [(a - 0.0022 * (k > 0), 0.003 + rise + 0.0025 * (k > 0)), (max(b, 0.0), 0.003 + 0.014 * (1 - (max(b, 0.0) / r) ** 2))]))
    return dict(unit=_bands("ring", unit, M, segments), head=_bands("lens", lens, M, segments))


# ---- into the car ------------------------------------------------------------------------

def place(unit, at, look, up=(0, 0, 1)):
    """Moves a unit to `at`, looking along `look`."""
    n = Vector(look).normalized()
    u = Vector(up).cross(n).normalized()
    m = Matrix((u, n.cross(u), n)).transposed().to_4x4()
    m.translation = at
    for ob in (o for obs in unit.values() for o in obs):
        ob.data.transform(m)
    return unit


def merge(*units):
    out = {}
    for unit in units:
        for role, obs in unit.items():
            out.setdefault(role, []).extend(obs)
    return out


def mirrored(unit):
    """The same lamp on the car's other side."""
    return {role: [mirror_x(o, o.name + "_l") for o in obs] for role, obs in unit.items()}


def pocket(ref, outline, frame, depth):
    """A closed solid under an outline on ref's surface, from just outside the skin to `depth`
    inside it, the same everywhere however the skin bends: what `cut` takes out of the body."""
    skin = on_surface(ref, outline, frame, "pocket", mat("_cutter"), 0.0)
    m = skin.modifiers.new("deep", "SOLIDIFY")
    m.thickness, m.use_rim = depth + 0.004, True
    m.offset = -1 + 2 * 0.004 / m.thickness
    return apply_modifiers(skin)


def hole(at, look, r, depth):
    """A round pocket's solid, for a lamp of radius r standing at `at`."""
    n = Vector(look).normalized()
    u = Vector((0, 0, 1)).cross(n).normalized()
    return prism(circle(r, 32), at, u, n.cross(u), n, depth, "pocket")


def cut(bodies, solid, material, both=True):
    """Takes a solid, and its mirror image, out of each body; the pocket's walls wear `material`."""
    solid.data.materials.clear()
    solid.data.materials.append(material)
    solids = [solid, mirror_x(solid, "pocket_l")] if both else [solid]
    for i, ob in enumerate(bodies):
        for s in solids:
            boolean(ob, s, keep=i + 1 < len(bodies))


def cover(ref, outline, frame, M, tint=CLEAR):
    """The clear or smoked cover over a pocket, in the body's own skin. The game multiplies the vertex
    colors in, their alpha too, which thins the windows' tint to the cover's; with the texture
    coordinates it is laid out as the cabin glass the game knows."""
    ob = on_surface(ref, outline, frame, "cover", M["glass"], 0.0006)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    # The cut leaves slivers, and corners split them into triangles that face any way.
    bmesh.ops.triangulate(bm, faces=bm.faces)
    bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=2e-4)
    bm.to_mesh(ob.data)
    bm.free()
    colors = ob.data.color_attributes.new("ao", "BYTE_COLOR", "POINT")
    colors.data.foreach_set("color", [1.0, 1.0, 1.0, tint] * len(colors.data))
    ob.data.uv_layers.new(name="UVMap")
    return dict(cover=[ob])


def cluster(bodies, ref, outline, frame, units, look, M, deep=0.075, lean=0.35, margin=0.007, tint=CLEAR):
    """Several round units in one pocket under one cover flush with the body. `outline(more)` is the
    cover's outline, `more` wider; a unit is (a, b, its radius, what makes it) in the frame's plane."""
    cut(bodies, pocket(ref, outline(0.0025), frame, deep), M["housing"])
    out = [place(make(r, M), *sunk(ref, frame, a, b, r, look, lean, margin)) for a, b, r, make in units]
    return merge(cover(ref, outline(0.0), frame, M, tint), *out)


def sunk(ref, frame, a, b, r, forward, lean=0.35, margin=0.007):
    """Where a round unit of radius r goes that stands behind the point (a, b) of a frame: (its
    place, the way it looks). It looks `forward`, leaning a little with the skin, just so deep that
    no edge of it reaches the cover."""
    p, n, u, v = frame
    ok, q, m, _ = ref.ray_cast(p + u * a + v * b + n * 0.3, -n)
    look = (Vector(forward) * (1 - lean) + m * lean).normalized()
    return q - m * (r * m.cross(look).length + margin), look


def strip(bodies, ref, w, h, r, frame, role, M, deep=0.016, pitch=0.011, both=True):
    """A flat lamp, w by h, let into the skin of each body: a ribbed lens on the floor of a shallow
    pocket under a clear cover."""
    cut(bodies, pocket(ref, rounded_rect(w, h, r, 3), frame, deep), M["housing"], both)
    lens = on_surface(ref, rounded_rect(w - 0.004, h - 0.004, r, 3), frame, "lens", M[LENSES[role]], 0.006 - deep)
    n = int((w - 0.012) / pitch)
    spans = [(pitch * (k - (n - 1) / 2), -h / 2 + 0.004, h / 2 - 0.004) for k in range(n)]
    unit = [ribs(ref, frame, spans, deep - 0.0075, 0.0016, M["riser" if role != "reverse" else "housing"])]
    return merge({role: [lens], "unit": unit}, cover(ref, rounded_rect(w - 0.003, h - 0.003, r, 3), frame, M))


def ribs(ref, frame, spans, sunk, wide, material, name="rib"):
    """Upright strips on the lens sunk `sunk` under ref's skin, one for each (a, low, high) in the
    frame's plane: what divides a flat lens into ridges."""
    p, n, u, v = frame
    verts, faces = [], []
    for a, low, high in spans:
        base = len(verts)
        for b in (low, (low + high) / 2, high):
            for side in (-wide / 2, wide / 2):
                ok, q, m, _ = ref.ray_cast(p + u * (a + side) + v * b + n * 0.2, -n)
                verts.append(q - m * sunk)
        faces += [(base + i, base + i + 1, base + i + 3, base + i + 2) for i in (0, 2)]
    ob = mesh_object(name, verts, faces, [material], smooth=False)
    if ob.data.polygons and ob.data.polygons[0].normal.dot(n) < 0:
        ob.data.flip_normals()
    return ob


def popup(ref, outline, hinge, r, M, open_deg=52):
    """A headlamp that rises out of the hood, for the right side: (its node, what it leaves on the
    hood). The lid is the hood's own skin inside `outline`, drawn in plan; `hinge` is a point (y, z)
    on the axis at its rear edge. Built open, looking straight ahead, then turned shut."""
    down = (Vector((0, 0, 0.7)), Vector((0, 0, 1)), Vector((1, 0, 0)), Vector((0, 1, 0)))
    lid = on_surface(ref, outline(0.0), down, "lid", M["paint"], 0.0016)
    well = on_surface(ref, outline(0.0035), down, "lamp_well", M["trim"], 0.0005)
    xs, ys = [a for a, _ in outline(0.0)], [b for _, b in outline(0.0)]
    x0, x1, mid = min(xs) + 0.012, max(xs) - 0.012, (min(xs) + max(xs)) / 2
    axis = Vector((mid, *hinge))
    turn = Matrix.Translation(axis) @ Matrix.Rotation(math.radians(open_deg), 4, "X") @ Matrix.Translation(-axis)
    lid.data.transform(turn)

    def hood(x, y):
        return ref.ray_cast(Vector((x, y, 3.0)), Vector((0, 0, -1)))[1]

    def under_lid(x):
        """The lid's front edge at x, raised, less the sheet's thickness."""
        return (turn @ hood(x, max(ys) - 0.010)).z - 0.015
    y = (turn @ hood(mid, max(ys) - 0.010)).y - 0.014
    low = min(under_lid(x) for x in (x0, mid, x1))
    z0 = low - 2 * r - 0.036
    # The face round the lamp, from its circle out to its edges, the upper one along the lid, and
    # the case back to the hinge.
    at = Vector((mid, y, low - r - 0.014))
    n = 24
    verts = []
    for k in range(n):
        a = 2 * math.pi * k / n
        c, s = math.cos(a), math.sin(a)
        reach = (x1 - x0) / 2 / max(abs(c), 1e-6)
        for _ in range(4):
            edge = under_lid(min(max(mid + c * reach, x0), x1)) if s > 0 else z0
            reach = min((x1 - x0) / 2 / max(abs(c), 1e-6), abs(edge - at.z) / max(abs(s), 1e-6))
        verts += [at + Vector((c, 0, s)) * (r + 0.004), at + Vector((c, 0, s)) * reach]
    faces = [(2 * k, 2 * k + 1, 2 * ((k + 1) % n) + 1, 2 * ((k + 1) % n)) for k in range(n)]
    base = len(verts)
    back = [hood(x, hinge[0] + 0.012) - Vector((0, 0, 0.012)) for x in (x0, x1)]
    verts += [Vector((x0, y, z0)), Vector((x0, y, under_lid(x0))), back[0], Vector((x1, y, z0)), Vector((x1, y, under_lid(x1))),
              back[1]]
    faces += [(base, base + 1, base + 2), (base + 3, base + 5, base + 4), (base, base + 2, base + 5, base + 3)]
    case = mesh_object("case", verts, faces, [M["trim"]], smooth=False)
    if case.data.polygons[0].normal.y < 0:
        case.data.flip_normals()
    lamp = place(sealed(r, M), at + Vector((0, 0.001, 0)), (0, 1, 0))
    node = join("popup_right", [lid, case] + [o for obs in lamp.values() for o in obs])
    node.data.transform(Matrix.Translation(-axis) @ turn.inverted())
    node.location = axis
    node["open_deg"] = float(open_deg)
    return node, well


def finish(right, middle=None):
    """All of a car's lamps from its right-hand ones and those that have no twin: (the lit nodes by
    name, `lamp_units`, which joins the body once its shading is baked, and `lamp_covers`)."""
    left, middle = mirrored(right), middle or {}
    nodes = {}
    for role in ("head", "tail", "brake"):
        nodes[f"lights_{role}"] = join(f"lights_{role}", right[role] + left[role] + middle.get(role, []))
    nodes["lights_turn_right"] = join("lights_turn_right", right["turn"])
    nodes["lights_turn_left"] = join("lights_turn_left", left["turn"])
    # The reversing lamps light by their material alone, whatever node they are in.
    units = join("lamp_units", [o for side in (right, left, middle) for role in ("unit", "reverse", "reflex")
                                for o in side.get(role, [])])
    covers = join("lamp_covers", right["cover"] + left["cover"] + middle.get("cover", []))
    return nodes, units, covers
