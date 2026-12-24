"""The nose: lamp doors that open at night, the corner lamps in their slots, fog lamps in ducts,
the mouth between them and the black chin.

Every opening is cut through the skin and lined; the lamps stand inside. A place on the nose is
(x, z) seen from ahead and a depth into the car, `deep`.
"""
import math

import bmesh
from mathutils import Matrix, Vector

from bodywork import LID
from kit.common import copy_object, join, lathe, loft, mat, mirror_x, prism, rounded_rect, set_origin, shade, tint
from kit.panels import GAP, NAMES, ROLL, SHADES, edge, face_in, frame, inlay, inset, rounded, sheet, side_of, strip, surface, tube
from tail import flutes

X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)

SLOT = rounded([(.752, .388, .012), (.764, .424, .010), (.742, .466, .010), (.590, .4665), (.440, .4605, .016), (.404, .430, .016), (.408, .390, .012), (.590, .386)], closed=True)
DUCT = rounded([(.702, .240, .014), (.704, .318, .010), (.590, .3235), (.466, .3245, .010), (.466, .248, .014), (.590, .2415)], closed=True)
MOUTH = rounded([(0, .3755), (.345, .371, .024), (.383, .300), (.394, .222, .016), (.250, .2255), (0, .2275)])
CHIN = [(-.9, .02), (.9, .02), (.9, .186), (.78, .182), (.66, .178), (.50, .183), (.30, .194), (0, .1995), (-.30, .194), (-.50, .183), (-.66, .178), (-.78, .182), (-.9, .186)]
OPEN = 34                     # degrees a lamp door opens
HINGE = Vector((0, 1.500, .668))


class Nose:
    def __init__(self, skin):
        self.skin = skin

    def deep(self, x, z, d):
        s = 1 if x >= 0 else -1
        p, _ = self.skin.front(x, z)
        lean = max(0.0, (abs(x) - .35) / .4) * .55
        return p + Vector((-s * lean, -1, 0)).normalized() * d

    def panel(self, name, x0, x1, z0, z1, d, material, nx=8, nz=1, relief=None, sharp=28):
        at = lambda e, t: e(t) if callable(e) else e

        def place(u, v):
            z = z0 + (z1 - z0) * v
            x = at(x0, z) + (at(x1, z) - at(x0, z)) * u
            return self.deep(x, z, d - (relief(u, v) if relief else 0)), None
        us, vs = ([i / n for i in range(n + 1)] for n in (nx, nz))
        ob = sheet(name, place, us, vs, [material], flip=True)
        shade(ob, sharp)
        return ob


def opening(skin, outline, M, wall="paint", deep=.05, floor=None, taper=0.0, roll=.006, turn=.018, close=False):
    """Cuts a closed outline, seen from ahead, out of the nose on both sides, and lines it: the rolled
    edge, walls deep into the car and, if asked for, a floor at the end of them."""
    out = []
    for s in ((1,) if close else (1, -1)):
        line = [(s * x, z) for x, z in outline]
        points, normals = skin.wrap(("front", line + line[:1]), closed=True, step=.045)
        across = frame(points, normals, True)
        c = prism(line, (0, 2.4, 0), X, Z, Y, .75)
        c.data.materials.append(mat("_slot"))
        skin.cut(c)
        inside = side_of(points, across)
        out.append(edge(points, normals, M, inside=inside, roll=roll, turn=turn, wall=wall))
        middle = sum(points, Vector()) / len(points)
        back = Vector((-s * .32 if not close else 0, -1, 0)).normalized()
        a = [p + c * inside * roll - n * (turn - .002) for p, c, n in zip(points, across, normals)]
        b = [p + (middle - p) * taper + back * deep for p in a]
        out.append(loft("walls", [a, b], [M[wall] if wall != "paint" else M["trim"]], sharp_angle=40))
        face_in(out[-1], middle + back * deep * .5)
        if floor:
            f = loft("floor", [b, [sum(b, Vector()) / len(b)] * len(b)], [M[floor]], sharp_angle=40)
            face_in(f, middle)
            out.append(f)
    return out


def corner_lamps(skin, ref, N, M):
    """Position lamp, turn signal and driving lamp in one strip behind a clear cover, right side."""
    x_out = lambda z: .738 - .10 * (z - .41)
    z0, z1 = .4065, .4495
    turn = N.panel("turn", .555, .664, z0, z1, .034, M["turn"], 36, 1, flutes(9, .005))
    head = [N.panel("inner", .446, .549, z0, z1, .036, M["head"], 16, 6,
                    lambda u, v: .005 * abs(math.sin(8 * math.pi * u)) + .003 * abs(math.sin(3 * math.pi * v))),
            N.panel("outer", .670, x_out, z0, z1, .032, M["head"], 12, 6,
                    lambda u, v: .005 * abs(math.sin(6 * math.pi * u)) + .003 * abs(math.sin(3 * math.pi * v)))]
    dark = [N.panel("ledge", .425, .755, .398, .458, .046, M["tip"], 10, 1)]
    for x in (.552, .667):
        dark.append(N.panel("post", x - .003, x + .003, z0, z1, .026, M["trim"], 1, 1))
    # The unit's own rim and clear cover, a finger's width behind the paint.
    rim = rounded([(.733, .402, .006), (.736, .428, .006), (.728, .4535, .008), (.590, .4535), (.442, .4515, .008), (.441, .403, .006), (.590, .4015)], closed=True)
    pts = [N.deep(x, z, .0255) for x, z in rim]
    small = [N.deep(x, z, .0235) for x, z in inset(rim, .0045)]
    if len(small) == len(pts):
        dark.append(loft("rim", [[N.deep(x, z, .046) for x, z in rim], pts, small], [M["trim"]], sharp_angle=35))
    cover = surface(skin, ref, prism(inset(rim, .003), (0, 2.4, 0), X, Z, Y, .75), M["glass"], .0225, "cover")
    return turn, head, dark, cover


def fogs(N, M):
    """A rectangular fog lamp at the inner end of each duct."""
    c = N.deep(.530, .284, .022)
    f = Vector((.16, 1, 0)).normalized()
    u, v = Vector((f.y, -f.x, 0)), Vector((0, 0, 1))
    secs = []
    for d, w, h, r in ((-.06, .100, .048, .012), (-.004, .114, .060, .010), (.004, .114, .060, .010), (.004, .102, .048, .007), (-.006, .098, .044, .006)):
        secs.append([c + f * d + u * a + v * b for a, b in rounded_rect(w, h, r, 3)])
    case = loft("fog_case", secs, [M["trim"]], sharp_angle=35)

    def place(a, b):
        r = .0025 * abs(math.sin(10 * math.pi * a)) if 0 < b < 1 else 0
        return c + f * (-.005 + r) + u * (a - .5) * .098 + v * (b - .5) * .044, None
    lens = sheet("fog", place, [i / 40 for i in range(41)], [0, .12, .88, 1], [M["head"]])
    shade(lens, 28)
    return case, lens


def mouth(skin, M):
    """The mouth, its grille and the bar across it."""
    whole = MOUTH + [(-x, z) for x, z in reversed(MOUTH[1:-1])]
    out = opening(skin, whole, M, deep=.13, floor="trim", taper=.10, turn=.026, close=True)
    y = 2.150
    for z in (.250, .272, .322, .344):
        out.append(loft("slat", [[(x, y - .06 - .35 * x * x + a, z + b) for a, b in ((.012, 0), (.006, .004), (-.03, .004), (-.03, -.002))]
                                 for x in (-.37, -.2, 0, .2, .37)], [M["trim"]], caps=True, sharp_angle=30))
    bar = [[(x, y - .012 - .32 * x * x + a, .2965 + b) for a, b in ((.012, 0), (.009, .0055), (-.035, .009), (-.035, -.009), (.009, -.0055))]
           for x in (-.385, -.28, -.14, 0, .14, .28, .385)]
    out.append(loft("bar", bar, [M["paint"]], caps=True, sharp_angle=30))
    return out


def door_strip(skin, M, s):
    """The gap round a lamp door, in two halves: (the door's own edge, the skin's)."""
    points, normals = skin.wrap(("top", LID + LID[:1]), s=s, closed=True)
    across = frame(points, normals, True)
    k = side_of(points, across)
    w = GAP / 2
    skin.cut(tube(points, normals, across, -w - ROLL, w + ROLL, .01, .026, True, mat("_slot")))
    e = w + ROLL + .0012
    mine = strip(points, normals, [a * k for a in across],
                 [(e, -.0003, 0, 0), (w, -.0026, -62, 1), (w, -.016, -88, 1)], True, [M["paint"], M["trim"]], "door_edge", (*SHADES, .1))
    skins = strip(points, normals, [a * k for a in across],
                  [(-e, -.0003, 0, 0), (-w, -.0026, 62, 1), (-w, -.030, 88, 1)], True, [M["paint"], M["trim"]], "skin_edge", (*SHADES, .1))
    return mine, skins


def lamp_box(skin, M, s):
    """What rises under a lamp door: painted cheeks with a black frame and two round lamps between.
    Closed, all of it keeps clear of the door's underside."""
    # In the door's own frame, y ahead of the hinge and z up. The lamps look level once it is open.
    a = math.radians(OPEN)
    f, v, u = Vector((0, math.cos(a), -math.sin(a))), Vector((0, math.sin(a), math.cos(a))), Vector((1, 0, 0))
    w, h = .212, .094
    # Its upper edge keeps under the closed door.
    top = Vector((0, .250, -.112))
    c = top - v * (h / 2 + .004) - f * .012 + u * .553 * s
    out = []
    # Cheeks: from under the door's edge down to the foot of the lamps, back to the hinge.
    foot = c - v * h / 2
    for k in (1, -1):
        x = c.x + k * (w / 2 + .003)
        # Its upper edge starts above the door and is brought down to it below.
        side = [(.012, 0), (.09, 0), (.17, 0), (top.y + .006, 0), (foot.y + .004, foot.z), (.080, -.085)]
        out.append(prism(side, (x, 0, 0), Y, Z, X, .0025, "cheek", [M["paint"]]))
    ring = [c + u * x + v * z for x, z in rounded_rect(w, h, .010, 2)]
    inner = [c + u * x + v * z for x, z in rounded_rect(w - .014, h - .014, .007, 2)]
    sunk = [p - f * .022 for p in inner]
    back = [c - f * .030 + u * x + v * z for x, z in rounded_rect(w, h, .010, 2)]
    out.append(loft("lamp_frame", [back, ring, inner, sunk], [M["trim"]], sharp_angle=35))
    out.append(loft("lamp_back", [sunk, [c - f * .022] * len(sunk)], [M["trim"]]))
    for x in (-.0505, .0505):
        o = c + u * x - f * .020
        bowl = lathe("bowl", [(.0430, .0155), (.0415, .0135), (.032, .004), (.016, -.001)], 28, [M["tip"]], axis="Y", sharp_angle=50)
        lens = lathe("lens", [(.0405, .0115), (.032, .0150), (.018, .0172), (0, .0180)], 28, [M["head"]], axis="Y")
        m = Matrix((u, f, v)).transposed().to_4x4()
        for ob in (bowl, lens):
            ob.data.transform(Matrix.Translation(o) @ m)
            out.append(ob)
    for ob in out:
        ob.data.transform(Matrix.Translation(HINGE))
        for p in ob.data.vertices:
            p.co.z = min(p.co.z, skin.top(p.co.x, p.co.y)[0].z - .009)
    # A brow closes the space between the lamps and the door over them.
    lip = lambda x: skin.top(x, HINGE.y + top.y)[0] - Vector((0, 0, .009))
    xs = [c.x + w * (i / 5 - .5) for i in range(6)]
    out.append(sheet("brow", lambda x, k: (Vector((x, HINGE.y + c.y, HINGE.z + c.z)) + v * (h / 2) if not k else lip(x), (0, 1, 0)), xs, [0, 1], [M["trim"]]))
    return out


def underside(door, M):
    """What one sees of a raised door from ahead."""
    ob = copy_object(door, "underside")
    ob.data.attributes.remove(ob.data.attributes[NAMES])         # the skin's normals, which look up
    ob.data.flip_normals()
    for v in ob.data.vertices:
        v.co.z -= .005
    ob.data.materials.clear()
    ob.data.materials.append(M["trim"])
    ob.data.polygons.foreach_set("material_index", [0] * len(ob.data.polygons))
    return tint(ob, .5)


def doors(skin, M):
    """(popup nodes, the wells under them): the lids are the skin's own islands inside the gaps."""
    edges = {s: door_strip(skin, M, s) for s in (1, -1)}
    wells = []
    for s in (1, -1):
        line = [(s * x, y) for x, y in inset(LID, -.004)]
        low = [Vector((x, y, .40)) for x, y in line]
        high = [skin.top(x, y)[0] - Vector((0, 0, .012)) for x, y in line]
        well = loft("door_well", [high, low], [M["trim"]], sharp_angle=40)
        face_in(well, Vector((.56 * s, 1.65, .5)))
        floor = loft("door_floor", [low, [Vector((.56 * s, 1.65, .40))] * len(low)], [M["trim"]])
        face_in(floor, Vector((.56 * s, 1.65, .6)))
        wells += [well, floor]
    return edges, wells


def take_doors(skin, edges, M):
    """Once the slots are open: moves each door's island from the skin into a node on its hinge."""
    out = {}
    for s, name in ((1, "popup_right"), (-1, "popup_left")):
        door = copy_object(skin.ob, name)
        x0, x1, y0, y1 = .43, .71, 1.475, 1.82
        for ob, mine in ((door, True), (skin.ob, False)):
            bm = bmesh.new()
            bm.from_mesh(ob.data)
            seen, drop = set(), []
            for f in bm.faces:
                if f in seen:
                    continue
                stack, island = [f], []
                seen.add(f)
                while stack:
                    g = stack.pop()
                    island.append(g)
                    for e in g.edges:
                        for h in e.link_faces:
                            if h not in seen:
                                seen.add(h)
                                stack.append(h)
                c = [v.co for g in island for v in g.verts]
                lid = all(x0 < p.x * s < x1 and y0 < p.y < y1 for p in c)
                if lid != mine:
                    drop += island
            bmesh.ops.delete(bm, geom=drop, context="FACES")
            bm.to_mesh(ob.data)
            bm.free()
        under = underside(door, M)
        parts = [door] + lamp_box(skin, M, s)
        for p in parts:
            tint(p, 1.0)
        node = join(name, parts + [edges[s][0], under])
        set_origin(node, HINGE + Vector((.553 * s, 0, 0)))
        node["open_deg"] = OPEN
        out[name] = node
    return out


def build(skin, ref, M):
    """(lamp parts by group, parts that join the body, what stands unlit in the lamps, the doors' edges)"""
    N = Nose(skin)
    body = opening(skin, SLOT, M, deep=.030, roll=.007, turn=.022)
    turn, head, dark, cover = corner_lamps(skin, ref, N, M)
    body += opening(skin, DUCT, M, deep=.10, floor="trim", taper=.12, turn=.022)
    case, fog = fogs(N, M)
    body += mouth(skin, M)
    units = dark + [mirror_x(o, o.name + "_l") for o in dark] + [case, mirror_x(case, "fog_case_l")]
    body.append(inlay(skin, ref, ("front", CHIN), M["trim"], sink=-.004))
    heads = head + [fog]
    heads += [mirror_x(o, o.name + "_l") for o in heads]
    edges, wells = doors(skin, M)
    body += wells + [e[1] for e in edges.values()]
    return dict(head=heads, turn_right=[turn], turn_left=[mirror_x(turn, "turn_l")], cover=[cover, mirror_x(cover, "cover_l")]), body, units, edges
