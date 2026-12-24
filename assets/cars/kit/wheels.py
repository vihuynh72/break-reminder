"""Wheels and brakes for every car: one tire, five rims, a hub with nuts and cap, disc and caliper.

    fit(M, **WHEELS) -> (the four wheel nodes, calipers for the body)

WHEELS has the sizes `front` and `rear`, the axles' places `axle_f` and `axle_r`, the `design` and how
many `nuts` hold it. A size is a dict: `half_track`, `width` and `radius` of the tire, `rim`, the rim's
nominal radius, and `disc`, the brake disc's if it is not a sports car's usual share of it, all in
meters. A design is a table of openings in `DESIGNS`, in shares of the rim's radius, so each fits any
size. Run by itself this writes every design as a rim of its own, 17 inches by 8, to
kit/rims/<design>.glb:

    blender -b -P assets/cars/kit/wheels.py

A wheel is built for the car's right side in its own frame: it turns about x, its outside at +x. Its
pieces are told apart by material: `rubber` is the tire, `brake_disc` the disc and its shield, and
`rim` and `rim_lip` are all of the rim, its nuts and its cap.
"""
import math
import os
import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
if __name__ == "__main__":
    sys.path.insert(0, os.path.dirname(HERE))
    sys.dont_write_bytecode = True

from kit import ao  # noqa: E402
from kit.common import join, lathe, loft, mat, mesh_object, mirror_x, shade, tint, tri_count  # noqa: E402

# The rim's flange stands this far over its nominal radius, and this far in from the tire's side.
FLANGE, INSET = 0.0165, 0.0045
# Where the hub's face lies out from the wheel's middle, and the outer face of the disc, m.
HUB, DISC = 0.050, 0.008
BEVEL = 0.0022

# Each design: `spokes`, how often its openings repeat round the rim; `openings`, for each the place
# in that repeat (0 to 1), where along the radius it starts and ends, its half width at even steps
# along the way, how long its rounded ends are, and how far round it is swept, rad; `dish`, how the
# face comes forward from the hub to the lip: 1 straight, more late; `step`, how deep the face's
# edge lies under the lip, m; `thick`, the spokes' depth, m; `relief`, (place across a spoke,
# height, m) pairs. `lip` is there if the lip is polished, `bolts` how many hold it.
DESIGNS = {
    # Five broad blades with a channel down each.
    "star": dict(spokes=5, openings=[dict(at=0.5, ends=(0.375, 0.935), half=(0.085, 0.20, 0.295, 0.37, 0.425),
                                          round=(0.10, 0.12), sweep=0.0)],
                 dish=1.35, step=0.012, thick=0.034,
                 relief=((0.25, 0.0), (0.33, -0.006), (0.67, -0.006), (0.75, 0.0))),
    # Six pairs of thin blades that part towards the lip, dished deep.
    "twin": dict(spokes=6, openings=[dict(at=0.0, ends=(0.37, 0.94), half=(0.06, 0.13, 0.185, 0.23, 0.265),
                                          round=(0.09, 0.08), sweep=0.0),
                                     dict(at=0.5, ends=(0.47, 0.94), half=(0.022, 0.04, 0.062, 0.08, 0.092),
                                          round=(0.05, 0.08), sweep=0.0)],
                 dish=1.7, step=0.007, thick=0.032, relief=()),
    # Sixteen swept vanes, like a fan's, round a wide flat hub.
    "turbine": dict(spokes=16, openings=[dict(at=0.5, ends=(0.44, 0.925), half=(0.036, 0.062, 0.085, 0.105, 0.12),
                                              round=(0.05, 0.075), sweep=0.42)],
                    dish=1.0, step=0.010, thick=0.026, relief=()),
    # Eight slim round spokes behind a deep polished lip.
    "club": dict(spokes=8, openings=[dict(at=0.5, ends=(0.385, 0.90), half=(0.075, 0.14, 0.20, 0.25, 0.285),
                                          round=(0.07, 0.10), sweep=0.0)],
                 dish=0.9, step=0.024, thick=0.024, relief=((0.3, 0.0028), (0.7, 0.0028)), lip=True),
    # Ten forked spokes that meet their neighbours at the lip, which is bolted on.
    "lace": dict(spokes=10, openings=[dict(at=0.0, ends=(0.365, 0.935), half=(0.07, 0.10, 0.115, 0.095, 0.06),
                                           round=(0.06, 0.05), sweep=0.0),
                                      dict(at=0.5, ends=(0.58, 0.935), half=(0.02, 0.055, 0.092, 0.125, 0.15),
                                           round=(0.05, 0.05), sweep=0.0)],
                 dish=1.1, step=0.030, thick=0.022, relief=(), lip=True, bolts=20),
}


# ---- the tire ------------------------------------------------------------------------

def tire(name, size, M, segments=48, tread=True):
    """A tire with a flat tread between square shoulders, three grooves round it and slots across
    its shoulders, a step where the tread's rubber ends and a ridge that guards the rim."""
    R, h, b = size["radius"], size["width"] / 2, size["rim"]
    high = R - b
    # A low tire is square and stands on a wide tread; a tall one is rounder.
    low = max(0.0, min(1.0, (0.62 - high / size["width"]) / 0.2))
    t = h * (0.79 + 0.07 * low)
    ridge = 0.003 * low
    # (radius, across, how light) from the bead on the inside, over the tread, to the outer one.
    side = [(b + 0.010, h - 0.010, 0.22), (b + 0.5 * high, h, 0.34), (R - 0.016, t + 0.55 * (h - t), 0.38)]
    prof = [(r, -x, k) for r, x, k in side] + [(R - 0.003, -t, 0.58)]
    if tread:
        for x in (-0.46 * t, 0.0, 0.46 * t):
            top = R - 0.003 * (x / t) ** 2
            prof += [(top, x - 0.0058, 0.6), (top - 0.007, x, 0.1), (top, x + 0.0058, 0.6)]
    prof += [(R - 0.003, t, 0.58), (R - 0.016, t + 0.55 * (h - t), 0.4)]
    if tread:
        prof += [(R - 0.0162, t + 0.55 * (h - t) + 0.0022, 1.0), (R - 0.0195, t + 0.55 * (h - t) + 0.0030, 0.95),
                 (R - 0.0215, t + 0.62 * (h - t), 0.34)]
    prof += [(b + 0.5 * high, h, 0.34), (b + 0.029, h - 0.0005 + 0.5 * ridge, 0.32),
             (b + 0.024, h + ridge, 0.62), (b + 0.010, h - 0.010, 0.22)]
    ob = lathe(name, [p[:2] for p in prof], segments, [M["rubber"]], sharp_angle=38, tints=[p[2] for p in prof])
    if not tread:
        return ob
    # The slots: dark strips a hair over the shoulder blocks, slanted, from the outer grooves out,
    # one in the middle of each of the tire's flat facets, which lie a little inside its circle.
    verts, faces = [], []
    flat = math.cos(math.pi / segments)
    for sx in (-1, 1):
        line = [(R - 0.003 * 0.27, 0.52 * t), (R - 0.0028, t + 0.0003), (R - 0.0150, t + 0.55 * (h - t) + 0.0005)]
        for p in range(segments):
            base = len(verts)
            turn = 2 * math.pi * (p + 0.5) / segments
            for (r, x), lean in zip(line, (-0.010, 0.0, 0.003)):
                for wide in (-0.0017, 0.0017):
                    a = lean * sx + wide
                    c, q = r * flat + 0.0005, turn
                    verts.append((sx * x, c * math.cos(q) - a * math.sin(q), c * math.sin(q) + a * math.cos(q)))
            for i in (0, 2):
                f = (base + i, base + i + 1, base + i + 3, base + i + 2)
                faces.append(f if sx < 0 else f[::-1])
    slots = tint(mesh_object(name + "_slots", verts, faces, [M["rubber"]], smooth=False), 0.08)
    return join(name, [ob, slots])


# ---- the rim ---------------------------------------------------------------------------

def _opening(o, r):
    """Half the width of opening o at radius r and how far along it r lies, or None outside it."""
    r0, r1 = o["ends"]
    if not r0 - 1e-9 <= r <= r1 + 1e-9:
        return None
    way = (r - r0) / (r1 - r0)
    half = o["half"]
    i = min(int(way * (len(half) - 1)), len(half) - 2)
    f = way * (len(half) - 1) - i
    wide = half[i] * (1 - f) + half[i + 1] * f
    for end, inwards in ((o["round"][0], r - r0), (o["round"][1], r1 - r)):
        if inwards < end:
            s = min(1.0, 1 - inwards / end)
            wide *= max(0.0, 1 - s ** 2.3) ** (1 / 2.3)
    return wide


def _rings(d, inner, outer, bevel, fine):
    """The radii the face is drawn at: close together where the openings' ends turn."""
    few = d["spokes"] * len(d["openings"]) <= 8
    turns = ((0.0, 0.34, 0.62, 0.84, 0.97, 1.0) if few else (0.0, 0.52, 0.87, 1.0)) if fine else (0.0, 0.7, 1.0)
    at = {inner, outer}
    for o in d["openings"]:
        (r0, r1), (e0, e1) = o["ends"], o["round"]
        at |= {r0 - bevel, r1 + bevel}
        at |= {r0 + e0 * (1 - s) for s in turns} | {r1 - e1 * (1 - s) for s in turns}
        if few:
            at |= {(r0 + e0 + r1 - e1) / 2}
    out = []
    for r in sorted(at):
        if not out or r - out[-1] > 1e-6:
            out.append(r)
    return [r for r in out if inner <= r <= outer]


def face(name, b, lip, d, M, fine=True):
    """The spoked face, from the hub's pad out to the barrel: spokes between the design's openings,
    each a strip drawn ring by ring from one opening's wall over its bevelled edge and the spoke's
    relief to the next one's wall."""
    n, relief = d["spokes"], d["relief"] if fine else ()
    bevel = BEVEL if fine else 0.0
    inner, outer = PAD / b, 0.985
    rings = _rings(d, inner, outer, bevel / b, fine)
    hub, rim = HUB, lip - d["step"]
    around = sorted(((k + o["at"]) / n, o) for k in range(n) for o in d["openings"])
    around.sort(key=lambda a: a[0])
    verts, faces, light = [], [], []
    for i, (turn, left) in enumerate(around):
        turn2, right = around[(i + 1) % len(around)]
        turn2 += i + 1 == len(around)
        rows = []
        for r in rings:
            f = max(0.0, (r - inner) / (outer - inner))
            x = hub + (rim - hub) * f ** d["dish"]
            m = r * b
            edge = []
            for turned, o, out in ((turn, left, 1), (turn2, right, -1)):
                (r0, r1), wide = o["ends"], _opening(o, r)
                way = min(1.0, max(0.0, (r - r0) / (r1 - r0)))
                a = 2 * math.pi * turned + o["sweep"] * way + out * (wide or 0.0) / r
                edge.append((a, a + out * bevel / m * (wide is not None), wide is not None))
            (a0, e0, open0), (a1, e1, open1) = edge
            # The relief fades out where the spoke runs into the hub and the lip.
            deep = min(1.0, max(0.0, min(f / 0.22 - 0.3, (1 - f) / 0.10)))
            row = [(a0, x - d["thick"] * open0, 0.30 if open0 else 1.0), (a0, x - bevel * open0, 0.62 if open0 else 1.0),
                   (e0, x, 1.0)]
            row += [(e0 + (e1 - e0) * s, x + z * deep, 1.0 if z >= 0 else 0.8) for s, z in relief]
            row += [(e1, x, 1.0), (a1, x - bevel * open1, 0.62 if open1 else 1.0),
                    (a1, x - d["thick"] * open1, 0.30 if open1 else 1.0)]
            if r in (rings[0], rings[-1]):
                # Evenly round the circle, so that no light shows between it and the pad or the lip.
                row = [(a0 + (a1 - a0) * k / (len(row) - 1), x, 1.0) for k in range(len(row))]
            rows.append([(z, m * math.cos(a), m * math.sin(a), k) for a, z, k in row])
        w, base = len(rows[0]), len(verts)
        for row in rows:
            verts += [p[:3] for p in row]
            light += [p[3] for p in row]
        for j in range(len(rows) - 1):
            for k in range(w - 1):
                q = base + j * w + k
                faces.append((q, q + w, q + w + 1, q + 1))
    ob = mesh_object(name, verts, faces, [M["rim"]], smooth=False)
    tint(ob, light)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=2e-5)
    bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=2e-5)
    bm.to_mesh(ob.data)
    bm.free()
    shade(ob, 34)
    return ob


PAD = 0.069        # radius of the flat pad the nuts sit on, m
CAP = 0.029        # and of the cap in its middle


def hub(name, b, M, nuts=5, fine=True):
    """The pad with its nuts, each in a dark seat, and the cap over the axle."""
    circle = 0.05715 if nuts > 4 else 0.050
    pad = [(PAD + 0.0004, HUB - 0.0004), (CAP, HUB)] if fine else [(PAD + 0.0004, HUB - 0.0004), (0.0, HUB)]
    parts = [lathe(name, pad, 30 if fine else 16, [M["rim"]], tints=[1.0, 0.9])]
    if fine:
        parts.append(lathe(name + "_cap", [(CAP, HUB - 0.0005), (CAP, HUB + 0.0045), (CAP - 0.0025, HUB + 0.0065),
                                           (CAP - 0.007, HUB + 0.0058), (0.0, HUB + 0.0085)], 24, [M["rim"]],
                           sharp_angle=30, tints=[0.3, 0.8, 1.0, 0.55, 0.8]))
    for k in range(nuts):
        a = 2 * math.pi * (k + 0.5) / nuts
        at = Matrix.Translation((HUB, circle * math.cos(a), circle * math.sin(a)))
        seat = lathe(name + "_seat", [(0.0108, 0.0006), (0.0, 0.0006)], 10 if fine else 6, [M["rim"]], smooth=False, tints=[0.18, 0.18])
        seat.data.transform(at)
        parts.append(seat)
        if fine:
            nut = lathe(name + "_nut", [(0.0082, 0.0005), (0.0082, 0.011), (0.0062, 0.0135), (0.0, 0.0135)], 6,
                        [M["rim"]], smooth=False, tints=[0.5, 1.0, 1.0, 1.0])
            nut.data.transform(at)
            parts.append(nut)
    return parts


def barrel(name, size, d, M, segments=32, fine=True):
    """The rim's lip, rolled over the tire's bead, and the barrel behind the face."""
    b, h = size["rim"], size["width"] / 2
    lip = h - INSET
    edge = lip - d["step"]
    metal = M["rim_lip"] if d.get("lip") else M["rim"]
    if fine:
        out = [(b + FLANGE - 0.001, lip - 0.012, 0.6), (b + FLANGE, lip - 0.003, 1.0), (b + FLANGE - 0.0030, lip, 1.0),
               (b + 0.0060, lip, 1.0), (0.980 * b, lip - 0.0045, 0.9), (0.970 * b, edge - 0.006, 0.7)]
    else:
        out = [(b + FLANGE, lip - 0.010, 0.8), (b + FLANGE, lip, 1.0), (b + 0.004, lip, 1.0), (0.970 * b, edge - 0.006, 0.75)]
    parts = [lathe(name, [p[:2] for p in out], 2 * segments if fine else segments, [metal], sharp_angle=40,
                   tints=[p[2] for p in out])]
    # Seen through the openings: the inside of the barrel, back to its inner flange.
    back = [(0.975 * b, edge - 0.6 * d["thick"], 0.55), (0.95 * b, -0.2 * h, 0.4), (0.95 * b, -h + 0.016, 0.3)]
    parts.append(lathe(name + "_in", [p[:2] for p in back], segments, [M["rim"]], sharp_angle=40,
                       tints=[p[2] for p in back]))
    for k in range(d.get("bolts", 0) if fine else 0):
        a = 2 * math.pi * k / d["bolts"]
        r = 0.945 * b
        x = HUB + (edge - HUB) * ((0.945 - PAD / b) / (0.985 - PAD / b)) ** d["dish"]
        bolt = lathe(name + "_bolt", [(0.0040, -0.001), (0.0040, 0.0035), (0.0, 0.0045)], 6, [M["rim_lip"]], smooth=False,
                     tints=[0.4, 1.0, 1.0])
        bolt.data.transform(Matrix.Translation((x, r * math.cos(a), r * math.sin(a))))
        parts.append(bolt)
    return parts


def rim(name, size, design, M, nuts=5, segments=32, fine=True):
    d = DESIGNS[design]
    b, lip = size["rim"], size["width"] / 2 - INSET
    return [face(name, b, lip, d, M, fine)] + hub(name + "_hub", b, M, nuts, fine) + barrel(name + "_lip", size, d, M,
                                                                                         segments, fine)


# ---- the brakes ------------------------------------------------------------------------

def _disc(size):
    return size.get("disc", 0.74 * size["rim"])


def disc(name, size, M, segments=32, fine=True):
    """A vented disc on its hat, drilled, with the dark gap of its vanes round the edge; and behind
    it the shield that closes the wheel from inside."""
    R = _disc(size)
    thick = 0.028 if R > 0.13 else 0.020
    hat = min(0.60 * R, 0.092)
    # Inwards over the edge and the face to the hat: the outside is on the path's left.
    prof = [(R, DISC - thick, 0.6)]
    if fine:
        prof += [(R, DISC - 0.68 * thick, 0.8), (R - 0.004, DISC - 0.66 * thick, 0.1), (R - 0.004, DISC - 0.34 * thick, 0.1),
                 (R, DISC - 0.32 * thick, 0.8), (R, DISC - 0.0015, 0.9)]
    prof += [(R - 0.0015, DISC, 1.0), (hat + 0.002, DISC, 0.9), (hat, DISC, 0.4), (PAD - 0.004, HUB - 0.024, 0.4)]
    parts = [lathe(name, [p[:2] for p in prof], segments, [M["brake"]], sharp_angle=40, tints=[p[2] for p in prof])]
    if fine:
        verts, faces = [], []
        for k in range(24):
            a = 2 * math.pi * k / 24
            r = hat + (R - hat) * (0.24, 0.5, 0.76)[k % 3]
            base = len(verts)
            verts += [(DISC + 0.0005, r * math.cos(a) + 0.0030 * math.cos(c), r * math.sin(a) + 0.0030 * math.sin(c))
                      for c in (2 * math.pi * j / 6 for j in range(6))]
            faces.append(tuple(range(base, base + 6)))
        parts.append(tint(mesh_object(name + "_holes", verts, faces, [M["brake"]], smooth=False), 0.08))
    shield = [(0.0, -0.034), (0.93 * size["rim"], -0.034)]
    parts.append(lathe(name + "_shield", shield, 16, [M["brake"]], smooth=False, tints=[0.16, 0.1]))
    return parts


def caliper(size, M, x, y):
    """The caliper over the back of the disc, fixed to the body: a bevelled block with its pistons'
    bosses on the face, and the opening in its bridge that shows the pads."""
    R, rd, side = size["radius"], _disc(size), 1 if x > 0 else -1
    big = rd > 0.13
    lo, hi, out, back = 0.60 * rd, rd + (0.017 if big else 0.012), DISC + (0.029 if big else 0.023), DISC - 0.052
    span = math.radians(37 if big else 30)
    secs = []
    for s in (-1.0, -0.88, -0.45, 0.0, 0.45, 0.88, 1.0):
        end = max(0.0, (abs(s) - 0.45) / 0.55) ** 2
        top, face_ = hi - 0.010 * end, out - 0.009 * end
        a = math.pi + s * span
        loop = [(lo, back), (lo, face_ - 0.008), (lo + 0.008, face_), (top - 0.014, face_), (top, face_ - 0.012),
                (top, back + 0.008), (top - 0.008, back)]
        secs.append([(z, r * math.cos(a), r * math.sin(a)) for r, z in loop])
    parts = [loft("caliper", secs, [M["caliper"]], caps=True, sharp_angle=30)]
    mid = (lo + hi) / 2 - 0.002
    for s in (-0.46, 0.46):
        a = math.pi + s * span
        boss = lathe("caliper_boss", [(0.0175, 0.0), (0.0165, 0.0035), (0.0115, 0.0035), (0.0105, 0.0015), (0.0, 0.0015)], 14,
                     [M["caliper"]], sharp_angle=30)
        boss.data.transform(Matrix.Translation((out - 0.0003, mid * math.cos(a), mid * math.sin(a))))
        parts.append(boss)
    pads = [(DISC + 0.012, -0.24), (DISC + 0.012, 0.24), (back + 0.014, 0.24), (back + 0.014, -0.24)]
    dark = mesh_object("caliper_pads", [(z, (hi + 0.0005) * math.cos(math.pi + q * span),
                                         (hi + 0.0005) * math.sin(math.pi + q * span)) for z, q in pads],
                       [(0, 1, 2, 3)], [M["trim"]], smooth=False)
    if dark.data.polygons[0].normal.y > 0:
        dark.data.flip_normals()
    ob = join("caliper", parts + [dark])
    if side < 0:
        ob = _mirrored(ob)
    ob.data.transform(Matrix.Translation((x, y, R)))
    return ob


def _mirrored(ob):
    """The part for the car's other side, in its place."""
    left = mirror_x(ob, ob.name)
    bpy.data.objects.remove(ob)
    return left


# ---- together ------------------------------------------------------------------------------

def materials(M, color="#a9acb0", rough=0.30, caliper="#8a1010"):
    """The wheels' own materials, added to the car's: one metal for the rim, a polished one for the
    lips that want it."""
    M["rubber"] = mat("rubber", "#434344", rough=0.88, specular=0.25)
    M["rim"] = mat("rim", color, metallic=1.0, rough=rough)
    M["rim_lip"] = mat("rim_lip", "#d2d4d6", metallic=1.0, rough=0.14)
    M["brake"] = mat("brake_disc", "#8e9093", metallic=0.35, rough=0.45)
    M["caliper"] = mat("caliper", caliper, rough=0.38)
    return M


def wheel(name, size, design, M, nuts=5, fine=True):
    """One wheel for the right side, its shading baked in: it turns, so only its own shade is. One not
    `fine` has a quarter of the triangles."""
    parts = [tire(name, size, M, 48 if fine else 24, tread=fine)]
    parts += rim(name + "_rim", size, design, M, nuts, 32 if fine else 24, fine)
    ob = join(name, parts + disc(name + "_disc", size, M, 32 if fine else 16, fine))
    # Far off, out of reach of everything else's shade.
    ob.location = (0, 0, 100)
    ao.bake([name], distance=0.12, floor=0.25)
    return ob


def fit(M, front, rear, axle_f, axle_r, design, nuts=5):
    """(the car's four wheel nodes, its calipers for the body)"""
    wheels, calipers = [], []
    for name, size, y in (("wheel_f", front, axle_f), ("wheel_r", rear, axle_r)):
        right = wheel(name + "r", size, design, M, nuts)
        left = mirror_x(right, name + "l")
        for ob, x in ((left, -size["half_track"]), (right, size["half_track"])):
            ob.location = (x, y, size["radius"])
            # What a rim from kit/rims has to be scaled to.
            ob["rim_radius"], ob["rim_width"] = size["rim"], size["width"] - 2 * INSET
            wheels.append(ob)
            calipers.append(caliper(size, M, x, y))
    return wheels, calipers


def main():
    """Every design as a rim of its own."""
    from kit import scene
    size = dict(width=0.235, rim=17 * 0.0254 / 2, radius=0.3217)
    os.makedirs(os.path.join(HERE, "rims"), exist_ok=True)
    for design in DESIGNS:
        scene.start()
        M = materials({})
        ob = join("rim", rim("rim", size, design, M))
        ob["rim_radius"], ob["rim_width"] = size["rim"], size["width"] - 2 * INSET
        ob.location = (0, 0, 100)
        ao.bake(["rim"], distance=0.12, floor=0.25)
        ob.location = (0, 0, 0)
        print(design, tri_count(ob), "triangles")
        scene.export(os.path.join(HERE, "rims", design + ".glb"))


if __name__ == "__main__":
    main()
