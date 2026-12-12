"""Dashboard, instrument binnacle and dials, multi-function screen, centre stack and
console, steering wheel, gear lever and pedals.

Moving nodes and their glTF axes (assets/cars/README.md):
- steering_wheel: origin on the column at the wheel's centre, local +Z up the
  column towards the driver.
- gear_lever: origin at the pivot, local +Y up the lever.
- needle_tach, needle_speed, needle_boost: origin on the pivot, pointing at the
  dial's lowest mark, local +Z out of the dial towards the driver.
"""
import math

from mathutils import Matrix, Vector

import cockpit
import gauges
from common import join, lathe, loft, mat, prism, rounded_rect
from layout import EYE
from mirrors import arm

WHEEL_C = Vector((EYE.x, 0.03, 0.832))
COLUMN = math.radians(24)                      # the column rises this much towards the driver
LEVER = Vector((0.0, -0.02, 0.43))
STACK_YAW = math.radians(-8)                   # the centre stack turns a little to the driver

# The dash's cross-section, (y, z) from the windscreen's foot over the top and down the
# face to the floor: in front of the driver, and in front of the passenger.
DRIVER = [(1.03, 0.912), (0.80, 0.922), (0.62, 0.930), (0.50, 0.930), (0.45, 0.922), (0.425, 0.90),
          (0.415, 0.78), (0.41, 0.70), (0.38, 0.64), (0.345, 0.585), (0.36, 0.52), (0.48, 0.45), (0.66, 0.42)]
PASSENGER = [(1.03, 0.912), (0.80, 0.922), (0.62, 0.930), (0.48, 0.930), (0.42, 0.924), (0.385, 0.905),
             (0.37, 0.85), (0.365, 0.72), (0.375, 0.64), (0.40, 0.60), (0.44, 0.57), (0.54, 0.52), (0.70, 0.49)]

# Dials: the tach in the middle, speed to the right, boost to the left.
TACH = Vector((EYE.x, 0.39, 0.805))
TILT = math.radians(21)                         # faces lean back to the eye
FRAME = Matrix.Rotation(-TILT, 4, "X")
U, V = FRAME.col[0].xyz, FRAME.col[2].xyz
DIALS = [
    dict(node="needle_tach", at=(0, 0), r=0.056, lo=0, hi=10, sweep=270, minor=0.5, major=1,
         labels=[(v, str(v)) for v in range(11)], red=8, text="x1000 r/min", size=0.0105),
    dict(node="needle_speed", at=(0.138, -0.008), r=0.049, lo=0, hi=180, sweep=270, minor=10, major=20,
         labels=[(v, str(v)) for v in range(0, 181, 20)], red=None, text="MPH", size=0.0066),
    dict(node="needle_boost", at=(-0.138, -0.008), r=0.042, lo=-1, hi=1, sweep=240, minor=0.2, major=1,
         labels=[(-1, "-1"), (0, "0"), (1, "+1")], red=None, text="BOOST", size=0.008),
]


def smoothstep(a, b, x):
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def dash(M):
    secs = []
    for i in range(29):
        x = -0.80 + 1.60 * i / 28
        w = smoothstep(-0.14, 0.08, x)                       # 0 driver side, 1 passenger side
        secs.append([(x, (1 - w) * a[0] + w * b[0], (1 - w) * a[1] + w * b[1]) for a, b in zip(DRIVER, PASSENGER)])
    top = loft("dash", secs, [M["dash"]], closed=False, flip=True, sharp_angle=55)
    parts = [top]
    # Round vents at each end, turned to the cabin.
    for x in (-0.70, 0.70):
        vent = lathe("vent", [(0.0, 0.004), (0.031, 0.004), (0.038, -0.004), (0.041, 0.0)], 24, [M["satin"]],
                     axis="Y")
        vent.data.transform(Matrix.Translation((x, 0.43, 0.86)))
        parts.append(vent)
    parts.append(prism(rounded_rect(0.36, 0.17, 0.02, 3), (0.44, 0.362, 0.72), (1, 0, 0), (0, 0, 1), (0, 1, 0),
                       0.004, "glovebox", [M["plastic"]]))
    parts.append(prism(rounded_rect(0.08, 0.02, 0.008, 2), (0.44, 0.357, 0.785), (1, 0, 0), (0, 0, 1), (0, 1, 0),
                       0.004, "glovebox_catch", [M["satin"]]))
    parts.append(prism(rounded_rect(1.2, 0.03, 0.012, 2), (0, 0.90, 0.931), (1, 0, 0), (0, 1, 0), (0, 0, 1),
                       0.003, "defrost", [M["trim"]]))
    return parts


def binnacle(M):
    """The hood over the dials and the dark panel they sit in, in dial coordinates."""
    panel = prism(rounded_rect(0.44, 0.15, 0.045), (0, 0.010, -0.006), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.006,
                  "cluster_panel", [M["dial"]])
    prof = [(0.17, 0.085), (0.02, 0.098), (-0.03, 0.112), (-0.075, 0.116), (-0.105, 0.104), (-0.10, 0.094),
            (-0.07, 0.101), (-0.03, 0.096), (0.0, 0.082), (0.17, 0.07)]
    secs = []
    for i in range(15):
        x = -0.25 + 0.50 * i / 14
        drop = 0.035 * (abs(x) / 0.25) ** 3          # the hood's ends curl down at the sides
        secs.append([(x, y, z - drop) for y, z in prof])
    visor = loft("visor", secs, [M["dash"]], caps=True, sharp_angle=50)
    return join("cluster", [panel, visor])


def dials(M):
    """(interior parts, needle nodes)"""
    parts, needles = [binnacle(M)], {}
    for d in DIALS:
        c = TACH + U * d["at"][0] + V * d["at"][1]
        dl = gauges.dial(d, M)
        dl.data.transform(Matrix.Translation(c) @ FRAME)
        parts.append(dl)
        nd = gauges.needle(d, M, c)
        nd.matrix_world = Matrix.Translation(c) @ FRAME
        needles[d["node"]] = nd
    parts[0].data.transform(Matrix.Translation(TACH) @ FRAME)
    return parts, needles


def screen(M):
    """The multi-function screen at the top of the stack, under its own hood, tipped to the driver."""
    c = Vector((0.0, 0.47, 0.0)) + Vector((math.sin(STACK_YAW), -math.cos(STACK_YAW), 0)) * 0.104
    c.z = 0.858
    tip = Matrix.Translation(c) @ Matrix.Rotation(STACK_YAW, 4, "Z") @ Matrix.Rotation(math.radians(70), 4, "X")
    parts = [prism(rounded_rect(0.17, 0.105, 0.014, 3), (0, 0, -0.012), (1, 0, 0), (0, 1, 0), (0, 0, 1), 0.014,
                   "screen_case", [M["dash"]]),
             prism(rounded_rect(0.13, 0.072, 0.006, 2), (0, 0, 0.0025), (1, 0, 0), (0, 1, 0), (0, 0, 1), 0.0005,
                   "screen", [M["lcd"]])]
    # Three bar graphs and their scales, drawn in the screen's plane.
    for i, fill in enumerate((0.62, 0.40, 0.55)):
        x = -0.04 + 0.04 * i
        parts.append(prism(rounded_rect(0.012, 0.044 * fill, 0.001, 1), (x, -0.024 + 0.022 * fill, 0.0034),
                           (1, 0, 0), (0, 1, 0), (0, 0, 1), 0.0002, "bar", [M["lcd_bar"]]))
        parts.append(prism(rounded_rect(0.016, 0.046, 0.001, 1), (x, -0.001, 0.0031), (1, 0, 0), (0, 1, 0),
                           (0, 0, 1), 0.0002, "bar_frame", [M["lcd_frame"]]))
    hood = prism(rounded_rect(0.18, 0.03, 0.01, 2), (0, 0.052, 0.012), (1, 0, 0), (0, 0, 1), (0, 1, 0), 0.012,
                 "screen_hood", [M["dash"]])
    parts.append(hood)
    s = join("mfd", parts)
    s.data.transform(tip)
    return [s]


def yawed(outline, cx, cy, z, yaw):
    c, s = math.cos(yaw), math.sin(yaw)
    return [(cx + a * c - b * s, cy + a * s + b * c, z) for a, b in outline]


def stack(M):
    """Centre stack under the screen: twin vents, the radio, the climate panel and its knobs."""
    out = rounded_rect(0.26, 0.20, 0.03, 3)
    body = loft("stack", [yawed(out, 0.0, 0.47, z, STACK_YAW) for z in (0.90, 0.64, 0.42)],
                [M["dash"]], caps=True, sharp_angle=50)
    nf = Vector((math.sin(STACK_YAW), -math.cos(STACK_YAW), 0))
    uf = Vector((math.cos(STACK_YAW), math.sin(STACK_YAW), 0))
    up = Vector((0, 0, 1))
    face = Vector((0, 0.47, 0)) + nf * 0.10
    parts = [body]
    for x, z, w, h, m in ((-0.058, 0.778, 0.095, 0.045, "trim"), (0.058, 0.778, 0.095, 0.045, "trim"),
                          (0.0, 0.70, 0.19, 0.052, "satin"), (0.0, 0.61, 0.21, 0.075, "plastic")):
        parts.append(prism(rounded_rect(w, h, 0.006, 2), face + uf * x + up * z, uf, up, nf, 0.004,
                           "stack_part", [M[m]]))
    for x in (-0.058, 0.058):
        for k in range(4):
            parts.append(prism(rounded_rect(0.085, 0.004, 0.001, 1), face + uf * x + up * (0.764 + 0.009 * k) + nf * 0.005,
                               uf, up, nf, 0.002, "louvre", [M["satin"]]))
    for x in (-0.068, 0.0, 0.068):
        knob = lathe("knob", [(0.0, -0.018), (0.019, -0.018), (0.021, 0.0)], 20, [M["satin"]], axis="Y")
        knob.data.transform(Matrix.Translation(face + uf * x + up * 0.61 + nf * 0.004) @
                            Matrix.Rotation(STACK_YAW, 4, "Z"))
        parts.append(knob)
    return parts


def console(M):
    """Tunnel console from the stack back to the armrest, the lever's boot and the handbrake."""
    secs = []
    for y, top in ((0.34, 0.43), (0.10, 0.425), (-0.25, 0.43), (-0.42, 0.44), (-0.48, 0.53), (-0.86, 0.545)):
        h = top - 0.19
        secs.append([(a, y, 0.19 + h / 2 + b) for a, b in rounded_rect(0.22, h, 0.03, 3)])
    body = loft("console", secs, [M["plastic"]], caps=True, sharp_angle=50)
    boot = lathe("boot", [(0.0, 0.065), (0.016, 0.062), (0.04, 0.035), (0.062, 0.004), (0.07, 0.0)], 24,
                 [M["leather"]], axis="Z")
    boot.data.transform(Matrix.Translation(LEVER))
    surround = prism(rounded_rect(0.17, 0.19, 0.03, 3), LEVER + Vector((0, 0, -0.001)), (1, 0, 0), (0, 1, 0),
                     (0, 0, 1), 0.003, "boot_ring", [M["satin"]])
    brake = arm((0.065, -0.20, 0.448), (0.065, -0.42, 0.50), 0.028, 0.03, M["satin"], "handbrake")
    grip = arm((0.065, -0.34, 0.482), (0.065, -0.43, 0.505), 0.034, 0.036, M["leather"], "handbrake_grip")
    return [body, boot, surround, brake, grip]


def steering_wheel(M):
    """Three spokes and a broad centre pad, built in its own frame: plane x-z, driver towards -y."""
    rim = lathe("rim", [(0.172 + 0.0175 * math.cos(2 * math.pi * i / 12), 0.0175 * math.sin(2 * math.pi * i / 12))
                        for i in range(13)], 56, [M["leather"]], axis="Y")
    pad_secs = []
    for y, s in ((0.035, 0.82), (0.012, 1.0), (-0.012, 1.0), (-0.032, 0.92), (-0.040, 0.80)):
        pad_secs.append([(a * s, y, b * s - 0.006) for a, b in rounded_rect(0.135, 0.105, 0.035, 4)])
    pad = loft("pad", pad_secs, [M["leather"]], caps=True, sharp_angle=60)
    parts = [rim, pad]
    for a, w in ((90, 0.052), (270, 0.052), (180, 0.03)):
        e = Vector((math.sin(math.radians(a)), 0, math.cos(math.radians(a))))
        p0, p1 = e * 0.05 + Vector((0, 0.01, 0)), e * 0.168 + Vector((0, 0.002, 0))
        d = (p1 - p0).normalized()
        side = Vector((e.z, 0, -e.x))
        for off in ((0.0,) if a != 180 else (-0.022, 0.022)):
            q0, q1 = p0 + side * off, p1 + side * off
            parts.append(prism(rounded_rect(w, 0.014, 0.006, 2), (q0 + q1) / 2, side, d.cross(side), d,
                               (q1 - q0).length / 2, "spoke", [M["satin"]]))
    w = join("steering_wheel", parts)
    w.matrix_world = Matrix.Translation(WHEEL_C) @ Matrix.Rotation(-COLUMN, 4, "X")
    return w


def column(M):
    """Column shroud with the signal stalk on the left and the wiper stalk on the right."""
    a = Vector((0, math.cos(COLUMN), -math.sin(COLUMN)))
    parts = [arm(WHEEL_C + a * 0.06, WHEEL_C + a * 0.40, 0.08, 0.09, M["plastic"], "column")]
    for sx in (-1, 1):
        root = WHEEL_C + a * 0.10 + Vector((sx * 0.035, 0, -0.01))
        tip = root + Vector((sx * 0.15, -0.03, -0.035))
        parts.append(arm(root, tip, 0.013, 0.013, M["satin"], "stalk"))
        parts.append(arm(tip - (tip - root).normalized() * 0.04, tip, 0.019, 0.019, M["plastic"], "stalk_tip"))
    return parts


def gear_lever(M):
    """coupe90's lever, whose knob carries the same six-speed gate, moved to this console."""
    lever = cockpit.gear_lever(M)
    lever.matrix_world = Matrix.Translation(LEVER)
    return lever


def pedals(M):
    parts = []
    for x, y, z, w, h in ((-0.53, 0.66, 0.30, 0.065, 0.07), (-0.39, 0.66, 0.30, 0.075, 0.075),
                          (-0.255, 0.70, 0.26, 0.05, 0.12)):
        n = Vector((0, -math.cos(math.radians(35)), math.sin(math.radians(35))))
        u = Vector((1, 0, 0))
        parts.append(prism(rounded_rect(w, h, 0.01, 2), (x, y, z), u, n.cross(u), n, 0.006, "pedal",
                           [M["metal"]]))
        parts.append(arm((x, y + 0.03, z + 0.04), (x, 0.76, 0.58), 0.018, 0.012, M["satin"], "pedal_arm"))
    return parts


def build(M):
    """(interior parts, needle nodes, steering_wheel, gear_lever)"""
    M["lcd"] = mat("lcd", "#06090c", rough=0.15, emit=("#0a1a24", 0.6))
    M["lcd_bar"] = mat("lcd_bar", "#7fd2ff", rough=0.4, emit=("#7fd2ff", 0.9))
    M["lcd_frame"] = mat("lcd_frame", "#2a4552", rough=0.4, emit=("#2a4552", 0.5))
    gauge_parts, needles = dials(M)
    parts = dash(M) + gauge_parts + screen(M) + stack(M) + console(M) + column(M) + pedals(M)
    return parts, needles, steering_wheel(M), gear_lever(M)
