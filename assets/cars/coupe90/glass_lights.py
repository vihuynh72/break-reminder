"""Glass and lamps.

Lenses are cut from a copy of the clean body shell, so they sit flush on the
paint and follow its curvature. Each lamp group the game lights up is its own
node: lights_head, lights_tail, lights_brake, lights_turn_left/right.
"""
import math

from mathutils import Vector

from kit.common import (both_sides, circle, join, mirror_x, on_surface, patch, prism, rounded_rect,
                        split_by_material, surface_frame)  # noqa: F401  (wedge91 takes the unused one from here)
from kit.glazing import glass


def teardrop(c1, r1, c2, r2, n=14):
    """Outline around two circles, c1 to the right of c2, counter-clockwise."""
    pts = [(c1[0] + r1 * math.cos(a), c1[1] + r1 * math.sin(a))
           for a in (math.radians(-90 + 180 * i / n) for i in range(n + 1))]
    pts += [(c2[0] + r2 * math.cos(a), c2[1] + r2 * math.sin(a))
            for a in (math.radians(90 + 180 * i / n) for i in range(n + 1))]
    return pts


def headlamps(ref, M):
    """Swept teardrop housing on each front corner with two round projectors."""
    frame = surface_frame(ref, (1.15, 2.95, 0.60), (-0.5, -1, -0.06))
    housing = both_sides(lambda: on_surface(
        ref, teardrop((0.12, 0.0), 0.062, (-0.26, 0.018), 0.034), frame, "lamp_housing", M["housing"], 0.0015))
    eyes = ((0.12, 0.0, 0.044), (0.01, 0.006, 0.036), (-0.09, 0.011, 0.028))
    rings = [both_sides(lambda e=e: on_surface(
        ref, circle(e[2] + 0.007, 28, e[0], e[1]), frame, "lamp_ring", M["chrome"], 0.0025)) for e in eyes]
    lenses = [on_surface(ref, circle(e[2], 28, e[0], e[1]), frame, "head", M["head"], 0.0035) for e in eyes]
    head = join("lights_head", lenses)
    head = join("lights_head", [head, mirror_x(head, "head_l")])
    return list(housing) + [o for pair in rings for o in pair], head


def front_turns(ref, M):
    frame = surface_frame(ref, (1.05, 2.9, 0.41), (-0.5, -1, 0.0))
    right = on_surface(ref, rounded_rect(0.13, 0.032, 0.014), frame, "turn_fr", M["turn"], 0.0015)
    return right, mirror_x(right, "turn_fl")


def tail(ref, M):
    """Dark panel across the tail with two round lamps a side."""
    back = Vector((0, 1, 0))
    panel = patch(ref, prism(rounded_rect(1.64, 0.20, 0.07), (0, -2.0, 0.755), (1, 0, 0), (0, 0, 1), back, 0.5),
                  "tail_panel", M["satin"], 0.0012)
    parts = {"bezel": [], "tail": [], "brake": [], "turn": [], "reverse": []}
    for x, ring, centre in ((0.60, "tail", "brake"), (0.38, "turn", "reverse")):
        p, n, u, v = surface_frame(ref, (x, -3.0, 0.755), (0, 1, 0))
        for key, r, off, m in (("bezel", 0.080, 0.0024, "chrome"), (ring, 0.073, 0.0034, ring),
                               (centre, 0.040, 0.0044, "brake_lamp" if centre == "brake" else centre)):
            parts[key].append(patch(ref, prism(circle(r, 36), p, u, v, n, 0.15), key, M[m], off))
    return panel, parts


def build(body, ref, M):
    """Returns (glass, lamp nodes by name, parts that join the body)."""
    g = glass(body, M)
    housings, head = headlamps(ref, M)
    fr, fl = front_turns(ref, M)
    panel, tp = tail(ref, M)
    left = {k: [mirror_x(o, o.name + "_l") for o in v] for k, v in tp.items()}
    nodes = {
        "lights_head": head,
        "lights_tail": join("lights_tail", tp["tail"] + left["tail"]),
        "lights_brake": join("lights_brake", tp["brake"] + left["brake"]),
        "lights_turn_right": join("lights_turn_right", [fr] + tp["turn"]),
        "lights_turn_left": join("lights_turn_left", [fl] + left["turn"]),
    }
    extra = housings + [panel] + tp["bezel"] + left["bezel"] + tp["reverse"] + left["reverse"]
    return g, nodes, extra
