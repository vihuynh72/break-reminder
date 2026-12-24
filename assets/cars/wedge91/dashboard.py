"""The dashboard, its gauges, the centre stack and console, the steering wheel and the lever.

A low dash far forward under the windscreen, as in a mid-engined car: a hood round the dials on the
driver's side, a padded roll with a stitched seam on the passenger's, and a stack in the middle that
runs down into the tall console. Black above, tan leather where hands rest.
Moving nodes and their glTF axes:
- steering_wheel: origin on the column at the wheel's centre; local +Z along it to the driver.
- gear_lever: origin at the pivot; local +Y up the lever, whose knob carries the five-speed gate.
- needle_tach, needle_speed: see kit/gauges.py. The small dials' needles stand still.
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

from kit.cabin import smoothstep
from kit.common import join, lathe, loft, mesh_object, prism, rounded_rect, text_mesh, tint
from kit.gauges import angle, dial, needle, radial
from kit.mirrors import arm
from layout import EYE
from kit.panels import sheet

X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
WHEEL_C = Vector((EYE.x, .285, .688))
COLUMN = math.radians(23)                     # the column rises this much towards the driver
WHEEL_R = .1815
LEVER = Vector((0, .095, .478))
WIDE = .738                                   # half the dash's width


def stitches(points, lifts, material, long=.0065, gap=.0045, w=.0016, side=0.0):
    """A row of stitches along a polyline, lying on it, `side` to the right of the way it runs."""
    verts, faces = [], []
    left, d = 0.0, long + gap
    for a, b, n in zip(points, points[1:], lifts):
        a, b, n = Vector(a), Vector(b), Vector(n).normalized()
        t = b - a
        length = t.length
        if length < 1e-6:
            continue
        t /= length
        c = t.cross(n).normalized()
        s = left
        while s + long <= length:
            p = a + t * s + c * side + n * .0009
            q = p + t * long
            i = len(verts)
            verts += [p - c * w / 2, q - c * w / 2, q + c * w / 2, p + c * w / 2]
            faces.append((i, i + 1, i + 2, i + 3) if (q - p).cross(c).dot(n) > 0 else (i + 3, i + 2, i + 1, i))
            s += d
        left = s - length if s > length else 0.0
    return mesh_object("stitches", verts, faces, [material], smooth=False)


def face(ob, way):
    """Turns every face of a flat part the same way."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.reverse_faces(bm, faces=[f for f in bm.faces if f.normal.dot(Vector(way)) < 0])
    bm.to_mesh(ob.data)
    bm.free()


# ---- the dash ----------------------------------------------------------------------------
# Profiles (y, z) from the windscreen's foot back over the top, down the face and forward again.
DRIVER = [(None, .736), (None, .742), (.76, .738), (.66, .728), (.57, .716), (.49, .706), (.435, .696), (.412, .680),
          (.405, .650), (.400, .612), (.378, .578), (.366, .540), (.400, .492), (.58, .455), (.92, .44)]
PASSENGER = [(None, .736), (None, .748), (.775, .764), (.69, .775), (.60, .777), (.535, .766), (.497, .742), (.486, .712),
             (.494, .682), (.503, .664), (.476, .648), (.452, .604), (.452, .552), (.53, .487), (.92, .44)]
SEAM = 5


def front(x):
    """Where the dash meets the windscreen."""
    return 1.040 - .55 * abs(x) ** 2.2


def profile(x):
    w = smoothstep(-.13, .09, x)
    wrap = .085 * smoothstep(.54, WIDE, abs(x))
    out = []
    for i, (a, b) in enumerate(zip(DRIVER, PASSENGER)):
        y0, y1 = ((front(x) - .11 * i, ) * 2 if a[0] is None else (a[0], b[0]))
        y = (1 - w) * y0 + w * y1
        z = (1 - w) * a[1] + w * b[1] - .016 * smoothstep(.45, .74, abs(x)) * (i < 7)
        # The ends sweep back into the doors.
        out.append((x, min(y, front(x) - .05 * i) - wrap * smoothstep(.80, .45, y), z))
    return out


def dash(M):
    n = 34
    xs = [-WIDE + 2 * WIDE * i / n for i in range(n + 1)]
    secs = [profile(x) for x in xs]
    top = loft("dash", secs, [M["dash"]], closed=False, flip=True, sharp_angle=60)
    parts = [top]
    # The seam along the roll, stitched on both sides.
    line = [Vector(profile(x)[SEAM]) for x in xs]
    up = [(Vector(profile(x)[SEAM + 1]) - Vector(profile(x)[SEAM - 1])).cross(Vector((1, 0, 0))) for x in xs]
    up = [u if u.z > 0 else -u for u in up]
    keep = [i for i, x in enumerate(xs) if x > .13 or x < -.63]
    for run in (keep[:next(i for i in range(1, len(keep)) if keep[i] - keep[i - 1] > 1)], keep[next(i for i in range(1, len(keep)) if keep[i] - keep[i - 1] > 1):]):
        for side in (-.0045, .0045):
            # Quiet, for they show through the rear window too, as specks.
            parts.append(tint(stitches([line[i] for i in run], [up[i] for i in run], M["leather"], side=side), .6))
    # The glovebox: its lid's line and a catch in it.
    tree = BVHTree.FromObject(top, bpy.context.evaluated_depsgraph_get())
    on = lambda x, z: tree.ray_cast(Vector((x, -.5, z)), Vector((0, 1, 0)))
    rim = [on(x, z) for x, z in rounded_rect(.44, .108, .024, 3) for x, z in ((.40 + x, .592 + z),)]
    rim.append(rim[0])
    line = [[p + n * h + (Vector((.40, p.y, .592)) - p).normalized() * a for a, h in ((0, .0004), (.0035, .0004))] for p, n, *_ in rim]
    parts.append(tint(loft("lid", line, [M["dash"]], closed=False, sharp_angle=None), .15))
    face(parts[-1], (0, -1, 0))
    p, n, *_ = on(.40, .628)
    parts.append(tint(prism(rounded_rect(.095, .021, .008, 2), p, X, n.cross(Vector(X)).normalized(), n, .0035, "catch", [M["plastic"]]), .9))
    # The defroster's slot along the windscreen's foot.
    slot = lambda u, v: (Vector((u, front(u) - .055 - .022 * v, .7475 + .002)), (0, 0, 1))
    parts.append(tint(sheet("defrost", slot, [-.52 + .104 * i for i in range(11)], [0, 1], [M["plastic"]]), .2))
    return parts


# ---- the gauges --------------------------------------------------------------------------
CENTRE = Vector((EYE.x, .452, .752))
TILT = math.atan2(EYE.z - CENTRE.z, CENTRE.y - EYE.y)
FRAME = Matrix.Rotation(-TILT, 4, "X")
U, V = FRAME.col[0].xyz, FRAME.col[2].xyz          # right and up on the dials' face


def small(at, text, lo_label, hi_label, reading):
    return dict(at=at, r=.0215, lo=0, hi=1, sweep=100, minor=.25, major=.5, labels=[(0, lo_label), (1, hi_label)],
                red=None, text=text, size=.0072, reading=reading)


DIALS = [
    dict(node="needle_tach", at=(-.0665, 0), r=.0565, lo=0, hi=9, sweep=260, minor=.5, major=1,
         labels=[(v, str(v)) for v in range(10)], red=8.0, text="x1000 r/min", size=.0128),
    dict(node="needle_speed", at=(.0665, 0), r=.0565, lo=0, hi=180, sweep=260, minor=10, major=20,
         labels=[(v, str(v)) for v in range(0, 181, 20)], red=None, text="MPH", size=.0088),
    small((-.161, .026), "TEMP", "C", "H", .45), small((-.161, -.030), "OIL", "0", "8", .55),
    small((.161, .026), "FUEL", "E", "F", .8), small((.161, -.030), "VOLT", "8", "16", .6),
]


def hood(M):
    """The cowl round the dials, in their own frame: a padded arch that stands out over them and
    runs down into the dash on both sides."""
    a, b, foot = .262, .094, -.135
    arc = [(-a, foot)]
    for i in range(17):
        t = math.pi * (1 - i / 16)
        arc.append((a * math.copysign(abs(math.cos(t)) ** .42, math.cos(t)), foot + .070 + (b - foot - .070) * math.sin(t) ** .60))
    arc.append((a, foot))
    # From inside at the panel, out over the lip, back over the top into the dash.
    out = []
    for y, k, drop in ((.012, .900, .004), (-.060, .925, .002), (-.104, .945, 0), (-.1125, .963, 0), (-.112, .985, 0), (-.104, 1.0, 0),
                       (-.060, 1.018, .001), (.010, 1.022, .008), (.090, 1.0, .040), (.150, .96, .085)):
        out.append([(x * k, y * (smoothstep(-.075, .045, z) if y < 0 else 1), z * (k if z > 0 else 1) - drop) for x, z in arc])
    shell = loft("hood", out, [M["dash"]], closed=False, sharp_angle=60)
    panel = tint(prism(rounded_rect(.50, .185, .05), (0, .011, -.004), X, Z, Y, .005, "panel", [M["plastic"]]), .30)
    lip = [Vector(p) for p in out[5][4:-4]]
    seam = stitches([p + Vector((0, .010, 0)) for p in lip], [Vector((p.x * .35, 0, 1)) for p in lip], M["leather"])
    return [tint(shell, 1.0), panel, tint(seam, 1.0)]


def coarse(ob, material):
    """Takes every other step out of a small dial's round trim."""
    k = [i for i, m in enumerate(ob.data.materials) if m == material]
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    faces = [f for f in bm.faces if f.material_index in k]
    drop = [e for e in dict.fromkeys(e for f in faces for e in f.edges)
            if len(e.link_faces) == 2 and all(f.material_index in k for f in e.link_faces) and _step(e) % 2]
    bmesh.ops.dissolve_edges(bm, edges=drop, use_verts=True)
    bm.to_mesh(ob.data)
    bm.free()


def _step(e):
    """Which of the 48 steps round the dial an edge that runs outwards lies on; 0 if it runs round."""
    a, b = (math.atan2(v.co.x, v.co.z) for v in e.verts)
    r = [math.hypot(v.co.x, v.co.z) for v in e.verts]
    if min(r) < 1e-6 or abs(a - b) > 1e-3:
        return 0
    return round(a / (2 * math.pi / 48)) % 48


def gauges(M):
    """The parts for the cabin; the big dials' needles are nodes of their own."""
    to_world = Matrix.Translation(CENTRE) @ FRAME
    parts = hood(M)
    for p in parts:
        p.data.transform(to_world)
    for d in DIALS:
        place = Matrix.Translation(CENTRE + U * d["at"][0] + V * d["at"][1]) @ FRAME
        dl = dial(d, dict(M, satin=M["metal"], redline=M["needle"]))
        if "node" not in d:
            coarse(dl, M["metal"])
        dl.data.transform(place)
        parts.append(dl)
        if "node" in d:
            needle(d, M, place)
        else:
            e, t = radial(angle(d, d["reading"]))
            r = d["r"]
            verts = [Vector((v.x, -.0045, v.z)) for v in (e * -.005 - t * .0013, e * -.005 + t * .0013, e * r * .88 + t * .0006, e * r * .88 - t * .0006)]
            n = mesh_object("small_needle", verts, [(0, 1, 2, 3)], [M["needle"]], smooth=False)
            n.data.transform(place)
            parts.append(n)
    # A switch pod on each side, where the hands reach it from the wheel.
    for s in (-1, 1):
        c = CENTRE + U * s * .285 + V * -.050 + Vector((0, -.050, 0))
        parts.append(loft("pod", [[c + U * a * k + V * h * k + Vector((0, d, 0)) for a, h in rounded_rect(.040, .070, .010, 3)]
                                  for d, k in ((.09, 1.0), (-.004, 1.0), (-.010, .92))], [M["dash"]], caps=True, sharp_angle=40))
        for i in range(3):
            q = c + V * (.021 - .021 * i) + Vector((0, -.011, 0))
            parts.append(tint(prism(rounded_rect(.026, .014, .003, 2), q, U, V, (0, 1, 0), .0025, "switch", [M["plastic"]]), .8))
    return parts


# ---- the stack and the console -------------------------------------------------------------
YAW = math.radians(-8)                        # the stack looks a little towards the driver
TOP, FOOT = Vector((0, .512, .768)), Vector((0, .322, .498))


class Stack:
    """Places on the sloping face: a across it and t down it from the top (0) to the console (1)."""

    def __init__(self):
        self.down = (FOOT - TOP)
        self.u = Vector((math.cos(YAW), math.sin(YAW), 0))
        self.n = self.u.cross(self.down).normalized()
        if self.n.y > 0:
            self.n = -self.n
        self.v = self.n.cross(self.u).normalized()
        if self.v.z < 0:
            self.v = -self.v

    def at(self, a, t, h=0.0):
        return TOP + self.down * t + self.u * a + self.n * h

    def block(self, a, t, w, h, up, material, shade=1.0, r=.004, name="block"):
        """A raised key or panel with a softened edge."""
        c = self.at(a, t)
        secs = [[c + self.u * x * k + self.v * y * k + self.n * d for x, y in rounded_rect(w, h, min(r, w / 2.2, h / 2.2), 2 if w * h > .002 else 1)]
                for d, k in ((-.004, 1), (up - .0012, 1), (up, 1 - .0024 / max(h, .008)))]
        return tint(loft(name, secs, [material], caps=True, sharp_angle=35), shade)

    def knob(self, a, t, r, M):
        k = lathe("knob", [(0, .0145), (r * .82, .0145), (r * .92, .0130), (r, .002), (r * 1.18, .0012), (r * 1.18, -.002)][::-1], 16, [M["plastic"]], axis="Z",
                  sharp_angle=40)
        m = Matrix((self.u, self.v, self.n)).transposed().to_4x4()
        k.data.transform(Matrix.Translation(self.at(a, t)) @ m)
        mark = mesh_object("mark", [self.at(a, t, .0149) + self.u * x + self.v * y for x, y in ((-.0008, r * .15), (.0008, r * .15), (.0008, r * .8), (-.0008, r * .8))],
                           [(0, 1, 2, 3)], [M["marking"]], smooth=False)
        return [tint(k, .85), tint(mark, 1.0)]


def stack(M):
    S = Stack()
    parts = []
    frame = []
    for t, w, h in ((-.055, .200, -.030), (0, .222, .000), (.25, .222, .002), (.6, .218, .002), (1.02, .214, .002)):
        frame.append([S.at(a, t, h + d) for a, d in ((-w / 2 - .020, -.060), (-w / 2 - .014, -.004), (-w / 2 - .006, .0065), (-w / 2 + .004, .006), (-w / 2 + .008, 0),
                                                     (w / 2 - .008, 0), (w / 2 - .004, .006), (w / 2 + .006, .0065), (w / 2 + .014, -.004), (w / 2 + .020, -.060))])
    parts.append(tint(loft("stack", frame, [M["dash"]], closed=False, sharp_angle=60), 1.0))
    parts.append(S.block(0, .50, .204, .300, .0012, M["plastic"], .75, .008, "face"))
    # Clock, vents, climate and radio, from the top down.
    parts.append(S.block(0, .062, .110, .024, .0030, M["plastic"], .12))
    clock = text_mesh("clock", "4:05", .0135, [M["needle"]])
    clock.data.transform(Matrix.Translation(S.at(0, .062, .0036)) @ Matrix((S.u, -S.n, S.v)).transposed().to_4x4())
    parts.append(tint(clock, 1.0))
    for a in (-.050, .050):
        parts.append(S.block(a, .255, .092, .062, .0034, M["plastic"], .95, .006, "vent"))
        parts.append(S.block(a, .255, .082, .052, .0040, M["plastic"], .10, .004, "vent_dark"))
        for i in range(5):
            parts.append(S.block(a, .185 + .035 * i, .080, .0040, .0075, M["plastic"], .85, .001, "vane"))
        parts.append(S.block(a, .255, .0050, .050, .0085, M["plastic"], .95, .001, "vane_up"))
    parts.append(S.block(0, .485, .196, .050, .0030, M["plastic"], .35, .006, "climate"))
    parts.append(S.block(0, .475, .094, .022, .0042, M["plastic"], .08, .002, "display"))
    for a in (-.078, .078):
        parts += S.knob(a, .480, .0135, M)
    for i in range(5):
        parts.append(S.block(-.036 + .018 * i, .525, .015, .0075, .0052, M["plastic"], 1.0, .0015, "key"))
    parts.append(S.block(0, .685, .196, .062, .0030, M["plastic"], .35, .005, "radio"))
    parts.append(S.block(0, .640, .100, .014, .0042, M["plastic"], .05, .002, "tape"))
    parts.append(S.block(0, .690, .100, .014, .0042, M["plastic"], .08, .002, "display"))
    for a in (-.080, .080):
        parts += S.knob(a, .665, .0115, M)
    for i in range(6):
        parts.append(S.block(-.0425 + .017 * i, .742, .0145, .0080, .0052, M["plastic"], 1.0, .0015, "key"))
    parts.append(S.block(0, .905, .190, .050, .0035, M["plastic"], .70, .007, "ashtray"))
    return parts


def console(M):
    """The tall tunnel between the seats: padded edges, the lever's boot, window switches, the
    handbrake and an armrest."""
    parts = []
    secs = []
    for y, top, w in ((.345, .500, .214), (.25, .484, .214), (.10, .474, .212), (-.10, .474, .208), (-.22, .484, .204), (-.42, .486, .200), (-.64, .480, .196)):
        h = w / 2
        secs.append([(x, y, z) for x, z in ((-h - .012, .16), (-h - .008, top - .035), (-h, top + .004), (-h + .010, top + .014), (-h + .024, top + .010),
                                            (-h + .030, top - .002), (h - .030, top - .002), (h - .024, top + .010), (h - .010, top + .014), (h, top + .004),
                                            (h + .008, top - .035), (h + .012, .16))])
    parts.append(tint(loft("console", secs, [M["dash"]], closed=False, flip=True, sharp_angle=60), 1.0))
    for s in (-1, 1):
        line = [Vector((s * (w / 2 - .0165), y, top + .0125)) for y, top, w in ((.32, .497, .214), (.25, .484, .214), (.10, .474, .212), (-.10, .474, .208), (-.215, .4835, .204))]
        parts.append(tint(stitches(line, [(0, 0, 1)] * len(line), M["leather"]), 1.0))
    # The lever's surround, a bright ring and the leather boot.
    parts.append(tint(prism(rounded_rect(.128, .172, .022, 3), LEVER + Vector((0, 0, -.003)), X, Y, Z, .0045, "surround", [M["plastic"]]), .6))
    ring = [[LEVER + Vector((x * k, y * k, z)) for x, y in rounded_rect(.092, .124, .026, 4)] for z, k in ((.0012, 1.05), (.0065, 1.03), (.0072, .98), (.0035, .94))]
    parts.append(tint(loft("ring", ring, [M["metal"]], sharp_angle=50), 1.0))
    boot = [[LEVER + Vector((x * k + .0022 * math.sin(6 * math.atan2(y, x)) * (k > .3) * (k < .95), y * k, z)) for x, y in rounded_rect(.084, .116, .026, 4)]
            for z, k in ((.003, .98), (.010, .80), (.017, .66), (.026, .50), (.037, .36), (.050, .245), (.062, .19))]
    parts.append(tint(loft("boot", boot, [M["dash"]], sharp_angle=70), .85))
    for x in (-.040, .0):
        parts.append(tint(loft("window_switch", [[(x + a * k, -.045 + b * k, z) for a, b in rounded_rect(.030, .046, .005, 2)] for z, k in ((.470, 1), (.4785, 1), (.4800, .90))],
                               [M["plastic"]], caps=True, sharp_angle=35), .95))
    # The handbrake beside the passenger, a leather grip with a bright button.
    a, b = Vector((.062, .050, .468)), Vector((.062, -.185, .522))
    parts.append(tint(arm(a, a.lerp(b, .45), .017, .015, M["plastic"], "handbrake"), .6))
    parts.append(tint(arm(a.lerp(b, .38), b, .027, .031, M["dash"], "grip"), .9))
    parts.append(tint(arm(b, b + (b - a).normalized() * .010, .013, .013, M["metal"], "button"), 1.0))
    rest = [[(x * k, y, .506 + z * k + .004 * (abs(y + .43) < .17)) for x, z in rounded_rect(.176, .046, .020, 4)]
            for y, k in ((-.232, .90), (-.240, .985), (-.30, 1.0), (-.43, 1.0), (-.56, 1.0), (-.620, .985), (-.628, .90))]
    parts.append(tint(loft("armrest", rest, [M["leather"]], caps=True, sharp_angle=60), .95))
    for s in (-1, 1):
        line = [Vector((s * .072, y, .5345)) for y in (-.25, -.43, -.61)]
        parts.append(tint(stitches(line, [(0, 0, 1)] * 3, M["dash"]), 1.0))
    return parts


# ---- what moves -----------------------------------------------------------------------------

def steering_wheel(M):
    """A thick leather rim, thumb rests, a broad pad on two side spokes and a pair below, built in
    its own frame: plane x-z, the driver towards -y."""
    N, K = 56, 12
    rim = []
    for i in range(N):
        a = 2 * math.pi * i / N
        thumb = sum(math.exp(-((math.atan2(math.sin(a - c), math.cos(a - c))) / .16) ** 2) for c in (math.radians(63), math.radians(-63)))
        r = .0160 + .0022 * thumb
        e = Vector((math.sin(a), 0, math.cos(a)))
        rim.append([e * (WHEEL_R - .0025 * thumb + r * math.cos(2 * math.pi * k / K)) + Vector((0, r * 1.08 * math.sin(2 * math.pi * k / K), 0)) for k in range(K)])
    rim = loft("rim", rim + rim[:1], [M["dash"]], sharp_angle=80)
    pad = [[(x * k * (1 - .16 * (z < 0) * abs(z) / .065), y, z * k - .010) for x, z in rounded_rect(.170, .128, .042, 6)]
           for y, k in ((.030, .84), (.004, .985), (-.022, 1.0), (-.036, .975), (-.044, .90), (-.049, .74), (-.0515, .45), (-.052, .10))]
    pad = loft("pad", pad, [M["dash"]], caps=True, sharp_angle=60)
    groove = [[(x * k * (1 - .16 * (z < 0) * abs(z) / .065), y, z * k - .010) for x, z in rounded_rect(.170, .128, .042, 6)] for y, k in ((-.0442, .905), (-.0466, .872), (-.0480, .845))]
    groove = tint(loft("groove", groove, [M["dash"]], sharp_angle=60), .25)
    boss = lathe("boss", [(.0150, -.0510), (.0145, -.0535), (.0125, -.0540), (0, -.0536)], 24, [M["metal"]], axis="Y", sharp_angle=50)
    boss.data.transform(Matrix.Translation((0, 0, -.004)))
    parts = [tint(rim, 1.0), tint(pad, .92), groove, tint(boss, .9)]
    for a, w0, w1 in ((93, .062, .036), (267, .062, .036), (151, .038, .026), (209, .038, .026)):
        e = Vector((math.sin(math.radians(a)), 0, math.cos(math.radians(a))))
        side = Vector((e.z, 0, -e.x))
        secs = []
        for t in (0, .25, .55, .85, 1):
            p = e * (.058 + (WHEEL_R - .006 - .058) * t) + Vector((0, -.012 + .014 * t - .010 * math.sin(math.pi * t), 0))
            w = w0 + (w1 - w0) * t ** .7
            secs.append([p + side * x + Vector((0, y, 0)) for x, y in rounded_rect(w, .013, .006, 3)])
        parts.append(tint(loft("spoke", secs, [M["plastic"]], sharp_angle=50), .8))
    w = join("steering_wheel", parts)
    w.matrix_world = Matrix.Translation(WHEEL_C) @ Matrix.Rotation(-COLUMN, 4, "X")
    return w


def column(M):
    """The column's shroud, the lamp stalk on the left and the wiper stalk on the right."""
    a = Vector((0, math.cos(COLUMN), -math.sin(COLUMN)))
    parts = [tint(arm(WHEEL_C + a * .062, WHEEL_C + a * .30, .098, .098, M["plastic"], "column"), .6)]
    for s in (-1, 1):
        root = WHEEL_C + a * .092 + Vector((s * .040, 0, .006))
        tip = root + Vector((s * .135, -.030, -.012))
        d = (tip - root).normalized()
        parts.append(tint(arm(root, tip, .0115, .0115, M["plastic"], "stalk"), .5))
        parts.append(tint(arm(tip - d * .046, tip, .0175, .0175, M["plastic"], "stalk_tip"), .75))
        parts.append(tint(arm(tip - d * .030, tip - d * .026, .0185, .0185, M["marking"], "stalk_mark"), 1.0))
    return parts


def gear_lever(M):
    """The lever with the five-speed gate on its knob, origin at the pivot."""
    rod = lathe("rod", [(0, 0), (.0070, 0), (.0062, .15), (0, .16)], 12, [M["metal"]], axis="Z")
    knob = lathe("knob", [(0, .138), (.0105, .139), (.0125, .143), (.0165, .152), (.0212, .164), (.0225, .174), (.0215, .183), (.0170, .1905), (.0095, .1928), (0, .1932)],
                 28, [M["dash"]], axis="Z")
    collar = lathe("collar", [(.0100, .128), (.0118, .130), (.0118, .139), (.0100, .141)], 20, [M["metal"]], axis="Z", sharp_angle=40)
    # Gate: R 1 3 5 across the top, 2 4 below; seen from behind the lever, forward is up.
    cols, top, bot, z, lw = (-.0125, -.0042, .0042, .0125), .0065, -.0065, .1936, .0006
    lines = [((cols[0], 0), (cols[3], 0)), ((cols[0], 0), (cols[0], top)), ((cols[3], 0), (cols[3], top))]
    lines += [((c, bot), (c, top)) for c in cols[1:3]]
    verts, faces = [], []
    for p0, p1 in lines:
        p0, p1 = Vector((*p0, z)), Vector((*p1, z))
        d = (p1 - p0).normalized() * lw
        s = Vector((-d.y, d.x, 0))
        b = len(verts)
        verts += [p0 - d - s, p1 + d - s, p1 + d + s, p0 - d + s]
        faces.append((b, b + 1, b + 2, b + 3))
    parts = [rod, knob, collar, mesh_object("gate", verts, faces, [M["marking"]], smooth=False)]
    for label, x, y in (("R", cols[0], top), ("1", cols[1], top), ("3", cols[2], top), ("5", cols[3], top), ("2", cols[1], bot), ("4", cols[2], bot)):
        t = text_mesh("gear", label, .0056, [M["marking"]])
        t.data.transform(Matrix.Translation((x, y + (.0040 if y > 0 else -.0040), z + .0001)) @ Matrix.Rotation(math.radians(-90), 4, "X"))
        parts.append(t)
    lever = join("gear_lever", parts)
    lever.matrix_world = Matrix.Translation(LEVER)
    return lever


def pedals(M):
    """Clutch, brake and throttle hung from above the footwell."""
    parts = []
    for x, y, z, w, h in ((-.49, .93, .29, .06, .065), (-.37, .93, .29, .075, .07), (-.245, .97, .24, .045, .11)):
        n = Vector((0, -math.cos(math.radians(38)), math.sin(math.radians(38))))
        u = Vector((1, 0, 0))
        parts.append(tint(prism(rounded_rect(w, h, .01, 2), (x, y, z), u, n.cross(u), n, .006, "pedal", [M["metal"]]), .7))
        parts.append(tint(arm((x, y + .03, z + .04), (x, 1.01, .50), .016, .011, M["plastic"], "pedal_arm"), .5))
    return parts


def build(M):
    """The parts for the cabin. What moves, the needles, the steering wheel and the gear lever, are nodes
    of their own and stay in the scene."""
    steering_wheel(M)
    gear_lever(M)
    return dash(M) + gauges(M) + stack(M) + console(M) + column(M) + pedals(M)
