"""The tail: the lamps behind their smoked cover, the wing between the fenders, the plate, the
valance and the exhausts.

The lamps sit in a real recess the width of the car whose ends climb beside the wing. Nothing of
them lies on the paint: the skin is cut open round them, so a dent moves lamp and skin together.
Places on the tail are (x, z) seen from behind and a depth into the car, `deep`.
"""
import math

from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

from kit.cage import Curve
from kit.common import lathe, loft, mat, mirror_x, prism, rounded_rect, shade, text_mesh, tint
from kit.panels import edge, face_in, face_out, frame, inset, rounded, sheet, side_of, strip, surface

X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)

# The opening for the lamps, right half, from the middle of its foot round to the middle of its top.
OUTER = Curve((.672, .757), (.718, .748), (.772, .720), (.815, .692), (.842, .666), (.857, .638))   # x by z up its slanted end
OPENING = rounded([(0, .676), (.45, .677), (.756, .688, .016), (.748, .718), (.720, .772), (.692, .815), (.666, .842),
                   (.632, .860), (.604, .8645), (.571, .8645, .010), (.569, .7925, .012), (0, .7925)])
BEZEL = .011
# The high stop lamp under the wing's edge.
HIGH = .19


class Tail:
    def __init__(self, skin):
        self.skin = skin

    def deep(self, x, z, d):
        """The point d deep behind the skin at (x, z); out at the corner it goes inwards too."""
        s = 1 if x >= 0 else -1
        p, _ = self.skin.rear(x, z)
        lean = max(0.0, (abs(x) - .55) / .2) ** 1.5 * .6
        return p + Vector((-s * lean, 1, 0)).normalized() * d

    def panel(self, name, x0, x1, z0, z1, d, material, nx=8, nz=1, relief=None):
        """A piece of lens or housing; x0 and x1 may depend on z. relief(u, v) lifts it towards the eye."""
        at = lambda e, z: e(z) if callable(e) else e

        def place(u, v):
            z = z0 + (z1 - z0) * v
            x = at(x0, z) + (at(x1, z) - at(x0, z)) * u
            return self.deep(x, z, d - (relief(u, v) if relief else 0)), None
        us, vs = ([i / n for i in range(n + 1)] for n in (nx, nz))
        ob = sheet(name, place, us, vs, [material])
        shade(ob, 28)
        return ob


def flutes(n, height, along="u"):
    """Relief of n round ribs; the sheet needs 4 n faces across them."""
    def relief(u, v):
        t = (u if along == "u" else v) * n % 1.0
        return height * math.sin(math.pi * t)
    return relief


def cushion(height, power=4):
    """Relief of a block with rolled edges."""
    def relief(u, v):
        return height * (1 - abs(2 * u - 1) ** (power * 2)) ** .5 * (1 - abs(2 * v - 1) ** power) ** .5
    return relief


def bar(T, x0, x1, z, r, d, material, n=14):
    """A rod of light along the band, half sunk."""
    us = [i / n for i in range(n + 1)]
    vs = [math.radians(-100 + 200 * k / 6) for k in range(7)]

    def place(u, a):
        p = T.deep(x0 + (x1 - x0) * u, z + r * math.sin(a), d)
        return p + Vector((0, -r * math.cos(a), 0)), (0, -math.cos(a), math.sin(a))
    return sheet("bar", place, us, vs, [material])


def lamps(T, M):
    """(right-hand parts by group, parts that are whole)"""
    inner = lambda z: OUTER(z) - .016
    right = {
        "tail": [bar(T, .238, .570, .7735, .0065, .013, M["tail"]), bar(T, .238, .570, .6985, .0065, .013, M["tail"]),
                 T.panel("tail_end", .587, inner, .7955, .852, .013, M["tail"], 6, 12, flutes(3, .005, "v"))],
        "brake": [T.panel("brake", a, a + .101, .7105, .7615, .018, M["brake_lamp"], 12, 6,
                          lambda u, v: cushion(.009)(u, v) + flutes(3, .002)(u, v)) for a in (.240, .352, .464)],
        "turn": [T.panel("turn", .587, inner, .688, .7865, .014, M["turn"], 32, 2, flutes(8, .005))],
        "reverse": [T.panel("reverse", .131, .223, .689, .782, .013, M["reverse"], 12, 2, flutes(3, .004))],
        "smoke": [T.panel("red", .122, .575, .680, .788, .026, M["smoke"], 8, 1)],
        "dark": [T.panel("back", .574, lambda z: OUTER(z) - .004, .680, .862, .030, M["trim"], 4, 4)],
    }
    for x, w in ((.118, .008), (.230, .005), (.578, .008)):
        right["dark"].append(post(T, x, w, .678, .789, M))
    right["dark"].append(shelf(T, .584, inner, .791, M))
    middle = T.panel("middle", -.112, .112, .680, .788, .012, M["smoke"], 8, 12, flutes(4, .003, "v"))
    return right, middle


def post(T, x, w, z0, z1, M):
    """A black divider standing between two lenses."""
    secs = [[T.deep(x + a * w / 2, z, d) for a, d in ((-1, .03), (-1, .005), (1, .005), (1, .03))] for z in (z0, z1)]
    return loft("post", secs, [M["trim"]], closed=False, sharp_angle=30)


def shelf(T, x0, x1, z, M):
    secs = [[T.deep(x, z + a * .0028, d) for a, d in ((-1, .03), (-1, .006), (1, .006), (1, .03))]
            for x in (x0, (x0 + x1(z)) / 2, x1(z))]
    return loft("shelf", secs, [M["trim"]], closed=False, flip=True, sharp_angle=30)


def recess(skin, ref, M):
    """Opens the skin for the lamps: the paint's rolled edge, the black bezel in it and the cover."""
    whole = OPENING + [(-x, z) for x, z in reversed(OPENING[1:-1])]
    points, normals = skin.wrap(("rear", whole + whole[:1]), closed=True, step=.075)
    across = frame(points, normals, True)
    hole = prism(whole, (0, -2.4, 0), X, Z, Y, .42)
    hole.data.materials.append(mat("_slot"))
    skin.cut(hole)
    roll = edge(points, normals, M, inside=side_of(points, across), roll=.004, turn=.009, wall="trim")
    s = side_of(points, across)
    ring = strip(points, normals, [a * s for a in across],
                 [(.0044, -.0085, -60, 0), (.0050, -.0014, -45, 0), (.0066, -.0006, 0, 0), (BEZEL - .002, -.0010, 10, 0),
                  (BEZEL, -.0024, 60, 0), (BEZEL + .0004, -.028, 88, 0)], True, [M["trim"]], "bezel")
    # The cover fills the bezel; it lies where the skin would.
    small = inset(whole, BEZEL - .0005)
    cover = surface(skin, ref, prism(small, (0, -2.4, 0), X, Z, Y, .42), M["glass"], .0026, "cover")
    return [roll, ring], cover


# ---- the wing ---------------------------------------------------------------------------
SPAN = .5655
UPPER = Curve((-1.700, .8700), (-1.735, .8825), (-1.80, .8940), (-1.90, .9030), (-2.00, .9080), (-2.06, .9098), (-2.104, .9095))
LOWER = Curve((-1.700, .8690), (-1.735, .8605), (-1.80, .8590), (-1.90, .8625), (-2.00, .8695), (-2.06, .8755), (-2.104, .8800))


def wing(skin, M):
    """A broad blade that bridges the fenders' tops; underneath, its ends run down in a round corner."""
    xs = [0, .12, .24, .35, .44, .50, .527, .545, .556, SPAN]
    xs = [-x for x in reversed(xs[1:])] + xs
    ts = [0, .03, .09, .2, .35, .55, .75, .9, .97, 1]
    # The fender's own top where the wing meets it: the end sections lie flush with it.
    # (its last centimetres round over the lamps, so the line goes on from before them).
    top_at = lambda y: skin.top(SPAN + .008, y)[0].z
    slope = (top_at(-2.05) - top_at(-1.95)) / -.10
    end = {t: (top_at(y) if (y := -1.718 - .398 * t) > -2.05 else top_at(-2.05) + slope * (y + 2.05)) for t in ts}
    secs = []
    for x in xs:
        e = abs(x) / SPAN
        lead, trail = -1.700 - .018 * e ** 2, -2.104 - .012 * e ** 2
        r = .036
        c = max(0.0, (abs(x) - (SPAN - r)) / r)
        sag = r * (1 - math.sqrt(max(0.0, 1 - min(c, .985) ** 2)))
        top, low = [], []
        for t in ts:
            y0 = -1.700 + (-2.104 + 1.700) * t
            y = lead + (trail - lead) * t
            z = UPPER(y0) + (end[t] - UPPER(y0)) * e ** 2.2
            top.append((x, y, z))
            low.append((x, y, min(LOWER(y0) + (z - UPPER(y0)) - sag * min(1, t * 6 + .15), z - .0012)))
        secs.append(top + low[::-1])
    return loft("wing", secs, [M["paint"]], caps=True, sharp_angle=38)


def high_lamp(wing, M):
    """The black strip under the wing's edge and the stop lamp in the middle of it: (strips, lamp)"""
    tree = BVHTree.FromPolygons([v.co for v in wing.data.vertices], [tuple(p.vertices) for p in wing.data.polygons])

    def place(x, k):
        z = max(p.z for p in (tree.find_nearest((x, -2.4, .92))[0], Vector((0, 0, 0)))) - .011 - .0165 * k
        p, *_ = tree.ray_cast(Vector((x, -2.4, z)), Vector((0, 1, 0)))
        return p + Vector((0, -.0013, 0)), (0, -1, -.35)
    n = 12
    lamp = sheet("high_stop", place, [-HIGH + 2 * HIGH * i / n for i in range(n + 1)], [0, 1], [M["brake_lamp"]])
    strips = [sheet("high_strip", place, [s * (HIGH + .001 + (SPAN - .020 - HIGH) * i / 6) for i in range(7)], [0, 1], [M["trim"]])
              for s in (1, -1)]
    return strips, lamp


# ---- bumper, plate, valance, exhausts ------------------------------------------------------
NOTCH = .192
SKIRT = rounded([(.652, .240), (.612, .392, .03), (.570, .4115, .02), (NOTCH + .004, .4125, .010), (NOTCH, .5235, .028), (0, .5235)])


def lower(skin, M):
    """Cuts the bumper away over the valance and round the plate; its edge, whole."""
    whole = SKIRT + [(-x, z) for x, z in reversed(SKIRT[:-1])]
    points, normals = skin.wrap(("rear", whole), step=.045)
    c = prism(whole, (0, -2.1, 0), X, Z, Y, .43)
    c.data.materials.append(mat("_slot"))
    skin.cut(c)
    across = frame(points, normals, False)
    s = 1 if (Vector((0, -2.2, .3)) - points[len(points) // 2]).dot(across[len(points) // 2]) > 0 else -1
    out = [edge(points, normals, M, closed=False, inside=s, roll=.006, turn=.030)]
    # The hollow behind the plate, in the body's colour: back, roof and cheeks in one.
    rim = rounded([(-NOTCH + .0055, .380), (-NOTCH + .0055, .5178, .024), (NOTCH - .0055, .5178, .024), (NOTCH - .0055, .380)])
    front = [Vector((x, skin.rear(x, min(z, .515))[0].y + .010, z)) for x, z in rim]
    back = [Vector((x * .97, -2.180, z - .006)) for x, z in rim]
    walls = loft("notch", [front, back], [M["paint"]], closed=False, sharp_angle=40)
    face_in(walls, Vector((0, -2.2, .43)))
    floor = sheet("notch_back", lambda x, z: ((x, -2.180, z), (0, -1, 0)), [-NOTCH, NOTCH], [.375, .516], [M["paint"]])
    return out + [walls, floor]


def valance(M):
    """The black panel under the bumper: one smooth skin with a crease along it, whose foot turns
    forward under the car and whose ends go up behind the bumper's corners; three slits beside the plate."""
    xs = [-.70, -.64, -.56, -.44, -.30, -.15, 0, .15, .30, .44, .56, .64, .70]
    # From behind the bumper's edge down over the crease and under: (y, z).
    prof = [(-2.128, .440), (-2.150, .345), (-2.156, .292), (-2.150, .284), (-2.128, .250), (-2.060, .232), (-1.900, .236)]
    secs = []
    for x in xs:
        k = max(0, abs(x) - .50) / .20
        secs.append([(x, y + .05 * (x / .5) ** 2 + .15 * k ** 2, z + (.44 - z) * .42 * k ** 1.5) for y, z in prof])
    out = [loft("valance", secs, [M["trim"]], closed=False, sharp_angle=24)]
    face_out(out[0], Vector((0, -1.2, .42)))
    for sx in (1, -1):
        for z in (.318, .342, .366):
            line = [Vector((sx * x, -2.1300 - (.44 - z) * .23 + .05 * (x / .5) ** 2 - .0025, z)) for x in (.18, .25, .32, .39)]
            out.append(tint(loft("slit", [[p + Vector((0, 0, .0045)), p - Vector((0, 0, .0045))] for p in line], [M["trim"]], closed=False), .1))
            face_out(out[-1], Vector((0, -1.2, .35)))
    return out


def exhausts(M):
    """A polished oval tip each side, rolled at its mouth, dark inside."""
    prof = [(.0335, -1.99), (.0350, -2.200), (.0360, -2.213), (.0350, -2.219), (.0315, -2.2195), (.0288, -2.214), (.0280, -2.197), (.0280, -2.12)]
    tip = lathe("exhaust", prof, 26, [M["tip"]], axis="Y", sharp_angle=60, tints=[1, 1, 1, 1, .9, .4, .12, .05])
    core = lathe("exhaust_in", [(0, -2.135), (.0284, -2.135)], 26, [M["trim"]], axis="Y")
    out = []
    for o in (tip, core):
        # Facing back along y, lathe's outside must look out.
        o.data.transform(Matrix.Translation((.545, 0, .302)) @ Matrix.Diagonal((1.78, 1, 1.18, 1)))
        out += [o, mirror_x(o, o.name + "_l")]
    return out


def plate(M, text="7ARV391"):
    """A white plate in a dark frame with dark blue letters: (parts)"""
    n = Vector((0, -1, .10)).normalized()
    u, v = Vector((1, 0, 0)), Vector((0, .10, 1)).normalized()
    c = Vector((0, -2.203, .437))
    frame = prism(rounded_rect(.318, .166, .010, 2), c, u, v, n, .004, "plate_frame", [M["trim"]])
    face = prism(rounded_rect(.302, .150, .008, 2), c + n * .0035, u, v, n, .0014, "plate", [M["plate"]])
    letters = text_mesh("letters", text, .1, [M["plate"]], bold=.003)
    wide, high = (max(v.co[i] for v in letters.data.vertices) - min(v.co[i] for v in letters.data.vertices) for i in (0, 2))
    letters.data.transform(Matrix.Translation(c + n * .0056 - v * .004) @ Matrix((u, -n, v)).transposed().to_4x4()
                           @ Matrix.Diagonal((.262 / wide, 1, .074 / high, 1)))
    tint(letters, .06)
    return [frame, face, letters]


def build(skin, ref, M):
    """(wing, cover of the lamps, lamp parts by group for the right and the left, parts that join the
    body, what stands dark or unlit in the lamps)"""
    T = Tail(skin)
    right, middle = lamps(T, M)
    left = {k: [mirror_x(o, o.name + "_l") for o in v] for k, v in right.items()}
    rim, cover = recess(skin, ref, M)
    blade = wing(skin, M)
    strips, high = high_lamp(blade, M)
    right["brake"].append(high)
    body = rim + strips + lower(skin, M) + valance(M) + exhausts(M) + plate(M)
    units = [middle]
    for side in (right, left):
        units += side.pop("dark") + side.pop("smoke") + side.pop("reverse")
    return blade, cover, right, left, body, units
