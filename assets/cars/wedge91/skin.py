"""The body's skin before anything is cut from it: one closed quad cage, smoothed by
Catmull-Clark subdivision, so that a reflection runs unbroken from nose to tail.

The cage is a box with rounded corners. ROWS rings of points run round the car like water
lines: along the side, round the corner of the nose to its middle, and round the corner of
the tail to its middle. The top row of the ring is also the edge of the top, a grid of
COLUMNS lines along the car over hood, cabin and deck. The bottom row is the edge of the
floor. Rows and columns lie where the car has its lines: the shoulder, the crease under it,
the ridge over the sill, the edge of the bumper, the hood's crease and the step down to the
deck. Every line along the car is a smooth curve through a few keys.

The left half is the mirror image. Blender axes: x right, y forward, z up.
"""
import math

import numpy as np

from kit.cage import Curve, ease, quads, settle
from kit.common import mesh_object


# ---- the side, by its lines from end to end: y -> x or z --------------------------------
BELT_X = Curve((1.42, .757), (1.236, .765), (1.0, .770), (.76, .766), (.2, .752), (-.26, .737), (-.55, .722),
               (-.73, .706), (-1.0, .705), (-1.27, .715), (-1.6, .705), (-1.85, .685), (-2.05, .662), (-2.2, .645))
BELT_Z = Curve((1.42, .700), (1.236, .722), (1.0, .731), (.76, .733), (.2, .762), (-.26, .794), (-.55, .811),
               (-.73, .822), (-1.0, .831), (-1.27, .837), (-1.50, .841), (-1.70, .855), (-1.88, .871), (-2.05, .880), (-2.2, .885))
SHOULDER_X = Curve((1.42, .884), (1.236, .885), (.95, .876), (.5, .871), (0, .868), (-.5, .867), (-.8, .874),
                   (-1.05, .888), (-1.27, .893), (-1.5, .878), (-1.75, .840), (-1.95, .806), (-2.1, .784), (-2.2, .772))
SHOULDER_Z = Curve((1.42, .52), (1.236, .600), (.95, .640), (.5, .655), (0, .668), (-.5, .680), (-.8, .682),
                   (-1.1, .670), (-1.27, .660), (-1.6, .668), (-1.9, .682), (-2.2, .684))
CREASE_Z = Curve((1.42, .47), (1.236, .555), (.95, .588), (.5, .605), (0, .622), (-.5, .637), (-.8, .637),
                 (-1.1, .605), (-1.27, .585), (-1.6, .580), (-2.2, .588))
CREASE = Curve((1.3, 0), (1.05, .001), (.85, .010), (.5, .014), (-.5, .014), (-.78, .012), (-1.0, .003), (-1.27, 0),
               (-1.6, 0), (-1.8, -.002), (-1.93, -.010), (-2.03, -.022), (-2.12, -.030), (-2.2, -.034))
# How far over the crease the shoulder starts.
STEP = Curve((1.0, .024), (-.9, .024), (-1.5, .030), (-1.95, .042), (-2.2, .046))
DOOR_X = Curve((1.42, .880), (1.2, .880), (.85, .858), (.4, .852), (-.4, .850), (-.8, .862), (-1.1, .884),
               (-1.27, .890), (-1.5, .877), (-1.75, .846), (-1.95, .831), (-2.1, .828), (-2.2, .826))
RIDGE_X = Curve((1.42, .872), (1.2, .874), (.85, .866), (.4, .864), (-.4, .862), (-.8, .868), (-1.1, .880),
                (-1.27, .884), (-1.5, .868), (-1.75, .834), (-1.95, .820), (-2.1, .816), (-2.2, .814))
RIDGE_Z = Curve((1.42, .345), (1.2, .355), (.8, .366), (.2, .374), (-.45, .379), (-.7, .388), (-1.0, .376), (-1.27, .364),
                (-1.6, .362), (-1.9, .380), (-2.2, .385))
TUCK = Curve((1.42, .012), (.85, .016), (.4, .018), (-.8, .016), (-1.27, .012), (-1.6, .014), (-2.1, .02))
SILL_X = Curve((1.42, .850), (.95, .846), (.4, .845), (-.4, .845), (-.9, .850), (-1.27, .848), (-1.6, .800), (-1.9, .745), (-2.2, .715))
# How full the shoulder is between its widest point and the belt: 1 an oval, 2 a flat.
FULL = Curve((1.42, 1.0), (1.0, 1.1), (.5, 1.3), (-.5, 1.3), (-.9, 1.2), (-1.27, 1.1), (-1.7, 1.25), (-2.2, 1.4))
BOTTOM_Z = Curve((1.42, .125), (.9, .130), (-.9, .135), (-1.27, .16), (-1.65, .235), (-2.1, .285))

ROWS = 14
FLOOR_ROW, RIDGE_ROW, CREASE_ROW, BELT_ROW = 0, 4, 8, 13


def side(y):
    """The ROWS points (x, z) of the side at y, bottom to belt."""
    bx, bz, wx, wz = BELT_X(y), BELT_Z(y), SHOULDER_X(y), SHOULDER_Z(y)
    cz, dc, dx, rx, rz = CREASE_Z(y), CREASE(y), DOOR_X(y), RIDGE_X(y), RIDGE_Z(y)
    sx, lo = SILL_X(y), BOTTOM_Z(y)
    under = lo + .55 * (rz - .045 - lo)
    out = [(sx - .045, lo), (sx, lo + .035), (sx + .003, under), (rx - TUCK(y), rz - .035), (rx, rz)]
    # The door between the ridge and the crease, a little hollow.
    for t, x in ((.24, .55), (.55, 1.0), (.84, .75)):
        out.append((rx + (dx - rx) * x if t < .5 else dx + (wx - dc - dx) * (t - .55) / .45, rz + (cz - rz) * t))
    out += [(wx - dc, cz), (wx - .10 * dc, cz + STEP(y))]
    # The shoulder: a quarter of an oval from the widest point up and in to the belt.
    a, b = wx - bx, bz - wz
    for t in (0.0, .34, .66, 1.0):
        s = t * math.pi / 2
        out.append((bx + a * math.cos(s) ** FULL(y), wz + b * math.sin(s) ** FULL(y)))
    return out


# ---- the ends ---------------------------------------------------------------------------
# From Y_NOSE forward and Y_TAIL back each row turns in to the middle on a superellipse in
# plan: (its tip's y, its power, then its heights: ahead of the arch, at the corner, in the middle).
Y_NOSE, Y_TAIL = 1.42, -1.66
NOSE = [(2.065, 2.5, .115, .112, .112), (2.110, 2.45, .150, .134, .134), (2.150, 2.4, .205, .168, .168),
        (2.168, 2.35, .250, .205, .200), (2.176, 2.3, .285, .250, .245), (2.178, 2.3, .320, .300, .290),
        (2.178, 2.3, .350, .335, .325), (2.178, 2.3, .385, .368, .355), (2.176, 2.3, .422, .402, .380),
        (2.170, 2.3, .466, .427, .400), (2.156, 2.38, .515, .452, .420), (2.134, 2.5, .562, .482, .438),
        (2.106, 2.75, .602, .514, .456), (2.072, 3.05, .634, .546, .474)]
TAIL = [(-2.085, 4.0, .275, .235), (-2.13, 4.5, .300, .260), (-2.175, 5.0, .335, .30),
        (-2.210, 6.0, .366, .345), (-2.226, 7.0, .390, .385), (-2.234, 7.0, .440, .44),
        (-2.236, 7.0, .490, .49), (-2.234, 7.0, .540, .535), (-2.216, 7.0, .588, .572),
        (-2.176, 7.5, .632, .612), (-2.150, 9.0, .684, .680), (-2.146, 10.0, .735, .720),
        (-2.140, 10.0, .802, .762), (-2.122, 9.0, .894, .800)]
# The ring's stations round each turn, as bearings from its centre: from the middle (90) to the
# corner, where the top's own corner is, and on to the side (0).
NOSE_MIDDLE = [90, 73.6, 61, 53.5, 45.5, 36.5, 28]
NOSE_CORNER = [22, 16.5, 11.5, 7, 3]
TAIL_MIDDLE = [90, 66.6, 50.6, 41, 39, 37, 34.5]
TAIL_CORNER = [31.5, 28, 23, 16.5, 9, 3]
COLUMNS = 7


def _turn(row, bearing, nose):
    """A row's point at a bearing round the nose or the tail."""
    y0, ends = (Y_NOSE, NOSE) if nose else (Y_TAIL, TAIL)
    yt, p, *heights = ends[row]
    c, s = (0.0, 1.0) if bearing == 90 else (math.cos(math.radians(bearing)), math.sin(math.radians(bearing)))
    y, b = y0, abs(yt - y0)
    for _ in range(8):
        # The side's own taper goes on into the turn at the tail.
        x0, z0 = side(y0 if nose else y)[row]
        r = ((c / x0) ** p + (s / b) ** p) ** (-1 / p)
        y = y0 + math.copysign(r * s, yt - y0)
    if nose:
        z_arch, z_corner, z_mid = heights
        lift = z_corner - z_mid
        z = Curve((0, z0), (11.5, z_arch), (28, z_corner), (45, z_mid + .42 * lift), (66, z_mid + .07 * lift),
                  (90, z_mid), (114, z_mid + .07 * lift))(bearing)
    else:
        # The side's height holds round to the corner; from there it goes over to the end's own.
        z_corner, z_mid = heights
        k = ease((bearing - 9) / 24)
        # The top row steps down from the fender to the deck where the wing's end stands.
        far = ease((r * c - .5455) / .0125) if row == BELT_ROW else min((r * c / .74) ** 4, 1.0)
        z = z0 * (1 - k) + (z_mid + (z_corner - z_mid) * far) * k
    return r * c, y, z


# ---- the top: columns from the middle (0) out to the belt (COLUMNS - 1) -------------------
# Each is (x by y, z by y); the last is the ring's top row.
TOP = [
    (Curve((0, 0)),
     Curve((2.07, .474), (1.96, .528), (1.86, .573), (1.69, .622), (1.53, .665), (1.25, .720), (1.09, .752), (.8, .77),
           (-.9, .86), (-1.23, .872), (-1.41, .861), (-1.7, .838), (-1.95, .812), (-2.12, .800))),
    (Curve((2.06, .19), (1.86, .19), (1.07, .24), (-1.0, .22), (-2.12, .20)),
     Curve((2.07, .474), (1.96, .5275), (1.86, .572), (1.69, .621), (1.53, .664), (1.25, .719), (1.09, .751), (.8, .767),
           (-.9, .857), (-1.23, .869), (-1.41, .858), (-1.7, .836), (-1.95, .811), (-2.12, .800))),
    (Curve((2.05, .35), (1.86, .370), (1.5, .403), (1.07, .458), (.8, .48), (-1.0, .40), (-2.12, .38)),
     Curve((2.06, .475), (1.95, .525), (1.86, .566), (1.69, .616), (1.53, .658), (1.25, .713), (1.09, .744), (.8, .757),
           (-.9, .848), (-1.23, .860), (-1.41, .851), (-1.7, .832), (-1.95, .810), (-2.12, .800))),
    (Curve((2.03, .445), (1.86, .448), (1.5, .455), (1.07, .53), (.8, .55), (-1.0, .52), (-1.5, .53), (-1.85, .543), (-2.12, .545)),
     Curve((2.04, .479), (1.95, .521), (1.86, .562), (1.69, .617), (1.53, .665), (1.25, .717), (1.09, .738), (.8, .745),
           (-.9, .838), (-1.23, .849), (-1.5, .840), (-1.7, .829), (-1.95, .810), (-2.12, .800))),
    (Curve((1.98, .555), (1.86, .558), (1.5, .57), (1.07, .61), (.8, .62), (-1.0, .575), (-1.5, .575), (-1.85, .561), (-2.12, .559)),
     Curve((1.99, .491), (1.92, .526), (1.86, .555), (1.69, .620), (1.53, .674), (1.25, .729), (1.07, .741), (.8, .742),
           (-.9, .835), (-1.23, .846), (-1.45, .847), (-1.60, .850), (-1.70, .861), (-1.80, .878), (-1.90, .888), (-2.12, .896))),
    (Curve((1.90, .655), (1.75, .668), (1.5, .685), (1.07, .695), (.8, .70), (-1.0, .645), (-1.5, .65), (-1.8, .635), (-2.12, .605)),
     Curve((1.90, .516), (1.80, .562), (1.69, .608), (1.53, .668), (1.25, .734), (1.07, .741), (.8, .742), (-.9, .833), (-1.23, .848),
           (-1.45, .851), (-1.65, .865), (-1.82, .880), (-1.97, .890), (-2.12, .894))),
]


def stations():
    """The ring's stations from the middle of the nose to the middle of the tail."""
    out = [("nose", a) for a in NOSE_MIDDLE + NOSE_CORNER]
    ys = [Y_NOSE - i * (Y_NOSE - Y_TAIL) / 31 for i in range(32)]
    out += [("side", y) for y in ys]
    return out + [("tail", a) for a in reversed(TAIL_MIDDLE + TAIL_CORNER)]


def ring_point(row, zone, s):
    if zone == "side":
        x, z = side(s)[row]
        return x, s, z
    return _turn(row, s, zone == "nose")


def cage(material):
    """The closed cage as an object, and the creases on it by pair of vertices."""
    st = stations()
    K = len(st)
    front, rear = len(NOSE_MIDDLE) - 1, K - len(TAIL_MIDDLE)
    ring = np.array([[ring_point(r, *s) for s in st] for r in range(ROWS)])
    belt = ring[BELT_ROW]
    # The top's grid between the two corners: column i starts and ends on the ring's station i.
    top = np.zeros((COLUMNS, rear - front + 1, 3))
    for n in range(rear - front + 1):
        edge = belt[front + n]
        for i in range(COLUMNS - 1):
            nose, tail = belt[i], belt[K - 1 - i]
            # Near an end the lines across the car follow its plan; further in they run straight.
            f = ease((edge[1] - .95) / (belt[front][1] - .95)) if edge[1] > .95 else 0.0
            b = ease((edge[1] + 1.35) / (belt[rear][1] + 1.35)) if edge[1] < -1.35 else 0.0
            y = edge[1] + f * (nose[1] - belt[front][1]) + b * (tail[1] - belt[rear][1])
            fx, fz = TOP[i]
            x, z = fx(y), fz(y)
            # Land on the ring itself at the ends.
            k = ease(1 - n / 4) if n < 4 else ease(1 - (rear - front - n) / 3) if rear - front - n < 3 else 0.0
            goal = nose if n < 4 else tail
            top[i, n] = (x + k * (goal[0] - x), y, z + k * (goal[2] - z))
        top[COLUMNS - 1, n] = edge
    mesh = quads()
    for r in range(ROWS - 1):
        for k in range(K - 1):
            mesh.add(ring[r][k], ring[r][k + 1], ring[r + 1][k + 1], ring[r + 1][k])
    for i in range(COLUMNS - 1):
        for n in range(rear - front):
            mesh.add(top[i][n], top[i + 1][n], top[i + 1][n + 1], top[i][n + 1])
    # The floor: straight across from side to side, never seen.
    low = ring[FLOOR_ROW]
    grid = np.zeros_like(top)
    for n in range(rear - front + 1):
        edge = low[front + n]
        for i in range(COLUMNS):
            t = i / (COLUMNS - 1)
            grid[i, n] = (edge[0] * t, edge[1], edge[2])
        if n == 0 or n == rear - front:
            for i in range(COLUMNS):
                grid[i, n] = low[i] if n == 0 else low[K - 1 - i]
    for i in range(COLUMNS - 1):
        for n in range(rear - front):
            mesh.add(grid[i][n], grid[i][n + 1], grid[i + 1][n + 1], grid[i + 1][n])
    ob = mesh_object("skin", mesh.verts, mesh.faces, [material], smooth=False)
    creases = {}

    def crease(points, weight):
        for a, b in zip(points, points[1:]):
            mesh.edge(creases, a, b, weight if not callable(weight) else weight((a[1] + b[1]) / 2))

    fade = lambda y, a, b, w: w * ease((y - a) / (b - a)) if a < b else w * ease((a - y) / (a - b))
    on = range(len(NOSE_MIDDLE + NOSE_CORNER), K - len(TAIL_MIDDLE + TAIL_CORNER))
    crease([ring[CREASE_ROW][k] for k in on], lambda y: min(fade(y, 1.0, .75, .55), fade(y, -1.0, -.8, .55)))
    crease([ring[RIDGE_ROW][k] for k in on], .35)
    crease([ring[8][k] for k in range(K - len(TAIL_MIDDLE + TAIL_CORNER), K)], .35)
    crease([top[2][n] for n in range(rear - front + 1)], lambda y: fade(y, .95, 1.1, .5))
    crease([ring[BELT_ROW][k] for k in range(rear, K)], .9)
    for i in (3, 4):
        crease([top[i][n] for n in range(rear - front + 1)], lambda y: fade(y, -1.55, -1.85, .75))
    # The edge of the tail's face up the corner.
    crease([ring[r][rear] for r in range(10, ROWS)], .8)
    return ob, creases


# ---- after the cage: what runs round the wheels -------------------------------------------
ARCHES = (((1.263, .299), .328), ((-1.265, .322), .347))   # (middle y, z), radius
FLARE = .017


def flare(p):
    """A lip that swells round each arch: how far out the skin moves at p."""
    x, y, z = p
    if abs(x) < .6:
        return 0.0
    out = 0.0
    for (cy, cz), r in ARCHES:
        d = math.hypot(y - cy, z - cz) - r
        if d > .22 or d < -.12:
            continue
        up = ease((z - .30) / .22)
        fall = math.exp(-(max(d, 0) / .055) ** 1.6)
        out = max(out, FLARE * fall * up)
    return out * ease((abs(x) - .6) / .2)


def build(material):
    """(the skin as it is cut, the same far finer for its normals)"""
    out = []
    for levels in (1, 3):
        ob = settle(*cage(material), levels)
        for v in ob.data.vertices:
            v.co.x += math.copysign(flare(v.co), v.co.x)
        out.append(ob)
    out[1].name = "fine"
    return out
