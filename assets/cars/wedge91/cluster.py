"""The gauge cluster in its hooded binnacle: rev counter and speedometer side by
side, two small dials stacked either side, switch pods on the binnacle's ends.

The dials are coupe90's (gauges.dial). Each moving needle's node has its
origin on the pivot and points at zero; local +Z in the glTF points out of
the dial towards the driver, and min, max and sweep_deg are in its extras.
The small dials' needles do not move and belong to the interior.
"""
import math

from mathutils import Matrix, Vector

import bpy

import gauges
from common import join, link, loft, mesh_object, prism, rounded_rect
from gauges import angle, dial, radial
from layout import EYE

CENTRE = Vector((EYE.x, 0.475, 0.79))
# Dial faces lean back to face the eye.
TILT = math.atan2(EYE.z - CENTRE.z, CENTRE.y - EYE.y)
FRAME = Matrix.Rotation(-TILT, 4, "X")
U, V = FRAME.col[0].xyz, FRAME.col[2].xyz          # right and up on the dial face


def small(at, text, lo_label, hi_label, reading):
    return dict(at=at, r=0.021, lo=0, hi=1, sweep=90, minor=0.25, major=0.5, labels=[(0, lo_label), (1, hi_label)],
                red=None, text=text, size=0.0062, reading=reading)


DIALS = [
    dict(node="needle_tach", at=(-0.068, 0), r=0.052, lo=0, hi=9, sweep=260, minor=0.5, major=1,
         labels=[(v, str(v)) for v in range(10)], red=8.0, text="x1000 r/min", size=0.0105),
    dict(node="needle_speed", at=(0.068, 0), r=0.052, lo=0, hi=180, sweep=260, minor=10, major=20,
         labels=[(v, str(v)) for v in range(0, 181, 20)], red=None, text="MPH", size=0.0072),
    small((-0.153, 0.024), "TEMP", "C", "H", 0.45),
    small((-0.153, -0.028), "OIL", "0", "8", 0.55),
    small((0.153, 0.024), "FUEL", "E", "F", 0.8),
    small((0.153, -0.028), "VOLT", "8", "16", 0.6),
]


def coarse_text(name, body, size, mats):
    """common.text_mesh with coarser glyph curves: numerals a few millimetres high need
    no more, and six dials' worth at the default cost a tenth of the car's triangles."""
    cu = bpy.data.curves.new(name, "FONT")
    cu.body, cu.size, cu.resolution_u = body, size, 2
    cu.align_x = cu.align_y = "CENTER"
    tmp = link(bpy.data.objects.new(name + "_tmp", cu))
    me = bpy.data.meshes.new_from_object(tmp.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    bpy.data.objects.remove(tmp)
    bpy.data.curves.remove(cu)
    me.transform(Matrix.Rotation(math.radians(90), 4, "X"))
    for m in mats:
        me.materials.append(m)
    return link(bpy.data.objects.new(name, me))


gauges.text_mesh = coarse_text


def needle(d, M, name, value):
    """Needle at value, pointing out from the pivot, in dial coordinates."""
    e, t = radial(angle(d, value))
    r = d["r"]
    verts = [e * -0.012 * r / 0.05 - t * 0.0026, e * -0.012 * r / 0.05 + t * 0.0026, e * r * 0.9 + t * 0.0009,
             e * r * 0.9 - t * 0.0009]
    for v in verts:
        v.y = -0.0045
    return mesh_object(name, verts, [(0, 1, 2, 3)], [M["needle"]], smooth=False)


def binnacle(M):
    """Backing panel, the hood over the dials, and a switch pod on each end, in dial coordinates."""
    panel = prism(rounded_rect(0.44, 0.15, 0.05), (0, 0.010, -0.002), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.006,
                  "cluster_panel", [M["dash"]])
    prof = [(0.012, 0.074), (-0.03, 0.103), (-0.08, 0.112), (-0.125, 0.100), (-0.12, 0.088),
            (-0.078, 0.099), (-0.03, 0.092), (0.0, 0.072)]
    secs = []
    for i in range(17):
        x = -0.235 + 0.47 * i / 16
        drop = 0.03 * (abs(x) / 0.235) ** 4          # the hood's ends curl down onto the pods
        secs.append([(x, y, z - drop) for y, z in prof])
    visor = loft("visor", secs, [M["dash"]], caps=True, sharp_angle=50)
    parts = [panel, visor]
    for sx in (-1, 1):
        pod = prism(rounded_rect(0.08, 0.12, 0.022, 4), (sx * 0.252, -0.02, -0.005), (0, 1, 0), (0, 0, 1),
                    (1, 0, 0), 0.022, "pod", [M["dash"]])
        parts.append(pod)
        for k in range(3):
            parts.append(prism(rounded_rect(0.022, 0.014, 0.004, 2), (sx * 0.252 - sx * 0.023, -0.035,
                                                                       0.03 - k * 0.028),
                               (0, 1, 0), (0, 0, 1), (1, 0, 0), 0.003, "switch", [M["satin"]]))
    return join("binnacle", parts)


def build(M):
    """(interior parts, needle nodes by name)"""
    to_world = Matrix.Translation(CENTRE) @ FRAME
    parts, needles = [binnacle(M)], {}
    for d in DIALS:
        c = CENTRE + U * d["at"][0] + V * d["at"][1]
        dl = dial(d, M)
        place = Matrix.Translation(c) @ FRAME
        dl.data.transform(place)
        parts.append(dl)
        if "node" in d:
            n = needle(d, M, d["node"], d["lo"])
            n.matrix_world = place
            n["min"], n["max"], n["sweep_deg"] = d["lo"], d["hi"], d["sweep"]
            needles[d["node"]] = n
        else:
            n = needle(d, M, "gauge_needle", d["reading"])
            n.data.transform(place)
            parts.append(n)
    parts[0].data.transform(to_world)
    return parts, needles
