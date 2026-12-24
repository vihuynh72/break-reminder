"""The skin cut into panels: where the gaps run and what opens in it.

Lines are drawn as the eye would see them: `side` as (y, z), `top` as (x, y), `rear` and `front`
as (x, z), `nose` as (bearing, z) round the turn of the nose. All are the right half; the left is
its mirror image.
"""
import math

import bmesh
from mathutils import Vector

import canopy
from kit.cage import Curve
from kit.common import circle, loft, mat, prism
from kit.panels import edge, face_in, frame, gap, inlay, rounded, sheet, side_of
from skin import ARCHES

X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)

DOOR = rounded([(.742, .737), (.768, .694, .05), (.802, .620, .08), (.842, .515, .10), (.850, .360), (.853, .212, .022),
                (-.10, .206), (-.30, .222, .12), (-.405, .300, .06), (-.470, .385, .06), (-.545, .540, .10), (-.578, .655, .06),
                (-.582, .735, .05), (-.556, .797)])
DOOR_END = [(.742, -.553), (.700, -.546)]          # seen from above, on to under the canopy's moulding
SILL_REAR = [(-.420, .303), (-.66, .309), (-.914, .314)]
SILL_FRONT = [(.862, .214), (.937, .217)]
LID = rounded([(.704, 1.499, .012), (.436, 1.480, .045), (.436, 1.815, .030), (.668, 1.782, .035), (.690, 1.640, .10)], closed=True)
HOOD_SIDE = [(.712, .800), (.717, .96), (.722, 1.13), (.719, 1.25), (.713, 1.37), (.7045, 1.4955)]
HOOD_FRONT = [(.4325, 1.7955), (.37, 1.805), (.29, 1.812), (.15, 1.815), (0, 1.816)]
FENDER = [("top", [(.673, 1.7745), (.700, 1.7700)]),
          ("nose", [(25.9, .549), (25.9, .528), (25.4, .496), (23.6, .438), (22.4, .378), (22.0, .341)])]
VALANCE = [("side", [(1.598, .335), (1.68, .335)]), ("nose", [(21, .335), (26, .330), (31, .324), (35.4, .318)])]
CHIN_JOINT = [(.462, .316), (.378, .318)]
BUMPER = [("side", rounded([(-2.074, .680), (-2.040, .672, .02), (-2.026, .610, .04), (-2.012, .470, .1), (-1.998, .394)]))]
SKIRT = [("side", [(-1.618, .366), (-1.75, .367), (-1.90, .376), (-2.04, .392)]), ("rear", [(.780, .398), (.72, .400), (.618, .406)])]
# The deck lid's line runs down the fold beside the fender, where the fold's start would catch the
# light, and ends under the wing.
DECK_X = Curve((-1.112, .604), (-1.33, .598), (-1.54, .575), (-1.70, .544), (-1.78, .535))
DECK = [(DECK_X(y / 1000), y / 1000) for y in range(-1112, -1780, -37)]
FUEL = rounded([(-.778, .784, .025), (-.965, .786, .03), (-.985, .684, .03), (-.800, .682, .03)], closed=True)


ROLLED = .0065                # the arches' rolled edge


def wells(M):
    """One drum per wheel, from the wheel's inner side outwards."""
    out = []
    for (y, z), r in ARCHES:
        for s in (1, -1):
            c = prism(circle(r + ROLLED, 60), (s * .87, y, z), Y, Z, X, .30)
            c.data.materials.append(M["trim"])
            out.append(c)
    return out


def arch(skin, i, s, M):
    """The rolled lip of an arch, from the foot of one side over to the other."""
    (cy, cz), r = ARCHES[i]
    r += ROLLED
    low = [(.150, .190), (.170, .262)][i]            # z where it ends, behind the wheel and ahead of it
    a0, a1 = math.asin((low[0] - cz) / r), math.pi - math.asin((low[1] - cz) / r)
    n = 46
    arc = [(cy + r * math.cos(a0 + (a1 - a0) * k / n), cz + r * math.sin(a0 + (a1 - a0) * k / n)) for k in range(n + 1)]
    points, normals = skin.wrap(("side", arc), s=s, step=1)
    return edge(points, normals, M, closed=False, inside=s, roll=ROLLED, turn=.026, wall="paint")


# The scoop behind each door: its opening, and where the ramp in it ends and the dark begins.
SCOOP = rounded([(-.605, .626, .02), (-.755, .622, .035), (-.762, .500), (-.722, .392, .035), (-.545, .381, .02)], closed=True)
RAMP = .062                   # how deep the ramp lies at the opening's rear edge


def scoop(skin, M):
    """A ramp from the door's edge down to a tall mouth under the fender's lip, with a blade in it."""
    out = []
    for s in (1, -1):
        points, normals = skin.wrap(("side", SCOOP + SCOOP[:1]), s=s, closed=True, step=.03)
        across = frame(points, normals, True)
        k = side_of(points, across)
        c = prism(SCOOP, (s * .9, 0, 0), Y, Z, X, .25)
        c.data.materials.append(mat("_slot"))
        skin.cut(c)
        out.append(edge(points, normals, M, inside=k, roll=.007, turn=.012))
        rim = [p + a * k * .0068 - n * .011 for p, a, n in zip(points, across, normals)]
        x0 = .858

        def floor(y, z):
            """The ramp: flush at the door, deepest at the mouth."""
            t = min(max((-.560 - y) / .150, 0.0), 1.0)
            return Vector((s * (x0 - .012 - RAMP * t * t * (3 - 2 * t)), y, z))
        # Walls from the rim down to the ramp, open where the mouth is.
        low = [floor(p.y, p.z) for p in rim]
        walls = loft("scoop_wall", [rim, low], [M["paint"]], sharp_angle=40)
        face_in(walls, Vector((s * .87, -.67, .50)))
        ys = [-.540, -.575, -.605, -.635, -.665, -.690]
        zs = [.375, .43, .50, .57, .632]
        ramp = sheet("ramp", lambda y, z: (floor(y, z), None), ys, zs, [M["paint"]])
        face_out(ramp, s)
        # The mouth: a dark duct that runs back under the lip.
        a = [Vector((s * x, y, z)) for x, y in ((.790, -.690), (.700, -.760), (.700, -.90)) for z in (.386, .626)]
        inner = sheet("duct", lambda i, j: (a[int(i) * 2 + int(j)], None), [0, 1, 2], [0, 1], [M["trim"]])
        face_out(inner, s)
        roof = [sheet("duct_end", lambda x, y, z=z: ((s * x, y, z), (0, 0, 1 if z < .5 else -1)), [.70, .85], [-.90, -.688], [M["trim"]]) for z in (.387, .625)]
        # The blade: upright, body-coloured, half way into the mouth.
        for y, d in ((-.700, .030),):
            blade = loft("blade", [[(s * (x0 - d + b), y + a - .10 * abs(z - .52), z) for a, b in ((.030, -.004), (.004, .0045), (-.040, .001), (.004, -.006))]
                                   for z in (.388, .45, .52, .58, .622)], [M["trim"]], caps=True, sharp_angle=30)
            out.append(blade)
        out += [walls, ramp, inner] + roof
    return out


def face_out(ob, s):
    """Turns every face away from the car's middle, on side s."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.reverse_faces(bm, faces=[f for f in bm.faces if f.normal.x * s < 0])
    bm.to_mesh(ob.data)
    bm.free()


def drop_floor(ob):
    """Takes the skin's own underside away: trim.floor lies there."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.normal.z < -.85 and f.calc_center_median().z < .30], context="FACES")
    bm.to_mesh(ob.data)
    bm.free()


def vent(skin, ref, M):
    """The black grille between the hatch's foot, whose moulding hides its front edge, and the deck."""
    half = [(p[0], p[1] + .012) for p in canopy.lines(canopy.LAST)[canopy.SIDES + 1:]]
    front = [(-x, y) for x, y in half[:-1]] + half[::-1]
    back = [(x * .97, y - .090 + .17 * x * x) for x, y in front]
    out = [inlay(skin, ref, ("top", front + back[::-1]), M["trim"], .004, name="vent")]
    for k in (.52, .76):
        secs = []
        for (x, a), (_, b) in zip(front, back):
            q, n = skin.top(x * .98, a + (b - a) * k)
            secs.append([q + Vector((0, a, 0)) + n * h for a, h in ((-.004, -.005), (-.0025, -.0005), (.0025, -.0005), (.004, -.005))])
        out.append(loft("rib", secs, [M["trim"]], closed=False, sharp_angle=30))
    return out


def panels(skin, M):
    """Every gap, on both sides; the strips that line them."""
    out = []
    for s in (1, -1):
        for runs, closed in (((("side", DOOR), ("top", DOOR_END)), False), ((("side", SILL_REAR),), False), ((("side", SILL_FRONT),), False),
                             ((("top", HOOD_SIDE),), False), ((("top", DECK),), False), ((("top", HOOD_FRONT),), False),
                             (FENDER, False), (VALANCE, False), ((("front", CHIN_JOINT),), False), (BUMPER, False), (SKIRT, False)):
            out += gap(skin, *skin.wrap(*runs, s=s, closed=closed), M, closed=closed)
    out += gap(skin, *skin.wrap(("side", FUEL), s=-1, closed=True), M, closed=True, width=.005)
    return out
