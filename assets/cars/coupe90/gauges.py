"""The three-dial cluster: faces with ticks and numerals, the hood, and the needles.

Each needle node has its origin on the pivot and points at zero. In the glTF
the node's local +Z points out of the dial towards the driver, so a reading
turns the needle by -(value - min) / (max - min) * sweep about local Z
(clockwise as the driver sees it). min, max and sweep_deg are in the
needle's extras.
"""
import math

from mathutils import Matrix, Vector

from common import EYE, join, lathe, loft, mesh_object, prism, rounded_rect, text_mesh
from wheels import outward

TILT = math.radians(20)            # dial faces lean back towards the eye
TACH = Vector((EYE.x, 0.085, 0.742))   # seen through the wheel, just under the rim
FRAME = Matrix.Rotation(-TILT, 4, "X")
U, V = FRAME.col[0].xyz, FRAME.col[2].xyz          # right and up on the dial face

DIALS = [
    dict(node="needle_tach", at=(0, 0), r=0.058, lo=0, hi=8, sweep=270, minor=0.5, major=1,
         labels=[(v, str(v)) for v in range(9)], red=6.8, text="x1000 r/min", size=0.0115),
    dict(node="needle_speed", at=(0.148, -0.012), r=0.050, lo=0, hi=180, sweep=270, minor=10, major=20,
         labels=[(v, str(v)) for v in range(0, 181, 20)], red=None, text="MPH", size=0.0068),
    dict(node="needle_boost", at=(-0.148, -0.012), r=0.042, lo=-1, hi=1, sweep=240, minor=0.2, major=1,
         labels=[(-1, "-1"), (0, "0"), (1, "+1")], red=None, text="BOOST", size=0.008),
]


def angle(d, value):
    """Clockwise from straight up, as the driver sees it."""
    return math.radians(-d["sweep"] / 2 + d["sweep"] * (value - d["lo"]) / (d["hi"] - d["lo"]))


def radial(phi):
    return Vector((math.sin(phi), 0, math.cos(phi))), Vector((math.cos(phi), 0, -math.sin(phi)))


def quads(name, items, material, y):
    """items: (phi, r0, r1, half width at r0, half width at r1) cards in the dial plane."""
    verts, faces = [], []
    for phi, r0, r1, w0, w1 in items:
        e, t = radial(phi)
        b = len(verts)
        verts += [e * r0 - t * w0, e * r0 + t * w0, e * r1 + t * w1, e * r1 - t * w1]
        faces.append((b, b + 1, b + 2, b + 3))
    for v in verts:
        v.y = y
    faces = outward(verts, faces, lambda i: Vector((0, 1, 0)))
    return mesh_object(name, verts, faces, [material], smooth=False)


def dial(d, M):
    r = d["r"]
    parts = [lathe("dial_face", [(0, 0), (r, 0)], 48, [M["dial"]], axis="Y", smooth=False),
             lathe("dial_bezel", [(r, 0), (r + 0.003, -0.004), (r + 0.007, -0.006), (r + 0.011, -0.003),
                                  (r + 0.012, 0.012)], 48, [M["satin"]], axis="Y")]
    ticks, v = [], d["lo"]
    while v <= d["hi"] + 1e-6:
        major = abs(v / d["major"] - round(v / d["major"])) < 1e-6
        ticks.append((angle(d, v), r * (0.80 if major else 0.87), r * 0.97,
                      0.0011 if major else 0.0006, 0.0011 if major else 0.0006))
        v += d["minor"]
    parts.append(quads("ticks", ticks, M["marking"], -0.0006))
    if d["red"] is not None:
        a0, a1 = angle(d, d["red"]), angle(d, d["hi"])
        step = (a1 - a0) / 12
        arc = [(a0 + step * (i + 0.5), r * 0.90, r * 0.97, r * 0.90 * step * 0.53, r * 0.97 * step * 0.53)
               for i in range(12)]
        parts.append(quads("redline", arc, M["redline"], -0.0004))
    for value, label in d["labels"]:
        e, _ = radial(angle(d, value))
        t = text_mesh("num", label, d["size"], [M["marking"]])
        t.data.transform(Matrix.Translation(e * r * 0.64 + Vector((0, -0.0008, 0))))
        parts.append(t)
    t = text_mesh("label", d["text"], r * 0.11, [M["marking"]])
    t.data.transform(Matrix.Translation((0, -0.0008, -r * 0.42)))
    parts.append(t)
    parts.append(lathe("pivot_cap", [(0, -0.008), (0.0055, -0.008), (0.0065, -0.006)], 16, [M["satin"]], axis="Y"))
    return join("dial", parts)


def needle(d, M, centre):
    e, t = radial(angle(d, d["lo"]))
    r = d["r"]
    verts = [e * -0.012 - t * 0.0026, e * -0.012 + t * 0.0026, e * r * 0.9 + t * 0.0009, e * r * 0.9 - t * 0.0009]
    for v in verts:
        v.y = -0.0045
    ob = mesh_object(d["node"], verts, [(0, 1, 2, 3)], [M["needle"]], smooth=False)
    ob.matrix_world = Matrix.Translation(centre) @ FRAME
    ob["min"], ob["max"], ob["sweep_deg"] = d["lo"], d["hi"], d["sweep"]
    return ob


def hood(M):
    """Cluster backing panel and the visor over the dials, in dial coordinates."""
    panel = prism(rounded_rect(0.45, 0.16, 0.05), (0, 0.010, -0.008), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.006,
                  "cluster_panel", [M["dash"]])
    prof = [(0.012, 0.078), (-0.02, 0.100), (-0.06, 0.107), (-0.098, 0.095), (-0.094, 0.084),
            (-0.058, 0.093), (-0.022, 0.088), (0.0, 0.072)]
    secs = []
    for i in range(13):
        x = -0.245 + 0.49 * i / 12
        drop = 0.025 * (abs(x) / 0.245) ** 4          # visor ends curl down at the sides
        secs.append([(x, y, z - drop) for y, z in prof])
    visor = loft("visor", secs, [M["dash"]], caps=True, sharp_angle=50)
    return join("cluster", [panel, visor])


def build(M):
    """(interior parts, needle nodes by name)"""
    parts, needles = [hood(M)], {}
    for d in DIALS:
        c = TACH + U * d["at"][0] + V * d["at"][1]
        dl = dial(d, M)
        dl.data.transform(Matrix.Translation(c) @ FRAME)
        parts.append(dl)
        needles[d["node"]] = needle(d, M, c)
    parts[0].data.transform(Matrix.Translation(TACH) @ FRAME)
    return parts, needles
