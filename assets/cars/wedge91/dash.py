"""Dashboard, centre stack and console, steering wheel, column, gear lever and pedals.

The dash is low and far forward under the windscreen, as in a mid-engined
car, with the gauges in a hooded binnacle on the driver's side (cluster.py).
Moving nodes and their glTF axes:
- steering_wheel: origin on the column axis at the wheel centre; local +Z is
  the column axis pointing at the driver.
- gear_lever: origin at the pivot on the console; local +Y is up the lever.
  The knob carries the five-speed gate the game moves it through.
"""
import math

from mathutils import Matrix, Vector

from cockpit import smoothstep, yawed
from common import join, lathe, loft, mesh_object, prism, rounded_rect, text_mesh
from layout import EYE
from mirrors import arm

WHEEL_C = Vector((EYE.x, 0.30, 0.72))
COLUMN = math.radians(24)                     # column rises this much towards the driver
WHEEL_R = 0.1825                              # 365 mm
LEVER = Vector((0.0, 0.10, 0.50))
STACK_YAW = math.radians(-9)                  # centre stack turned towards the driver

# Dash profiles (y, z) from the windscreen's foot, back over the top, down the face and
# forward under it to the firewall.
# The driver's side stays low under the binnacle, so the road shows close over it.
DRIVER = [(0.78, 0.786), (0.68, 0.79), (0.60, 0.772), (0.52, 0.748), (0.44, 0.738), (0.405, 0.728),
          (0.395, 0.70), (0.38, 0.64), (0.35, 0.595), (0.335, 0.55), (0.39, 0.495), (0.56, 0.455), (0.78, 0.445)]
PASSENGER = [(0.78, 0.786), (0.68, 0.81), (0.59, 0.826), (0.52, 0.83), (0.475, 0.824), (0.455, 0.806),
             (0.448, 0.74), (0.44, 0.64), (0.445, 0.575), (0.47, 0.525), (0.56, 0.49), (0.66, 0.47), (0.78, 0.455)]


def dash(M):
    secs = []
    n = 26
    for i in range(n + 1):
        x = -0.76 + 1.52 * i / n
        w = smoothstep(-0.12, 0.10, x)                       # 0 driver side, 1 passenger side
        # Both ends sweep back into the doors.
        wrap = 0.06 * (smoothstep(-0.58, -0.76, x) + smoothstep(0.58, 0.76, x))
        secs.append([(x, (1 - w) * a[0] + w * b[0] - wrap * (a[0] < 0.6), (1 - w) * a[1] + w * b[1])
                     for a, b in zip(DRIVER, PASSENGER)])
    top = loft("dash", secs, [M["dash"]], closed=False, flip=True, sharp_angle=55)
    parts = [top]
    # Vents at each end of the dash face, with level vanes.
    for sx, y, z in ((-1, 0.383, 0.665), (1, 0.442, 0.70)):
        x = sx * 0.655
        parts.append(prism(rounded_rect(0.10, 0.075, 0.015, 3), (x, y, z), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.012,
                           "vent", [M["trim"]]))
        for k in range(4):
            parts.append(prism(rounded_rect(0.09, 0.004, 0.0015, 1), (x, y - 0.013, z - 0.024 + k * 0.016),
                               (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.003, "vane", [M["satin"]]))
    # Glovebox lid line and catch.
    parts.append(prism(rounded_rect(0.36, 0.13, 0.02, 3), (0.36, 0.442, 0.68), (1, 0, 0), (0, 0, 1), (0, 1, 0),
                       0.003, "glovebox", [M["plastic"]]))
    parts.append(prism(rounded_rect(0.08, 0.018, 0.007, 2), (0.36, 0.437, 0.722), (1, 0, 0), (0, 0, 1),
                       (0, 1, 0), 0.004, "catch", [M["satin"]]))
    # The defroster's slot along the windscreen's foot.
    parts.append(prism(rounded_rect(1.0, 0.03, 0.012, 2), (0, 0.715, 0.807), (1, 0, 0), (0, 1, 0), (0, 0, 1),
                       0.003, "defrost", [M["trim"]]))
    return parts


def stack(M):
    """The centre stack, turned towards the driver: vents, radio and climate controls."""
    out = rounded_rect(0.23, 0.16, 0.025, 3)
    body = loft("stack", [yawed(out, 0.0, y, z, STACK_YAW) for y, z in ((0.47, 0.83), (0.40, 0.66), (0.32, 0.50))],
                [M["dash"]], caps=True, sharp_angle=40)
    up = Vector((0, 0, 1))
    uf = Vector((math.cos(STACK_YAW), math.sin(STACK_YAW), 0))
    parts = [body]
    # The stack's face slopes back; place each panel on it.
    nf = Vector((math.sin(STACK_YAW), -math.cos(STACK_YAW), 0.42)).normalized()
    vf = nf.cross(uf).normalized()
    for y, z, w, h, m in ((0.361, 0.765, 0.18, 0.045, "trim"), (0.333, 0.705, 0.19, 0.05, "satin"),
                          (0.297, 0.625, 0.19, 0.065, "plastic")):
        parts.append(prism(rounded_rect(w, h, 0.006, 2), (0.0, y, z), uf, vf, nf, 0.005, "stack_part", [M[m]]))
    for k in range(5):
        parts.append(prism(rounded_rect(0.16, 0.0035, 0.0015, 1), (0.0, 0.372, 0.79 + k * 0.007), uf, vf, nf,
                           0.004, "vane", [M["satin"]]))
    for x in (-0.06, 0.0, 0.06):
        knob = lathe("knob", [(0.0, -0.014), (0.015, -0.014), (0.017, 0.0)], 18, [M["satin"]], axis="Y")
        knob.data.transform(Matrix.Translation((x, 0.293, 0.622)) @ Matrix.Rotation(STACK_YAW, 4, "Z")
                            @ Matrix.Rotation(math.radians(-23), 4, "X"))
        parts.append(knob)
    return parts


def console(M):
    """The tall console between the seats, from the stack back to the armrest, and the handbrake."""
    secs = []
    for y, top, w in ((0.36, 0.50, 0.22), (0.20, 0.49, 0.22), (0.0, 0.485, 0.22), (-0.16, 0.50, 0.21),
                      (-0.22, 0.56, 0.20), (-0.50, 0.575, 0.20), (-0.62, 0.56, 0.19)):
        h = top - 0.17
        secs.append([(a, y, 0.17 + h / 2 + b) for a, b in rounded_rect(w, h, 0.035, 3)])
    body = loft("console", secs, [M["plastic"]], caps=True, sharp_angle=50)
    pad = loft("armrest", [[(a, y, 0.575 + b) for a, b in rounded_rect(0.19, 0.03, 0.012, 3)]
                           for y in (-0.24, -0.27, -0.48, -0.51)], [M["leather"]], caps=True, sharp_angle=60)
    boot = lathe("boot", [(0.0, 0.06), (0.015, 0.057), (0.035, 0.03), (0.055, 0.004), (0.062, 0.0)], 24,
                 [M["leather"]], axis="Z")
    boot.data.transform(Matrix.Translation(LEVER))
    surround = prism(rounded_rect(0.17, 0.20, 0.03, 3), LEVER + Vector((0, 0, -0.012)), (1, 0, 0), (0, 1, 0),
                     (0, 0, 1), 0.004, "surround", [M["satin"]])
    brake = arm((-0.125, 0.02, 0.40), (-0.125, -0.22, 0.47), 0.026, 0.034, M["satin"], "handbrake")
    return [body, pad, boot, surround, brake]


def steering_wheel(M):
    """A thick-rimmed wheel with a broad pad on two side spokes and a lower pair,
    built in its own frame: plane x-z, driver towards -y."""
    rim = lathe("rim", [(WHEEL_R + 0.019 * math.cos(2 * math.pi * i / 12), 0.019 * math.sin(2 * math.pi * i / 12))
                        for i in range(13)], 48, [M["leather"]], axis="Y")
    pad = loft("pad", [[(a * k, y, b * k - 0.012) for a, b in rounded_rect(0.155, 0.125, 0.045, 5)]
                       for y, k in ((0.03, 0.8), (0.0, 1.0), (-0.035, 1.0), (-0.055, 0.82), (-0.06, 0.55))],
               [M["leather"]], caps=True, sharp_angle=70)
    parts = [rim, pad]
    for a, w in ((90, 0.05), (270, 0.05), (160, 0.032), (200, 0.032)):
        e = Vector((math.sin(math.radians(a)), 0, math.cos(math.radians(a))))
        p0, p1 = e * 0.06 + Vector((0, 0.0, 0)), e * (WHEEL_R - 0.005) + Vector((0, 0.008, 0))
        d = (p1 - p0).normalized()
        side = Vector((e.z, 0, -e.x))
        parts.append(prism(rounded_rect(w, 0.014, 0.006, 2), (p0 + p1) / 2, side, d.cross(side), d,
                           (p1 - p0).length / 2, "spoke", [M["satin"]]))
    w = join("steering_wheel", parts)
    w.matrix_world = Matrix.Translation(WHEEL_C) @ Matrix.Rotation(-COLUMN, 4, "X")
    return w


def column(M):
    """Column shroud with the lamp stalk on the left and the wiper stalk on the right."""
    a = Vector((0, math.cos(COLUMN), -math.sin(COLUMN)))
    parts = [arm(WHEEL_C + a * 0.07, WHEEL_C + a * 0.30, 0.08, 0.09, M["plastic"], "column")]
    for sx in (-1, 1):
        root = WHEEL_C + a * 0.10 + Vector((sx * 0.035, 0, -0.005))
        tip = root + Vector((sx * 0.14, -0.035, -0.03))
        parts.append(arm(root, tip, 0.012, 0.012, M["satin"], "stalk"))
        parts.append(arm(tip - (tip - root).normalized() * 0.035, tip, 0.018, 0.018, M["plastic"], "stalk_tip"))
    return parts


def gear_lever(M):
    """Lever with the five-speed gate on the knob, origin at the pivot."""
    rod = lathe("rod", [(0.0, 0.0), (0.0075, 0.0), (0.0065, 0.15), (0.0, 0.16)], 12, [M["metal"]], axis="Z")
    knob = lathe("knob", [(0.0, 0.142), (0.011, 0.144), (0.02, 0.155), (0.023, 0.168), (0.023, 0.18),
                          (0.018, 0.19), (0.0, 0.193)], 28, [M["leather"]], axis="Z")
    # Gate: R 1 3 5 across the top, 2 4 below; seen from behind the lever, forward is up.
    cols, top, bot, z, lw = (-0.0125, -0.0042, 0.0042, 0.0125), 0.0065, -0.0065, 0.1932, 0.0006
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
    parts = [rod, knob, mesh_object("gate", verts, faces, [M["marking"]], smooth=False)]
    for label, x, y in (("R", cols[0], top), ("1", cols[1], top), ("3", cols[2], top), ("5", cols[3], top),
                        ("2", cols[1], bot), ("4", cols[2], bot)):
        t = text_mesh("gear", label, 0.0052, [M["marking"]])
        t.data.transform(Matrix.Translation((x, y + (0.0038 if y > 0 else -0.0038), z + 0.0001)) @
                         Matrix.Rotation(math.radians(-90), 4, "X"))
        parts.append(t)
    lever = join("gear_lever", parts)
    lever.matrix_world = Matrix.Translation(LEVER)
    return lever


def pedals(M):
    """Clutch, brake and throttle hung from above the footwell."""
    parts = []
    for x, y, z, w, h in ((-0.49, 0.96, 0.30, 0.06, 0.065), (-0.37, 0.96, 0.30, 0.075, 0.07),
                          (-0.245, 1.0, 0.25, 0.045, 0.11)):
        n = Vector((0, -math.cos(math.radians(38)), math.sin(math.radians(38))))
        u = Vector((1, 0, 0))
        parts.append(prism(rounded_rect(w, h, 0.01, 2), (x, y, z), u, n.cross(u), n, 0.006, "pedal",
                           [M["metal"]]))
        parts.append(arm((x, y + 0.03, z + 0.04), (x, 1.05, 0.55), 0.016, 0.011, M["satin"], "pedal_arm"))
    return parts


def build(M):
    """(interior parts, steering_wheel, gear_lever)"""
    parts = dash(M) + stack(M) + console(M) + column(M) + pedals(M)
    return parts, steering_wheel(M), gear_lever(M)
