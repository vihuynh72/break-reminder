"""The cabin round the dash: lining, door cards, seats, floor, the wall behind the seats with its
window, and the engine under the hatch.

The body is single-sided, so from inside it is invisible; every view out of the cabin must end on
one of these surfaces or on glass. The lining is made from the canopy after its windows are cut, so
pillars, header and rails are one piece without a gap to show daylight.
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

from dashboard import stitches
from kit.cabin import bolstered, smoothstep
from kit.common import lathe, loft, mesh_object, mirror_x, prism, rounded_rect, shade, tint
from layout import EYE
from kit.panels import sheet
from skin import BELT_X, BELT_Z

X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
WALL = -.640                     # the wall behind the seats
DEEP = .021                      # how far the lining lies inside the canopy


def lining(shape, bare, M):
    """The canopy's inner side: `bare`, open at the windows, moved DEEP inwards along the shape's
    own normals, with a rim rolled out to the glass round every opening."""
    bm = bmesh.new()
    bm.from_mesh(bare.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=.0006)
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.calc_center_median().z < .70 or f.calc_center_median().y < -1.0], context="FACES")
    inner = {v: v.co - shape.nearest(v.co)[1] * DEEP for v in bm.verts}
    # At an opening the rim reaches out over its edge, to where the canopy's own ends.
    rim = {}
    for v in bm.verts:
        if v.is_boundary:
            out = Vector()
            for e in v.link_edges:
                if e.is_boundary:
                    f = e.link_faces[0]
                    d = (e.verts[1].co - e.verts[0].co).normalized()
                    w = (v.co + (e.other_vert(v).co - v.co) / 2) - f.calc_center_median()
                    out += (w - d * w.dot(d)).normalized()
            n = shape.nearest(v.co)[1]
            out = (out - n * out.dot(n)).normalized() if out.length > 1e-6 else out
            rim[v] = v.co - n * .0105 + out * .0068
            inner[v] = inner[v] + out * .0045
    index, verts, faces, kinds = {}, [], [], []

    def at(v, ring):
        if (v, ring) not in index:
            index[v, ring] = len(verts)
            verts.append((rim if ring else inner)[v])
        return index[v, ring]
    for f in bm.faces:
        faces.append([at(v, 0) for v in reversed(f.verts)])
        kinds.append(0)
    for e in bm.edges:
        if e.is_boundary:
            a, b = e.verts
            l = e.link_loops[0]
            if l.vert is not a:
                a, b = b, a
            faces.append([at(a, 1), at(b, 1), at(b, 0), at(a, 0)][::-1])
            kinds.append(1)
    bm.free()
    bpy.data.objects.remove(bare)
    ob = mesh_object("lining", verts, faces, [M["lining"], M["plastic"]], kinds, smooth=False)
    shade(ob, 50)
    return tint(ob, 1.0)


def door_top(y):
    return Vector((BELT_X(y) - .036, y, BELT_Z(y) - .010))


def door_card(M):
    """The right door's trim: a black roll under the glass, a tan panel with a stitched edge, the
    armrest that sweeps up into the dash, a pull, a speaker and a pocket."""
    ys = [WALL, -.60, -.54, -.47, -.38, -.25, -.10, .05, .20, .33, .45, .56, .66, .76, .86]
    secs = []
    for y in ys:
        t = door_top(min(y, .80))
        a = smoothstep(-.52, -.40, y) * smoothstep(.62, .44, y)               # the armrest
        rise = .060 * smoothstep(.20, .60, y)
        x, z = t.x, t.z
        secs.append([(px, y, pz) for px, pz in (
            (x + .070, .165), (x + .072, .330), (x + .066, .440 + rise * .5), (x + .060 - .052 * a, .478 + rise), (x + .056 - .070 * a, .498 + rise),
            (x + .054 - .072 * a, .520 + rise), (x + .054 - .058 * a, .536 + rise), (x + .050 - .010 * a, .543 + rise), (x + .046, .556 + rise * .8),
            (x + .040, .632 + rise * .2), (x + .034, z - .082), (x + .022, z - .072), (x + .006, z - .055), (x - .006, z - .034), (x - .006, z - .014), (x + .002, z), (x + .016, z + .004))])
    P = len(secs[0])
    kinds = {0: 1, 1: 1, 2: 0, 3: 0, 4: 0, 5: 0, 6: 0, 7: 2, 8: 2, 9: 2}

    def mats(faces, verts):
        return [kinds.get(i % (P - 1) if len(faces) else 0, 0) for i in range(len(faces))]
    door = tint(loft("door_card", secs, [M["dash"], M["plastic"], M["leather"]], closed=False, flip=True, face_mats=mats, sharp_angle=62), 1.0)
    parts = [door]
    # The stitched edge over the tan panel.
    line = [Vector(s[10]) + Vector((-.0015, 0, .004)) for s in secs[2:-3]]
    parts.append(tint(stitches(line, [(-1, 0, .25)] * len(line), M["leather"]), 1.0))
    p = door_top(-.10)
    grip = [Vector((p.x + .026 - .030 * math.sin(math.pi * i / 8) ** .6, -.23 + .185 * i / 8, .640 + .010 * i / 8)) for i in range(9)]
    parts.append(tint(loft("pull", [[g + Vector((a, 0, b)) for a, b in rounded_rect(.013, .021, .005, 2)] for g in grip], [M["dash"]], caps=True, sharp_angle=50), .8))
    c = Vector((door_top(.10).x + .034, .180, .690))
    parts.append(tint(prism(rounded_rect(.082, .034, .010, 3), c, Y, Z, X, .004, "latch_cup", [M["plastic"]]), .3))
    parts.append(tint(prism(rounded_rect(.060, .013, .005, 2), c + Vector((-.006, .004, .002)), Y, Z, X, .004, "latch", [M["metal"]]), 1.0))
    sx = door_top(.58).x + .070
    parts.append(tint(lathe_at("speaker", [(.068, .006), (.066, .0095), (.060, .0095), (.057, .0060), (0, .0035)], Vector((sx, .58, .335)), M["plastic"]), .5))
    parts.append(tint(loft("pocket", [[(sx - d, y, z) for y, z in ((-.40, .225), (-.40, top), (.42, top), (.42, .225))] for d, top in ((.0, .322), (.030, .330), (.034, .324))],
                           [M["plastic"]], closed=False, sharp_angle=40), .7))
    return parts


def lathe_at(name, prof, c, material):
    """A round part on the right door, facing the cabin."""
    o = lathe(name, prof, 28, [material], axis="X", sharp_angle=40)
    o.data.transform(Matrix.Diagonal((-1, 1, 1, 1)))
    o.data.flip_normals()
    for v in o.data.vertices:
        v.co += c
    return o


def seat(x0, M):
    """A leather bucket: pleats across the middle between raised bolsters, a waist, and the
    headrest grown out of the back."""
    def pleated(w, back, side, mid, dip, round_=False):
        s = bolstered(w, back, side, mid)
        if round_:                      # the seat's back is a shell, curved from side to side
            (h, m), arc = s[2], [math.radians(a) for a in (160, 138, 114, 90, 66, 42, 20)]
            s = [(h * math.copysign(abs(math.cos(a)) ** .55, math.cos(a)), m - (m - back + .012) * math.sin(a) ** .7) for a in arc] + s[2:]
        # The middle three points carry the pleats.
        return [(a, b - (dip if abs(a) < .075 else dip * .7 if abs(a) < w / 2 - .08 and b > back + .02 else 0)) for a, b in s]
    parts = []
    secs = []
    n = 17
    for i in range(n):
        t = i / (n - 1)
        y = -.225 + .515 * t
        z = .262 + .060 * t ** 1.4 - .022 * max(0, (t - .86) / .14) ** 2
        k = .90 if i in (0, n - 1) else 1.0
        dip = .0055 if i in (3, 5, 7, 9, 11, 13) else 0.0
        secs.append([(x0 + a * k, y, z + b * k) for a, b in pleated(.515, -.085, .098, .034, dip)])
    cushion = loft("cushion", secs, [M["leather"]], caps=True, sharp_angle=None)
    b0, top = Vector((x0, -.195, .275)), Vector((x0, -.497, .950))
    axis = (top - b0).normalized()
    fwd = Vector((0, axis.z, -axis.y))
    secs = []
    for i, s in enumerate([.045 * i for i in range(21)] + [.93, .955, .975, .99, 1.0]):
        w = .520 - .045 * s - .215 * smoothstep(.70, .84, s) - .045 * smoothstep(.93, 1.0, s)
        side = .118 * (1 - .30 * s) * (1 - .62 * smoothstep(.70, .84, s))
        mid = .034 + .020 * smoothstep(.80, .90, s)
        k = .86 if i == 0 else math.sqrt(max(.10, 1 - (max(0, s - .90) / .10) ** 2))        # its top a dome
        dip = .0055 if i in (3, 5, 7, 9, 11, 13) else 0.0
        p = b0 + (top - b0) * s
        secs.append([p + Vector((a * k, 0, 0)) + fwd * (b * k) for a, b in pleated(w, -.066, side, mid, dip, True)])
    back = loft("seat_back", secs, [M["leather"]], caps=True, sharp_angle=None)
    for o in (cushion, back):
        # Leather is soft: the pleats, seams and undersides lie in their own shade.
        shade_ = [1.0] * len(o.data.vertices)
        for v in o.data.vertices:
            q = v.co
            if o is back:
                shade_[v.index] = .55 + .45 * smoothstep(-.075, .0, (q - b0).dot(fwd))
        tint(o, shade_)
    parts += [cushion, back]
    # Seams along the bolsters, stitched.
    for s in (-1, 1):
        run = [Vector((x0 + s * .152, -.205 + .47 * i / 10, .262 + .060 * ((i / 10 * .47 + .02) / .515) ** 1.4 + .060)) for i in range(11)]
        parts.append(tint(stitches(run, [(-s * .5, 0, 1)] * len(run), M["dash"]), .8))
        run = []
        for i in range(11):
            t = .06 + .60 * i / 10
            run.append(b0 + (top - b0) * t + Vector((s * (.153 - .012 * t), 0, 0)) + fwd * (.0605 - .012 * t))
        parts.append(tint(stitches(run, [fwd + Vector((-s * .5, 0, 0))] * len(run), M["dash"]), .8))
    return parts


def floor(M):
    prof = [(-.77, .175), (-.20, .165), (-.135, .20), (.135, .20), (.20, .165), (.77, .175)]
    secs = []
    for i in range(10):
        y = WALL + (1.05 - WALL) * i / 9
        rise = 0.0 if y < .83 else (y - .83) / .22 * .26             # the toe board up to the firewall
        narrow = 1.0 if y < .80 else .72                             # between the front wheel wells
        secs.append([(x * narrow, y, z + rise) for x, z in prof])
    parts = [tint(loft("floor", secs, [M["lining"]], closed=False, flip=True), .55),
             tint(prism(rounded_rect(1.1, .30, .02, 1), (0, 1.045, .56), X, Z, Y, .01, "firewall", [M["lining"]]), .35)]
    for s in (-1, 1):                                                # mats
        parts.append(tint(prism(rounded_rect(.42, .60, .04, 2), (s * .43, .48, .182), X, Y, Z, .006, "mat", [M["lining"]]), .8))
    return parts


def bulkhead(shape, M):
    """The carpeted wall behind the seats and the upright window over it into the engine's bay."""
    lean = lambda z: WALL - .022 + .118 * (z - .822) / .262           # the window leans in to meet the roof
    parts = [tint(prism(rounded_rect(1.46, .64, .04, 2), (0, WALL - .012, .490), X, Z, Y, .012, "bulkhead", [M["lining"]]), .7),
             tint(prism(rounded_rect(1.26, .10, .02, 2), (0, WALL + .034, .806), X, Y, Z, .010, "shelf", [M["dash"]]), 1.0)]
    outline = [(-.590, .822), (.590, .822), (.548, .92), (.480, 1.010), (.405, 1.066), (-.405, 1.066), (-.480, 1.010), (-.548, .92)]
    # One pane facing the engine, away from the driver, as the game draws glass: its outside
    # reflects, its inside is a faint tint.
    parts.append(tint(mesh_object("rear_window", [(a, lean(z), z) for a, z in outline], [tuple(range(len(outline)))], [M["glass"]], smooth=False), 1.0))
    parts.append(tint(loft("window_frame", [[(a * k, lean(.94 + (z - .94) * k) + .010 + d, .94 + (z - .94) * k) for a, z in outline] for d, k in ((-.012, 1.0), (.010, 1.0), (.014, .985), (.010, .965), (-.012, .960))],
                           [M["dash"]], sharp_angle=40), .8))
    # The wall goes on over the window and beside it, up to the canopy.
    top = lambda x: shape.top(x, -.505)[0] - Vector((0, 0, .012))
    parts.append(tint(sheet("header", lambda x, k: (Vector((x, lean(1.058) + .012, 1.058)).lerp(top(x), k), (0, 1, -.6)),
                            [-.47, -.40, -.2, 0, .2, .40, .47], [0, 1], [M["dash"]]), .7))
    for s in (-1, 1):
        zs = [.822, .87, .92, .968, 1.010, 1.040, 1.064]
        glass = [.590, .570, .548, .514, .480, .440, .405]
        out = [min(shape.side(lean(z) + .012, z)[0].x - .012, .70) for z in zs]
        parts.append(tint(sheet("corner", lambda k, i, s=s: ((s * (glass[int(i)] - .012 + (out[int(i)] - glass[int(i)] + .012) * k), lean(zs[int(i)]) + .012, zs[int(i)]), (0, 1, 0)),
                                [0, 1], range(7), [M["dash"]]), .7))
    return parts


def engine_bay(M):
    """What shows through the hatch: a ribbed cover, the intake with its runners, a brace across
    and black walls."""
    parts = [tint(prism(rounded_rect(1.16, .62, .05, 2), (0, -.985, .560), X, Y, Z, .01, "bay_floor", [M["plastic"]]), .15)]
    for s in (-1, 1):
        parts.append(tint(sheet("bay_side", lambda y, z, s=s: ((s * (.70 - .16 * (z - .5)), y, z), (-s, 0, 0)), [-1.30, -.66], [.55, .84], [M["plastic"]]), .15))
    parts.append(tint(sheet("bay_end", lambda x, z: ((x, -1.30 + .10 * (z < .6), z - .05 * (z > .6 and abs(x) > .5)), (0, 1, .2)),
                            [-.66, -.5, .5, .66], [.55, .842], [M["plastic"]]), .15))
    cover = []
    for y, k in ((-1.215, .90), (-1.205, 1.0), (-.80, 1.0), (-.790, .90)):
        cover.append([(x * k, y, .735 + z * k - .060 * smoothstep(-1.0, -1.22, y)) for x, z in rounded_rect(.500, .110, .035, 4)])
    parts.append(tint(loft("cover", cover, [M["plastic"]], caps=True, sharp_angle=50), .55))
    for i in range(6):
        x = -.150 + .060 * i
        rib = [[(x + a, y, .7955 - .060 * smoothstep(-1.0, -1.22, y) + b) for a, b in ((-.011, -.006), (-.008, .007), (.008, .007), (.011, -.006))] for y in (-1.19, -1.08, -.96, -.82)]
        parts.append(tint(loft("rib", rib, [M["metal"]], caps=True, sharp_angle=35), .75))
    for s in (-1, 1):
        parts.append(tint(loft("cam_cover", [[(s * .345 + x * k, y, .690 + z * k) for x, z in rounded_rect(.130, .080, .025, 3)] for y, k in ((-1.20, .9), (-1.19, 1), (-.80, 1), (-.79, .9))],
                               [M["metal"]], caps=True, sharp_angle=50), .30))
    brace = [Vector((x, -.735 - .05 * abs(x / .62) ** 2, .845 - .030 * abs(x / .62) ** 4)) for x in (-.62, -.4, -.2, 0, .2, .4, .62)]
    parts.append(tint(loft("brace", [[p + Vector((0, a, b)) for a, b in rounded_rect(.030, .018, .007, 2)] for p in brace], [M["plastic"]], caps=True, sharp_angle=50), .3))
    return parts


def build(shape, bare, M):
    side = door_card(M)
    side += [mirror_x(o, o.name + "_l") for o in side]
    return [lining(shape, bare, M)] + side + floor(M) + bulkhead(shape, M) + engine_bay(M) + seat(EYE.x, M) + seat(-EYE.x, M)
