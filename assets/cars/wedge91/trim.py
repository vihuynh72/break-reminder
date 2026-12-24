"""What is fixed to the body: mirrors, wipers, door handles, markers, washers and the floor."""
import math

from mathutils import Matrix, Vector

from kit.common import lathe, loft, mirror_x, rounded_rect
from kit.mirrors import aim, arm, quad
from layout import EYE
from kit.panels import sheet
from skin import BOTTOM_Z

X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
MIRROR = Vector((.935, .452, .822))
GLASS = (.158, .090)                       # a door mirror's glass


def shell(c, n, u, v, M, s):
    """A door mirror's housing: an egg cut off flat behind, its underside drawn down to a foot on
    the door's corner."""
    w, h = GLASS[0] / 2 + .009, GLASS[1] / 2 + .009
    f = -n
    rings = []
    for d, k, inward in ((-.006, .90, 0), (-.0075, .955, 0), (-.004, 1.0, 0), (.012, 1.012, .001), (.032, .985, .004), (.053, .90, .010),
                         (.071, .755, .017), (.084, .55, .024), (.092, .30, .030), (.0945, .03, .033)):
        ring = []
        for i in range(20):
            a = 2 * math.pi * i / 20
            ca, sa = math.cos(a), math.sin(a)
            x = w * k * math.copysign(abs(ca) ** .72, ca)
            z = h * k * math.copysign(abs(sa) ** .78, sa)
            ring.append(c + f * d + u * (x - s * inward) + v * (z - .010 * d / .09))
        rings.append(ring)
    pod = loft("mirror", rings, [M["paint"]], sharp_angle=60)
    # The foot, from inside the shell down to the corner of the window.
    a, b = c + f * .040 - u * (s * .030) - v * .018, Vector((s * .757, .575, .752))
    secs = []
    for t, (rx, rz) in ((0, (.042, .030)), (.25, (.040, .025)), (.55, (.037, .020)), (.85, (.041, .018)), (1, (.050, .017))):
        p = a.lerp(b, t) - Vector((0, 0, .016 * math.sin(math.pi * t)))
        secs.append([p + Vector((0, 1, 0)) * rx * math.cos(2 * math.pi * i / 14) + Vector((s * .45, 0, .9)).normalized() * rz * math.sin(2 * math.pi * i / 14)
                     for i in range(14)])
    return [pod, loft("mirror_foot", secs, [M["paint"]], sharp_angle=60)]


def mirrors(M):
    """(housings for the body, housing for the cabin); the mirrors' glass are nodes of their own."""
    outside, inside = [], []
    for side, s in (("left", -1), ("right", 1)):
        c = Vector((s * MIRROR.x, MIRROR.y, MIRROR.z))
        n, u, v = aim(EYE, c, (s * .08, -1, -.03))
        quad("mirror_" + side, c + n * .001, n, u, v, *GLASS, M["mirror"])
        outside += shell(c, n, u, v, M, s)
    # Hung from the header, high enough to leave the view ahead clear.
    c = Vector((0, .262, 1.018))
    n, u, v = aim(EYE, c, (0, -1, -.02))
    quad("mirror_center", c + n * .001, n, u, v, .22, .062, M["mirror"])
    rings = [[c - n * d + u * a * k + v * b * k for a, b in rounded_rect(.236, .076, .024, 4)]
             for d, k in ((-.0015, .955), (-.004, .975), (-.002, 1.0), (.012, 1.0), (.024, .90), (.031, .70), (.033, .35))]
    inside.append(loft("rear_view", rings, [M["plastic"]], caps=True, sharp_angle=50))
    inside.append(arm(c + v * .026 - n * .018, (0, .236, 1.116), .018, .012, M["plastic"]))
    return outside, inside


def wipers(skin, M):
    """Two arms with their blades, parked along the foot of the windscreen."""
    out = []
    for x0, x1 in ((.02, -.50), (.60, .10)):
        for k, (w, h, lift) in enumerate(((.013, .007, .011), (.006, .011, .008))):
            pts = []
            for i in range(7):
                t = i / 6 if k == 0 else .22 + .82 * i / 6
                x = x0 + (x1 - x0) * t
                y = 1.092 - .30 * abs(x) ** 2.1 - .010 - .030 * t
                pts.append(Vector((x, y, skin.top(x, y)[0].z + lift + .010 * math.sin(math.pi * min(t, 1)) * (k == 0))))
            secs = [[p + Vector((0, a, b)) for a, b in ((-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2))] for p in pts]
            out.append(loft("wiper", secs, [M["trim"]], caps=True, sharp_angle=30))
        hub = lathe("wiper_hub", [(0, .015), (.011, .014), (.014, .007), (.015, -.004)][::-1], 12, [M["trim"]], axis="Z")
        y = 1.092 - .30 * abs(x0) ** 2.1 - .010
        hub.data.transform(Matrix.Translation((x0, y, skin.top(x0, y)[0].z)))
        out.append(hub)
    return out


def handles(shape, skin, M):
    """The upright handle in the window's rear corner, and a lock under it."""
    out = []
    for s in (1, -1):
        secs = []
        for y, z, w, d in ((-.434, .838, .020, .001), (-.434, .842, .024, .008), (-.430, .870, .024, .012), (-.423, .900, .022, .010), (-.417, .925, .018, .001)):
            p, n = shape.side(y, z)
            p, n = p * Vector((s, 1, 1)), n * Vector((s, 1, 1))
            t = Vector((0, 1, .1)).normalized()
            secs.append([p + n * h + t * a * w / 2 for a, h in ((-1, -.002), (-1, d * .7), (-.6, d), (.6, d), (1, d * .7), (1, -.002))])
        out.append(loft("handle", secs, [M["trim"]], caps=True, sharp_angle=35))
        p, n = skin.side(-.445, .735)
        lock = lathe("lock", [(.0115, -.002), (.0115, .0012), (.0095, .0022), (.0040, .0014), (0, .0014)], 14, [M["tip"]], axis="Z")
        lock.data.transform(Matrix.Translation(p * Vector((s, 1, 1))) @ (n * Vector((s, 1, 1))).to_track_quat("Z", "Y").to_matrix().to_4x4())
        out.append(lock)
    return out


def markers(skin, M):
    """Side lamps set in the bumpers' flanks: amber ahead of the front wheel, red behind the rear one.
    (amber right, red right, their black frames)"""
    out = []
    for y, z, w, h, m in ((1.700, .425, .085, .030, "turn"), (-1.850, .556, .120, .036, "tail")):
        got = {}
        for name, grow, d in (("lens", 0, .0035), ("frame", .005, .0012)):
            def place(a, b):
                p, n = skin.side(y + a * (w / 2 + grow), z + b * (h / 2 + grow))
                k = 0 if max(abs(a), abs(b)) == 1 else 1
                return p + n * (d * k - .001 * (1 - k)), n
            g = [-1, -.93, -.5, 0, .5, .93, 1]
            got[name] = sheet(name, place, g, [-1, -.82, 0, .82, 1], [M[m] if name == "lens" else M["trim"]])
        out.append(got)
    amber, red = out[0]["lens"], out[1]["lens"]
    frames = [o["frame"] for o in out]
    return amber, red, frames + [mirror_x(f, f.name + "_l") for f in frames]


def washers(skin, M):
    """The two jets on the hood."""
    out = []
    for x in (-.19, .19):
        p, n = skin.top(x, 1.025)
        o = lathe("washer", [(.010, -.002), (.009, .003), (.005, .0065), (0, .0072)], 10, [M["trim"]], axis="Z")
        o.data.transform(Matrix.Translation(p) @ n.to_track_quat("Z", "Y").to_matrix().to_4x4() @ Matrix.Diagonal((.8, 1.5, 1, 1)))
        out.append(o)
    return out


def floor(M):
    """A tray under the car between the wheels, a little above the skin's own lower edge all the way."""
    # How far out the nose is, a little inside its own turn.
    nose = lambda y: .785 * (1 - max(0, (y - 1.42) / .645) ** 2.5) ** .4 - .015
    at = lambda x, y: ((x, y, BOTTOM_Z(y) + .006), (0, 0, -1))
    out = [sheet("floor", lambda k, y: at(k * min(.57, nose(y)), y), (-1, 1), (-1.92, -1.65, -1.27, -.9, .9, 1.42, 1.80, 1.90, 1.98), [M["trim"]])]
    for s in (1, -1):
        out.append(sheet("floor", lambda k, y: at(s * (.57 + .23 * k), y), (0, 1), (-.90, .925), [M["trim"]]))
        out.append(sheet("floor", lambda k, y: at(s * (.57 + (min(.76, nose(y)) - .57) * k), y), (0, 1), (1.60, 1.70, 1.80, 1.88), [M["trim"]]))
    return out
