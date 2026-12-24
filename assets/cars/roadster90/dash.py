"""A plain black dash with round vents, the centre stack and console, the
steering wheel, gear lever and pedals.

Moving nodes, as assets/cars/README.md asks:
- steering_wheel: origin at the wheel centre on the column; local +Z is the
  column pointing at the driver.
- gear_lever: origin at the pivot; local +Y up the lever. The knob carries
  the five-speed pattern in the gate the game moves it through.
"""
import math

from mathutils import Matrix, Vector

from kit.cabin import smoothstep
from kit.common import join, lathe, loft, mesh_object, prism, rounded_rect, text_mesh
from kit.mirrors import arm
from layout import EYE, X_DOOR

WHEEL_C = Vector((EYE.x, -0.100, 0.800))
COLUMN = math.radians(24)          # the column rises this much towards the driver
WHEEL_R, GRIP = 0.182, 0.0125
LEVER = Vector((0.0, -0.170, 0.405))

# Dash cross-sections (dy, z) from under the windscreen, over the top and down the face. On the
# driver's side the face steps back into a recess for the cluster, under its visor.
DRIVER = [(0.0, 0.826), (-0.08, 0.843), (-0.16, 0.849), (-0.205, 0.842), (-0.212, 0.80), (-0.215, 0.74),
          (-0.265, 0.725), (-0.285, 0.69), (-0.28, 0.63), (-0.24, 0.565), (-0.16, 0.53), (-0.02, 0.50)]
PASSENGER = [(0.0, 0.826), (-0.10, 0.846), (-0.22, 0.852), (-0.285, 0.848), (-0.300, 0.836), (-0.309, 0.814),
             (-0.312, 0.78), (-0.312, 0.73), (-0.305, 0.66), (-0.28, 0.60), (-0.20, 0.545), (-0.05, 0.50)]


def screen_base_y(x):
    """The windscreen's foot at x, less a little so the dash tucks under it."""
    s = min(1.0, abs(x) / 0.612)
    return 0.428 - 0.062 * s * s - 0.035


def dash(M):
    secs = []
    for i in range(27):
        x = -X_DOOR + 2 * X_DOOR * i / 26
        # 0 in the cluster's recess, 1 elsewhere: the passenger's side and the driver's end.
        w = max(smoothstep(-0.15, 0.08, x), smoothstep(-0.555, -0.595, x))
        y0 = screen_base_y(x)
        # The windscreen's foot curves back towards the door, the cluster is flat: the recess keeps clear of it.
        deep = [0.0] + [max(0.0, screen_base_y(EYE.x) - y0)] * (len(DRIVER) - 1)
        secs.append([(x, y0 + (1 - w) * (a[0] + d) + w * b[0], (1 - w) * a[1] + w * b[1])
                     for a, b, d in zip(DRIVER, PASSENGER, deep)])
    top = loft("dash", secs, [M["dash"]], closed=False, flip=True, sharp_angle=50)
    defrost = prism(rounded_rect(0.90, 0.030, 0.012, 2), (0, screen_base_y(0) - 0.05, 0.8395), (1, 0, 0), (0, 1, 0),
                    (0, 0, 1), 0.003, "defrost", [M["trim"]])
    parts = [top, defrost]
    # Round vents at each end of the dash face, turned a little towards the seats.
    for sx in (-1, 1):
        x = sx * 0.598
        y = screen_base_y(x) - 0.307
        vent = vent_ring(M, 0.028)
        vent.data.transform(Matrix.Translation((x, y, 0.778)) @ Matrix.Rotation(sx * math.radians(12), 4, "Z"))
        parts.append(vent)
    glovebox = prism(rounded_rect(0.36, 0.13, 0.02, 3), (0.33, screen_base_y(0.33) - 0.313, 0.70), (1, 0, 0),
                     (0, 0, 1), (0, 1, 0), 0.002, "glovebox", [M["plastic"]])
    catch = prism(rounded_rect(0.07, 0.018, 0.007, 2), (0.33, screen_base_y(0.33) - 0.317, 0.745), (1, 0, 0),
                  (0, 0, 1), (0, 1, 0), 0.004, "catch", [M["satin"]])
    return parts + [glovebox, catch]


def vent_ring(M, r):
    """A round vent: bezel, a dark throat and three louvres, facing -y."""
    ring = lathe("vent", [(r * 0.78, -0.02), (r * 0.80, 0.0), (r, -0.004), (r * 1.06, 0.004), (r * 1.06, 0.02)], 28,
                 [M["satin"]], axis="Y")
    throat = lathe("vent_throat", [(0.0, -0.018), (r * 0.80, -0.018)], 28, [M["trim"]], axis="Y")
    parts = [ring, throat]
    for z in (-0.45, 0.0, 0.45):
        h = r * 0.78 * math.sqrt(1 - z * z)
        parts.append(prism(rounded_rect(2 * h, 0.004, 0.0015, 1), (0, -0.008, z * r * 0.78), (1, 0, 0), (0, 0, 1),
                           (0, 1, 0), 0.006, "louvre", [M["satin"]]))
    return join("vent", parts)


def stack(M):
    """The centre stack under the dash: two round vents, switches, climate slides and a radio."""
    y_face = screen_base_y(0) - 0.33
    out = rounded_rect(0.25, 0.08, 0.025, 3)
    body = loft("stack", [[(a, y_face + 0.04 + b, z) for a, b in out] for z in (0.84, 0.62, 0.40)],
                [M["dash"]], caps=True, sharp_angle=50)
    parts = [body]
    nf, uf, up = Vector((0, -1, 0)), Vector((1, 0, 0)), Vector((0, 0, 1))
    face = Vector((0, y_face, 0))
    for x in (-0.068, 0.068):
        v = vent_ring(M, 0.038)
        v.data.transform(Matrix.Translation(face + uf * x + up * 0.765))
        parts.append(v)
    for x in (-0.012, 0.012):
        parts.append(arm(face + uf * x + up * 0.77, face + uf * x + up * 0.77 + nf * 0.018, 0.006, 0.010, M["chrome"],
                         "switch"))
    for x, z, w, h, m in ((0.0, 0.672, 0.20, 0.052, "plastic"), (0.0, 0.575, 0.18, 0.05, "trim"),
                          (0.0, 0.505, 0.18, 0.04, "plastic")):
        parts.append(prism(rounded_rect(w, h, 0.006, 2), face + uf * x + up * z, uf, up, nf, 0.004, "stack_part",
                           [M[m]]))
    for x in (-0.06, 0.0, 0.06):
        parts.append(prism(rounded_rect(0.012, 0.016, 0.003, 1), face + uf * x + up * 0.672 + nf * 0.006, uf, up, nf,
                           0.006, "slide", [M["satin"]]))
    for x in (-0.07, 0.07):
        knob = lathe("knob", [(0.0, -0.016), (0.011, -0.016), (0.012, 0.0)], 16, [M["satin"]], axis="Y")
        knob.data.transform(Matrix.Translation(face + uf * x + up * 0.575 + nf * 0.004))
        parts.append(knob)
    return parts


def console(M):
    """The tunnel from the stack back between the seats, the lever's boot and the handbrake."""
    secs = []
    for y, top in ((0.02, 0.43), (-0.10, 0.405), (-0.35, 0.40), (-0.50, 0.43), (-0.70, 0.445)):
        h = top - 0.19
        secs.append([(a, y, 0.19 + h / 2 + b) for a, b in rounded_rect(0.19, h, 0.03, 3)])
    body = loft("console", secs, [M["plastic"]], caps=True, sharp_angle=50)
    boot = lathe("boot", [(0.0, 0.07), (0.014, 0.068), (0.032, 0.048), (0.05, 0.016), (0.062, 0.003), (0.066, 0.0)], 24,
                 [M["leather"]], axis="Z")
    boot.data.transform(Matrix.Translation(LEVER))
    surround = prism(rounded_rect(0.15, 0.17, 0.03, 3), LEVER - Vector((0, 0, 0.002)), (1, 0, 0), (0, 1, 0), (0, 0, 1),
                     0.003, "boot_ring", [M["satin"]])
    brake = arm((0.07, -0.40, 0.41), (0.07, -0.62, 0.47), 0.026, 0.03, M["satin"], "handbrake")
    grip = arm((0.07, -0.57, 0.457), (0.07, -0.66, 0.482), 0.032, 0.036, M["leather"], "handbrake_grip")
    return [body, boot, surround, brake, grip]


def steering_wheel(M):
    """A thin three-spoke wheel in its own frame: plane x-z, the driver towards -y."""
    rim = lathe("rim", [(WHEEL_R + GRIP * math.cos(2 * math.pi * i / 12), GRIP * 1.15 * math.sin(2 * math.pi * i / 12))
                        for i in range(13)], 56, [M["leather"]], axis="Y")
    pad = lathe("pad", [(0.0, -0.016), (0.026, -0.015), (0.034, -0.009), (0.036, 0.0), (0.033, 0.02)], 24,
                [M["leather"]], axis="Y")
    boss = lathe("boss", [(0.03, 0.02), (0.03, 0.06)], 16, [M["satin"]], axis="Y")
    parts = [rim, pad, boss]
    for a in (90, 180, 270):
        e = Vector((math.sin(math.radians(a)), 0, math.cos(math.radians(a))))
        p0, p1 = e * 0.030 + Vector((0, 0.004, 0)), e * (WHEEL_R - 0.004) + Vector((0, -0.002, 0))
        d = (p1 - p0).normalized()
        side = Vector((e.z, 0, -e.x))
        w = 0.020 if a != 180 else 0.016
        parts.append(prism(rounded_rect(w, 0.005, 0.0024, 2), (p0 + p1) / 2, side, d.cross(side), d,
                           (p1 - p0).length / 2, "spoke", [M["satin"]]))
    w = join("steering_wheel", parts)
    w.matrix_world = Matrix.Translation(WHEEL_C) @ Matrix.Rotation(-COLUMN, 4, "X")
    return w


def column(M):
    """Shroud, and the turn signal stalk on the left, the wipers' on the right."""
    a = Vector((0, math.cos(COLUMN), -math.sin(COLUMN)))
    parts = [arm(WHEEL_C + a * 0.07, WHEEL_C + a * 0.33, 0.07, 0.08, M["plastic"], "column")]
    for sx in (-1, 1):
        root = WHEEL_C + a * 0.10 + Vector((sx * 0.03, 0, -0.005))
        tip = root + Vector((sx * 0.14, -0.03, -0.03))
        parts.append(arm(root, tip, 0.011, 0.011, M["satin"], "stalk"))
        parts.append(arm(tip - (tip - root).normalized() * 0.035, tip, 0.017, 0.017, M["plastic"], "stalk_tip"))
    return parts


def gear_lever(M):
    """Short lever, round knob with the five-speed pattern on top, origin at the pivot."""
    rod = lathe("rod", [(0.0, 0.0), (0.0075, 0.0), (0.0065, 0.14), (0.0, 0.15)], 12, [M["chrome"]], axis="Z")
    knob = lathe("knob", [(0.0, 0.140), (0.011, 0.142), (0.022, 0.150), (0.0275, 0.165), (0.027, 0.178),
                          (0.021, 0.190), (0.011, 0.1955), (0.0, 0.1965)], 28, [M["leather"]], axis="Z")
    # Gate as the game moves the lever: R far left and forward, 1-2, 3-4, 5 on the right.
    cols, top, bot, z, lw = (-0.0125, -0.0042, 0.0042, 0.0125), 0.0062, -0.0062, 0.1968, 0.0006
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
        t = text_mesh("gear", label, 0.005, [M["marking"]])
        t.data.transform(Matrix.Translation((x, y + (0.0036 if y > 0 else -0.0036), z + 0.0001)) @
                         Matrix.Rotation(math.radians(-90), 4, "X"))
        parts.append(t)
    lever = join("gear_lever", parts)
    lever.matrix_world = Matrix.Translation(LEVER)
    return lever


def pedals(M):
    parts = []
    for x, y, z, w, h in ((-0.50, 0.66, 0.30, 0.060, 0.065), (-0.375, 0.66, 0.30, 0.070, 0.07),
                          (-0.255, 0.70, 0.27, 0.045, 0.11)):
        n = Vector((0, -math.cos(math.radians(35)), math.sin(math.radians(35))))
        u = Vector((1, 0, 0))
        parts.append(prism(rounded_rect(w, h, 0.01, 2), (x, y, z), u, n.cross(u), n, 0.006, "pedal", [M["metal"]]))
        parts.append(arm((x, y + 0.03, z + 0.04), (x, 0.76, 0.58), 0.016, 0.011, M["satin"], "pedal_arm"))
    return parts


def build(M):
    """(interior parts, steering_wheel, gear_lever)"""
    return dash(M) + stack(M) + console(M) + column(M) + pedals(M), steering_wheel(M), gear_lever(M)

