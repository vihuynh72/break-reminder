"""The three-dial cluster: the dials, their needles and the hood over them."""
import math

from mathutils import Matrix, Vector

from kit.common import join, loft, prism, rounded_rect
from kit.gauges import dial, needle
from layout import EYE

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
        needles[d["node"]] = needle(d, M, Matrix.Translation(c) @ FRAME)
    parts[0].data.transform(Matrix.Translation(TACH) @ FRAME)
    return parts, needles
