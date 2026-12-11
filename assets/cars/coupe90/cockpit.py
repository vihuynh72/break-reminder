"""Dashboard, centre stack and console, steering wheel, gear lever and pedals.

Moving nodes and their glTF axes:
- steering_wheel: origin on the column axis at the wheel centre; local +Z is
  the column axis pointing at the driver, so steering turns it about local Z.
- gear_lever: origin at the pivot on the console; local +Y is up the lever.
  The knob carries the six-speed gate pattern.
"""
import math

from mathutils import Matrix, Vector

from common import EYE, join, lathe, loft, mesh_object, prism, rounded_rect, text_mesh
from mirrors import arm

WHEEL_C = Vector((EYE.x, -0.30, 0.772))
COLUMN = math.radians(22)                     # column rises this much towards the driver
LEVER = Vector((0.0, -0.34, 0.43))
STACK_YAW = math.radians(-11)                 # centre stack turned towards the driver

DRIVER = [(0.58, 0.885), (0.30, 0.895), (0.18, 0.888), (0.13, 0.878), (0.115, 0.85), (0.105, 0.68),
          (0.075, 0.62), (0.035, 0.57), (0.05, 0.50), (0.18, 0.43), (0.40, 0.40)]
PASSENGER = [(0.58, 0.885), (0.30, 0.90), (0.16, 0.912), (0.07, 0.905), (0.03, 0.875), (0.015, 0.83),
             (0.015, 0.72), (0.04, 0.64), (0.12, 0.58), (0.25, 0.52), (0.42, 0.48)]


def smoothstep(a, b, x):
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def dash(M):
    secs = []
    for i in range(25):
        x = -0.82 + 1.64 * i / 24
        w = smoothstep(-0.16, 0.06, x)                       # 0 driver side, 1 passenger side
        wrap = 0.07 * smoothstep(-0.60, -0.82, x)            # driver's end wraps back towards the door
        secs.append([(x, (1 - w) * a[0] + w * b[0] - wrap * (a[0] < 0.3), (1 - w) * a[1] + w * b[1])
                     for a, b in zip(DRIVER, PASSENGER)])
    top = loft("dash", secs, [M["dash"]], closed=False, flip=True, sharp_angle=55)
    defrost = prism(rounded_rect(1.1, 0.035, 0.015, 2), (0, 0.51, 0.8935), (1, 0, 0), (0, 1, 0), (0, 0, 1),
                    0.003, "defrost", [M["trim"]])
    parts = [top, defrost]
    for x, y, z in ((-0.69, 0.072, 0.835), (0.68, 0.004, 0.80)):
        vent = lathe("vent", [(0.0, 0.004), (0.03, 0.004), (0.037, -0.004), (0.04, 0.0)], 24, [M["satin"]],
                     axis="Y")
        vent.data.transform(Matrix.Translation((x, y, z)))
        parts.append(vent)
    parts.append(prism(rounded_rect(0.09, 0.022, 0.008, 2), (0.40, 0.012, 0.785), (1, 0, 0), (0, 0, 1),
                       (0, 1, 0), 0.006, "glovebox_catch", [M["satin"]]))
    return parts


def yawed(outline, cx, cy, z, yaw):
    c, s = math.cos(yaw), math.sin(yaw)
    return [(cx + a * c - b * s, cy + a * s + b * c, z) for a, b in outline]


def stack(M):
    """Centre stack turned towards the driver, with radio, vents and climate knobs."""
    out = rounded_rect(0.25, 0.20, 0.03, 3)
    body = loft("stack", [yawed(out, 0.0, 0.0, z, STACK_YAW) for z in (0.84, 0.62, 0.42)],
                [M["dash"]], caps=True, sharp_angle=50)
    nf = Vector((math.sin(STACK_YAW), -math.cos(STACK_YAW), 0))   # face normal, back and towards the driver
    uf = Vector((math.cos(STACK_YAW), math.sin(STACK_YAW), 0))
    up = Vector((0, 0, 1))
    face = Vector((0, 0, 0)) + nf * 0.10
    parts = [body]
    for x, z, w, h, m in ((-0.055, 0.785, 0.085, 0.035, "trim"), (0.055, 0.785, 0.085, 0.035, "trim"),
                          (0.0, 0.70, 0.18, 0.05, "satin"), (0.0, 0.565, 0.20, 0.07, "plastic")):
        parts.append(prism(rounded_rect(w, h, 0.006, 2), face + uf * x + up * z, uf, up, nf, 0.004,
                           "stack_part", [M[m]]))
    for x in (-0.065, 0.0, 0.065):
        knob = lathe("knob", [(0.0, -0.016), (0.017, -0.016), (0.019, 0.0)], 20, [M["satin"]], axis="Y")
        knob.data.transform(Matrix.Translation(face + uf * x + up * 0.565 + nf * 0.004) @
                            Matrix.Rotation(STACK_YAW, 4, "Z"))
        parts.append(knob)
    return parts


def console(M):
    """Tunnel console from the stack back to the armrest."""
    secs = []
    for y, top in ((-0.08, 0.43), (-0.25, 0.425), (-0.50, 0.44), (-0.56, 0.52), (-0.82, 0.53)):
        h = top - 0.19
        secs.append([(a, y, 0.19 + h / 2 + b) for a, b in rounded_rect(0.21, h, 0.03, 3)])
    body = loft("console", secs, [M["plastic"]], caps=True, sharp_angle=50)
    boot = lathe("boot", [(0.0, 0.065), (0.016, 0.062), (0.04, 0.035), (0.062, 0.004), (0.07, 0.0)], 24,
                 [M["leather"]], axis="Z")
    boot.data.transform(Matrix.Translation(LEVER))
    brake = arm((0.065, -0.47, 0.452), (0.065, -0.69, 0.50), 0.028, 0.03, M["satin"], "handbrake")
    return [body, boot, brake]


def steering_wheel(M):
    """Three-spoke wheel built in its own frame: plane x-z, driver towards -y."""
    rim = lathe("rim", [(0.178 + 0.0165 * math.cos(2 * math.pi * i / 12), 0.0165 * math.sin(2 * math.pi * i / 12))
                        for i in range(13)], 48, [M["leather"]], axis="Y")
    pad = lathe("pad", [(0.0, -0.014), (0.042, -0.013), (0.056, -0.007), (0.061, 0.006), (0.055, 0.03)], 32,
                [M["leather"]], axis="Y")
    parts = [rim, pad]
    for a in (90, 180, 270):
        e = Vector((math.sin(math.radians(a)), 0, math.cos(math.radians(a))))
        p0, p1 = e * 0.05 + Vector((0, 0.02, 0)), e * 0.172 + Vector((0, 0.004, 0))
        d = (p1 - p0).normalized()
        side = Vector((e.z, 0, -e.x))                  # across the spoke, in the wheel plane
        w = 0.046 if a != 180 else 0.036
        parts.append(prism(rounded_rect(w, 0.011, 0.005, 2), (p0 + p1) / 2, side, d.cross(side), d,
                           (p1 - p0).length / 2, "spoke", [M["satin"]]))
    w = join("steering_wheel", parts)
    w.matrix_world = Matrix.Translation(WHEEL_C) @ Matrix.Rotation(-COLUMN, 4, "X")
    return w


def column(M):
    """Column shroud with the turn-signal stalk on the left and the wiper stalk on the right."""
    a = Vector((0, math.cos(COLUMN), -math.sin(COLUMN)))
    parts = [arm(WHEEL_C + a * 0.06, WHEEL_C + a * 0.36, 0.075, 0.085, M["plastic"], "column")]
    for sx in (-1, 1):
        root = WHEEL_C + a * 0.10 + Vector((sx * 0.03, 0, -0.01))
        tip = root + Vector((sx * 0.15, -0.03, -0.04))
        parts.append(arm(root, tip, 0.013, 0.013, M["satin"], "stalk"))
        parts.append(arm(tip - (tip - root).normalized() * 0.04, tip, 0.019, 0.019, M["plastic"], "stalk_tip"))
    return parts


def gear_lever(M):
    """Lever with the six-speed gate pattern on the knob, origin at the pivot."""
    rod = lathe("rod", [(0.0, 0.0), (0.008, 0.0), (0.007, 0.15), (0.0, 0.16)], 12, [M["chrome"]], axis="Z")
    knob = lathe("knob", [(0.0, 0.142), (0.012, 0.145), (0.022, 0.158), (0.025, 0.172), (0.024, 0.185),
                          (0.019, 0.194), (0.0, 0.197)], 28, [M["leather"]], axis="Z")
    # Gate: R 1 3 5 across the top, 2 4 6 below; seen from behind the lever, forward is up.
    cols, top, bot, z, lw = (-0.0125, -0.0042, 0.0042, 0.0125), 0.0065, -0.0065, 0.1972, 0.0006
    lines = [((cols[0], 0), (cols[3], 0)), ((cols[0], 0), (cols[0], top))]
    lines += [((c, bot), (c, top)) for c in cols[1:]]
    verts, faces = [], []
    for p0, p1 in lines:
        p0, p1 = Vector((*p0, z)), Vector((*p1, z))
        d = (p1 - p0).normalized() * lw
        s = Vector((-d.y, d.x, 0))
        b = len(verts)
        verts += [p0 - d - s, p1 + d - s, p1 + d + s, p0 - d + s]
        faces.append((b, b + 1, b + 2, b + 3))
    gate = mesh_object("gate", verts, faces, [M["marking"]], smooth=False)
    parts = [rod, knob, gate]
    for label, x, y in (("R", cols[0], top), ("1", cols[1], top), ("3", cols[2], top), ("5", cols[3], top),
                        ("2", cols[1], bot), ("4", cols[2], bot), ("6", cols[3], bot)):
        t = text_mesh("gear", label, 0.0052, [M["marking"]])
        t.data.transform(Matrix.Translation((x, y + (0.0038 if y > 0 else -0.0038), z + 0.0001)) @
                         Matrix.Rotation(math.radians(-90), 4, "X"))
        parts.append(t)
    lever = join("gear_lever", parts)
    lever.matrix_world = Matrix.Translation(LEVER)
    return lever


def pedals(M):
    parts = []
    for x, y, z, w, h in ((-0.53, 0.37, 0.31, 0.065, 0.07), (-0.39, 0.37, 0.31, 0.075, 0.075),
                          (-0.255, 0.41, 0.27, 0.05, 0.12)):
        n = Vector((0, -math.cos(math.radians(35)), math.sin(math.radians(35))))
        u = Vector((1, 0, 0))
        parts.append(prism(rounded_rect(w, h, 0.01, 2), (x, y, z), u, n.cross(u), n, 0.006, "pedal",
                           [M["metal"]]))
        parts.append(arm((x, y + 0.03, z + 0.04), (x, 0.47, 0.60), 0.018, 0.012, M["satin"], "pedal_arm"))
    return parts


def build(M):
    """(interior parts, steering_wheel, gear_lever)"""
    parts = dash(M) + stack(M) + console(M) + column(M) + pedals(M)
    return parts, steering_wheel(M), gear_lever(M)
