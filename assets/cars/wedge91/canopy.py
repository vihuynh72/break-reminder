"""The canopy: windscreen, roof, side glass and the glass hatch over the engine, one smooth
bubble whose foot sinks into the body's skin.

Three lines run back along it: the FOOT on the belt, the RAIL where the sides turn over into
the windscreen, the roof and the hatch, and the MIDDLE. Stations count from the cowl to the
hatch's rear edge; HEADER and ROOF_END are where the windscreen meets the roof and the roof
the hatch.
"""
import math

import bmesh
import numpy as np

from kit.cage import Curve, quads, settle
from kit.common import copy_object, mat, mesh_object, prism
from kit.panels import drop_slots, edge, frame, gap, inlay, rounded, side_of, strip
from skin import BELT_X, BELT_Z

HEADER, ROOF_END, LAST = 9, 14, 22
SIDES, ACROSS = 4, 5                 # faces from foot to rail, and from rail to middle

# By station: (y, z) of the middle, (x, y, z) of the rail; between the keys a smooth curve.
MIDDLE = [(0, 1.070, .748), (2, .872, .803), (4, .690, .903), (6, .520, 1.000), (8, .345, 1.088), (9, .235, 1.127),
          (10, .10, 1.141), (12, -.18, 1.141), (14, -.475, 1.118), (15, -.60, 1.091), (17, -.80, 1.034), (19, -.985, .968),
          (21, -1.175, .897), (22, -1.268, .860)]
RAIL = [(0, .716, .815, .728), (2, .661, .675, .806), (4, .608, .535, .886), (6, .553, .385, .966), (8, .498, .215, 1.043),
        (9, .474, .125, 1.076), (10, .461, .02, 1.095), (12, .452, -.23, 1.103), (14, .452, -.480, 1.094),
        (15, .468, -.585, 1.063), (17, .508, -.765, 1.002), (19, .547, -.92, .937), (21, .578, -1.06, .867), (22, .588, -1.115, .832)]
# The foot: y by station; it follows the belt a little inside the paint, then comes in round the hatch.
FOOT_Y = Curve((0, .790), (4, .52), (9, .10), (14, -.62), (17, -.82), (20, -.99), (22, -1.09))
INSIDE = Curve((.80, .016), (-.60, .014), (-.80, .016), (-.95, .024), (-1.05, .042), (-1.10, .062))
BULGE = Curve((0, .002), (5, .016), (10, .020), (16, .016), (22, .004))
SINK = .012


def lines(n):
    """The points across the right half at station n, foot to middle."""
    mid = np.array([0.0, *(Curve(*[(k[0], k[i]) for k in MIDDLE])(n) for i in (1, 2))])
    rail = np.array([Curve(*[(k[0], k[i]) for k in RAIL])(n) for i in (1, 2, 3)])
    y = FOOT_Y(n)
    foot = np.array([BELT_X(y) - INSIDE(y), y, BELT_Z(y) - SINK])
    out = []
    for i in range(SIDES):
        t = i / SIDES
        p = foot + (rail - foot) * t
        up = rail - foot
        side = np.array([up[2], 0, -up[0]]) / math.hypot(up[0], up[2])
        out.append(p + side * BULGE(n) * math.sin(math.pi * t) ** .8)
    for i in range(ACROSS + 1):
        u = 1 - i / ACROSS
        u = u ** .9
        out.append(np.array([rail[0] * u, mid[1] + (rail[1] - mid[1]) * u ** 2.1, mid[2] + (rail[2] - mid[2]) * u ** 2.3]))
    return out


def build(material):
    """(the canopy as it is cut, the same far finer), open at the foot; its faces' stations
    and lines are in the integer attributes `station` and `line`."""
    grid = [lines(n) for n in range(LAST + 1)]
    W = SIDES + ACROSS
    out = []
    for levels in (1, 3):
        mesh = quads()
        tag = []
        for n in range(LAST):
            for i in range(W):
                if mesh.add(grid[n][i], grid[n][i + 1], grid[n + 1][i + 1], grid[n + 1][i]):
                    tag.append((n, i))
        ob = mesh_object("canopy", mesh.verts, mesh.faces, [material], smooth=False)
        for k, name in enumerate(("station", "line")):
            ob.data.attributes.new(name, "INT", "FACE").data.foreach_set("value", [t[k] for t in tag for _ in (0, 1)])
        rail = {}
        for n in range(LAST):
            for a, b, w in ((grid[n][SIDES], grid[n + 1][SIDES], .45 if n < ROOF_END else .45 * max(0, 1 - (n - ROOF_END) / 6)),):
                mesh.edge(rail, a, b, w)
        out.append(settle(ob, rail, levels, fold=False))
    out[1].name = "canopy_fine"
    return out


# ---- windows -------------------------------------------------------------------------------
# Drawn as the eye sees them: the screens from above as (x, y), the side windows as (y, z).
SCREEN = rounded([(0, 1.052), (.20, 1.040), (.40, .988), (.56, .905), (.662, .808, .02), (.640, .690), (.585, .540), (.530, .390),
                  (.476, .232), (.447, .152, .03), (.30, .200), (.15, .222), (0, .228)])
HATCH = rounded([(0, -.528), (.20, -.524), (.38, -.514), (.436, -.525, .03), (.462, -.630), (.500, -.790), (.535, -.935), (.562, -1.070, .03),
                 (.470, -1.148), (.36, -1.190), (.20, -1.222), (0, -1.234)])
SIDE = rounded([(.560, .7605, .010), (-.355, .8235, .045), (-.402, .900, .05), (-.392, 1.028, .05), (-.350, 1.0585, .03), (-.10, 1.0700),
                (.045, 1.0530), (.200, .985), (.380, .872)], closed=True)
ROOF_LINE = [("side", [(-.728, .826), (-.660, .905), (-.590, .982), (-.522, 1.058)]), ("top", [(.452, -.495), (.40, -.503), (.20, -.509), (0, -.511)])]
PILLAR = [("side", [(-.548, .815), (-.505, .905), (-.462, .985), (-.420, 1.046), (-.372, 1.078), (-.20, 1.0895), (0, 1.0790), (.12, 1.040), (.30, .940), (.50, .815), (.60, .757)])]


def whole(half):
    return half + [(-x, y) for x, y in reversed(half[1:-1])]


def windows(shape, ref, M):
    """Cuts the windows and the gaps between roof, doors and hatch into the canopy. Returns the
    screens, the side windows, the parts that line the cuts and a copy of the canopy without the gaps."""
    # The rolled edges here are matt: glossy ones, thinner than a pixel, would glitter.
    M = dict(M, paint=M["trim"])
    screens = [inlay(shape, ref, ("top", whole(o)), M["glass"], .0012, name=n) for o, n in ((SCREEN, "screen"), (HATCH, "hatch"))]
    sides, parts = [inlay(shape, ref, ("side", SIDE), M["glass"], .0065, s, "side_window") for s in (1, -1)], []
    # What the lining is made from: open at the windows, whole everywhere else.
    bare = copy_object(shape.ob, "lining")
    drop_slots(bare)
    for s in (1, -1):
        points, normals = shape.wrap(("side", SIDE + SIDE[:1]), s=s, closed=True, step=.05)
        across = frame(points, normals, True)
        parts.append(edge(points, normals, M, inside=side_of(points, across), roll=.005, turn=.012, wall="trim"))
        parts += gap(shape, *shape.wrap(*ROOF_LINE, s=s), M, width=.005)
        parts += gap(shape, *shape.wrap(*PILLAR, s=s), M, width=.004, roll=.003)
    return screens, sides, parts, bare


def foot_ring(ob):
    """The canopy's lower edge as one ring of points, in order."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    ring = outline_of([e for e in bm.edges if e.is_boundary])
    out = [v.co.copy() for v in ring]
    bm.free()
    return out


def outline_of(edges):
    left = dict.fromkeys(edges)
    e = next(iter(left))
    del left[e]
    ring, v = [e.verts[0]], e.verts[1]
    while v != ring[0]:
        ring.append(v)
        e = next(x for x in v.link_edges if x in left)
        del left[e]
        v = e.other_vert(v)
    return ring


def close_foot(ob, material):
    """Closes the canopy below with a skirt and a flat floor, so that it can be cut as a solid."""
    ob.data.materials.append(material)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    ring = outline_of([e for e in bm.edges if e.is_boundary])
    low = [bm.verts.new((v.co.x, v.co.y, .60)) for v in ring]
    faces = [bm.faces.new((ring[i - 1], ring[i], low[i], low[i - 1])) for i in range(len(ring))] + [bm.faces.new(low)]
    for f in faces:
        f.material_index = len(ob.data.materials) - 1
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(ob.data)
    bm.free()


def seal(skin, ring, M):
    """The black moulding along the canopy's foot, and the skin opened to the cabin inside it."""
    ring = ring[::2]
    for _ in range(3):                     # its corners eased, or the moulding would fold there
        ring = [(ring[i - 1] + ring[i] * 2 + ring[(i + 1) % len(ring)]) / 4 for i in range(len(ring))]
    pts = [skin.top(p.x, p.y) for p in ring]
    points, normals = [p for p, _ in pts], [n for _, n in pts]
    across = frame(points, normals, True)
    k = side_of(points, across)
    out = strip(points, normals, [a * k for a in across],
                [(-.013, -.0004, -55, 0), (-.0105, .0035, -35, 0), (-.004, .0062, 0, 0), (.022, .0055, 25, 0)], True, [M["trim"]], "seal")
    inside = [p + a * k * .020 for p, a in zip(points, across)]
    c = prism([(p.x, p.y) for p in inside], (0, 0, .80), (1, 0, 0), (0, 1, 0), (0, 0, 1), .22)
    c.data.materials.append(mat("_slot"))
    skin.cut(c)
    return out
