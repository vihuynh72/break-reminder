"""The gauge cluster: speedometer and rev counter side by side, a pair of
small dials at each end, all under one hood.

Dials are drawn by the kit's gauges.dial. The speedometer's and rev
counter's needles are nodes the game turns (see kit/gauges.py for the
axes); the small dials' needles are fixed.
"""
import math

from mathutils import Matrix, Vector

from kit.common import join, loft, mesh_object, prism, rounded_rect
from kit.gauges import angle, dial, radial
from layout import EYE

CENTRE = Vector((EYE.x, 0.150, 0.806))
# Faces lean back to look at the eye.
TILT = math.atan2(EYE.z - CENTRE.z, CENTRE.y - EYE.y)
FRAME = Matrix.Rotation(-TILT, 4, "X")
U, V = FRAME.col[0].xyz, FRAME.col[2].xyz

DIALS = [
    dict(node="needle_speed", at=(-0.072, 0.0), r=0.054, lo=0, hi=140, sweep=260, minor=10, major=20,
         labels=[(v, str(v)) for v in range(0, 141, 20)], red=None, text="MPH", size=0.0085),
    dict(node="needle_tach", at=(0.072, 0.0), r=0.054, lo=0, hi=8, sweep=260, minor=0.5, major=1,
         labels=[(v, str(v)) for v in range(9)], red=7.0, text="x1000 r/min", size=0.0105),
    dict(node=None, at=(-0.161, 0.026), r=0.024, lo=0, hi=1, sweep=90, minor=0.25, major=0.5,
         labels=[(0, "E"), (1, "F")], red=None, text="FUEL", size=0.0055, reads=0.7),
    dict(node=None, at=(-0.161, -0.032), r=0.024, lo=0, hi=1, sweep=90, minor=0.25, major=0.5,
         labels=[(0, "C"), (1, "H")], red=None, text="TEMP", size=0.0055, reads=0.45),
    dict(node=None, at=(0.161, 0.026), r=0.024, lo=0, hi=8, sweep=90, minor=2, major=4,
         labels=[(0, "0"), (8, "8")], red=None, text="OIL", size=0.0055, reads=4.6),
    dict(node=None, at=(0.161, -0.032), r=0.024, lo=8, hi=18, sweep=90, minor=2.5, major=5,
         labels=[(8, "8"), (18, "18")], red=None, text="VOLT", size=0.0055, reads=13.8),
]


def needle(d, M, centre, value=None):
    """A needle pointing at value (the dial's lowest mark if None), origin on its pivot."""
    e, t = radial(angle(d, d["lo"] if value is None else value))
    r = d["r"]
    verts = [e * -0.012 * r / 0.054 - t * 0.0024, e * -0.012 * r / 0.054 + t * 0.0024, e * r * 0.9 + t * 0.0008,
             e * r * 0.9 - t * 0.0008]
    for v in verts:
        v.y = -0.0045
    ob = mesh_object(d["node"] or "needle_fixed", verts, [(0, 1, 2, 3)], [M["needle"]], smooth=False)
    ob.matrix_world = Matrix.Translation(centre) @ FRAME
    if value is None:
        ob["min"], ob["max"], ob["sweep_deg"] = d["lo"], d["hi"], d["sweep"]
    return ob


def hood(M):
    """Backing panel and the visor over the dials, in dial coordinates."""
    panel = prism(rounded_rect(0.43, 0.14, 0.05), (0, 0.010, -0.004), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.006,
                  "cluster_panel", [M["dash"]])
    prof = [(0.03, 0.074), (-0.01, 0.094), (-0.05, 0.100), (-0.085, 0.090), (-0.082, 0.080),
            (-0.048, 0.088), (-0.012, 0.083), (0.010, 0.066)]
    secs = []
    for i in range(15):
        x = -0.232 + 0.464 * i / 14
        drop = 0.040 * (abs(x) / 0.232) ** 3          # the visor's ends wrap down round the small dials
        secs.append([(x, y, z - drop) for y, z in prof])
    visor = loft("visor", secs, [M["dash"]], caps=True, sharp_angle=50)
    return join("cluster", [panel, visor])


def build(M):
    """(interior parts, needle nodes by name)"""
    parts, needles = [hood(M)], {}
    for d in DIALS:
        c = CENTRE + U * d["at"][0] + V * d["at"][1]
        dl = dial(d, M)
        dl.data.transform(Matrix.Translation(c) @ FRAME)
        parts.append(dl)
        if d["node"]:
            needles[d["node"]] = needle(d, M, c)
        else:
            n = needle(d, M, c, d["reads"])
            n.data.transform(n.matrix_world)
            n.matrix_world = Matrix.Identity(4)
            parts.append(n)
    parts[0].data.transform(Matrix.Translation(CENTRE) @ FRAME)
    return parts, needles

