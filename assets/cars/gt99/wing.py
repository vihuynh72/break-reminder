"""The tall rear wing on its two pedestals, and the twin exhaust tips."""
import math

from mathutils import Matrix, Vector

from common import join, lathe, loft, mirror_x
from details import airfoil

FOIL = airfoil(14, 0.14)


def section(lead, chord, alpha, x, t_scale=1.0):
    """Airfoil at span position x: leading edge at lead (y, z), trailing edge up by alpha."""
    d = Vector((0, -math.cos(alpha), math.sin(alpha)))      # leading to trailing edge
    n = Vector((0, d.z, -d.y))                             # up from the chord
    p = Vector((x, *lead))
    return [p + d * (s * chord) + n * (h * chord * t_scale) for s, h in FOIL]


def blade(M):
    """Main plane with its ends turned down a touch, and the adjustable flap behind it."""
    span, chord, alpha = 0.775, 0.22, math.radians(6)
    xs = [-span + 2 * span * i / 16 for i in range(17)]
    droop = lambda x: 0.012 * max(0.0, abs(x) / span - 0.8) / 0.2
    main = loft("wing", [section((-1.945, 1.232 - droop(x)), chord, alpha, x) for x in xs], [M["paint"]],
                caps=True, sharp_angle=40)
    flap = loft("wing_flap", [section((-2.16, 1.262 - droop(x)), 0.07, math.radians(32), x, 1.4) for x in xs],
                [M["paint"]], caps=True, sharp_angle=40)
    plates = []
    for sx in (-1, 1):
        x = sx * (span + 0.004)
        outline = [(-1.935, 1.222), (-2.20, 1.228), (-2.215, 1.27), (-2.17, 1.285), (-1.95, 1.252)]
        verts = [Vector((x - sx * 0.004 * k, y, z)) for k in (0, 1) for y, z in outline]
        plates.append(loft("endplate", [verts[:5], verts[5:]], [M["paint"]], closed=True, caps=True,
                           sharp_angle=30))
    return join("wing", [main, flap] + plates)


def pedestal(x, M):
    """A leaning blade from the deck up under the wing."""
    secs = []
    for i in range(7):
        f = i / 6
        z = 0.985 + 0.24 * f
        y = -1.90 - 0.07 * f
        chord = 0.17 - 0.06 * f
        secs.append([Vector((x + h * chord * 0.4, y - s * chord, z)) for s, h in FOIL])
    return loft("pedestal", secs, [M["paint"]], caps=True, sharp_angle=40)


def exhaust(M):
    """Two tips side by side under the left of the bumper."""
    prof = [(0.036, -2.20), (0.036, -2.345), (0.039, -2.356), (0.044, -2.352), (0.045, -2.33), (0.045, -2.18)]
    out = []
    for x in (-0.425, -0.322):
        tip = lathe("exhaust", prof, 28, [M["chrome"]], axis="Y")
        inner = lathe("exhaust_in", [(0.0, -2.25), (0.036, -2.25)], 28, [M["trim"]], axis="Y")
        for o in (tip, inner):
            o.data.transform(Matrix.Translation((x, 0, 0.275)))
        out += [tip, inner]
    return out


def build(M):
    """(wing, parts that join the body)"""
    right = pedestal(0.52, M)
    return join("wing", [blade(M), right, mirror_x(right, "pedestal_l")]), exhaust(M)
