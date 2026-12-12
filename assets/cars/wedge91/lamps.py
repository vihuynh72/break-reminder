"""Glass and lamps.

Lenses are cut from the clean body shell, so they sit flush on the paint
and follow its curvature. The headlamps fold away under lids in the fender
tops, so the lamps that light with the headlight switch are the clear strips
at the front corners and the fog lamps under them. The tail is one smoked
band across the car: turn signals at the corners, tail and brake lamps next
in, reverse lamps either side of the middle. Each group the game lights is
its own node: lights_head, lights_tail, lights_brake, lights_turn_left/right.
"""
from mathutils import Vector

from common import join, mirror_x, patch, prism, rounded_rect, surface_frame
from glass_lights import both_sides, on_surface, split_by_material

BACK = Vector((0, 1, 0))


def glass(body, M):
    """One-sided glass: from inside, its back would veil the view out (see coupe90)."""
    g = split_by_material(body, M["glass"], "glass")
    M["glass"].use_backface_culling = True
    return g


def front(ref, M):
    """Clear corner strips with the turn signal at their outer end, and fog lamps under them."""
    frame = surface_frame(ref, (1.25, 2.75, 0.505), (-0.62, -1, -0.02))
    housing = both_sides(lambda: on_surface(ref, rounded_rect(0.40, 0.084, 0.034, 4), frame, "strip_housing",
                                            M["housing"], 0.0012))
    p, n, u, v = frame

    def lens(a0, a1, name, m):
        out = [(a + (a0 + a1) / 2, b) for a, b in rounded_rect(a1 - a0, 0.062, 0.025, 4)]
        return patch(ref, prism(out, p, u, v, n, 0.15), name, m, 0.0026)

    # The frame's u runs towards the middle here: the turn signal is the outer end.
    head = lens(-0.07, 0.178, "head", M["head"])
    turn = lens(-0.178, -0.078, "turn", M["turn"])
    fog_frame = surface_frame(ref, (0.66, 3.0, 0.27), (-0.12, -1, 0))
    fog = on_surface(ref, rounded_rect(0.15, 0.062, 0.012, 3), fog_frame, "fog", M["head"], 0.0026)
    fog_ring = both_sides(lambda: on_surface(ref, rounded_rect(0.166, 0.076, 0.016, 3), fog_frame, "fog_ring",
                                             M["housing"], 0.0014))
    heads = join("lights_head", [head, fog])
    heads = join("lights_head", [heads, mirror_x(heads, "head_l")])
    return list(housing) + list(fog_ring), heads, turn


def side_markers(ref, M):
    """Amber markers on the front corners, red reflectors on the rear quarters."""
    p, n, u, v = surface_frame(ref, (1.5, 1.80, 0.47), (-1, 0, 0))
    amber = patch(ref, prism(rounded_rect(0.07, 0.022, 0.01, 3), p, u, v, n, 0.1), "marker", M["turn"], 0.0018)
    p, n, u, v = surface_frame(ref, (1.5, -1.95, 0.55), (-1, 0, 0))
    red = patch(ref, prism(rounded_rect(0.085, 0.03, 0.013, 3), p, u, v, n, 0.1), "reflector", M["tail"],
                0.0018)
    return amber, red


def tail(ref, M):
    """The smoked band and the lenses in it, right side; the middle garnish is whole."""
    def band(x0, x1, z0, z1, name, m, off, r=0.012):
        o = rounded_rect(x1 - x0, z1 - z0, r, 3)
        c = Vector(((x0 + x1) / 2, -2.6, (z0 + z1) / 2))
        return patch(ref, prism(o, c, (1, 0, 0), (0, 0, 1), BACK, 0.56), name, M[m], off)

    garnish = band(-0.905, 0.905, 0.672, 0.818, "tail_band", "smoke", 0.0012, 0.02)
    parts = {
        "tail": [band(0.40, 0.735, 0.748, 0.808, "tail", "tail", 0.0028)],
        "brake": [band(0.40, 0.735, 0.684, 0.744, "brake", "brake_lamp", 0.0028)],
        "turn": [band(0.742, 0.905, 0.684, 0.808, "turn", "turn", 0.0028)],
        "reverse": [band(0.215, 0.335, 0.688, 0.802, "reverse", "reverse", 0.0028)],
        "bezel": [band(0.392, 0.912, 0.678, 0.814, "bezel", "housing", 0.002)],
    }
    return garnish, parts


def build(body, ref, M):
    """Returns (glass, lamp nodes by name, parts that join the body)."""
    g = glass(body, M)
    housings, head, turn_fr = front(ref, M)
    amber, red = side_markers(ref, M)
    garnish, tp = tail(ref, M)
    left = {k: [mirror_x(o, o.name + "_l") for o in v] for k, v in tp.items()}
    left["turn"] += [mirror_x(turn_fr, "turn_fl"), mirror_x(amber, "marker_l")]
    nodes = {
        "lights_head": head,
        "lights_tail": join("lights_tail", tp["tail"] + left["tail"]),
        "lights_brake": join("lights_brake", tp["brake"] + left["brake"]),
        "lights_turn_right": join("lights_turn_right", [turn_fr, amber] + tp["turn"]),
        "lights_turn_left": join("lights_turn_left", left["turn"]),
    }
    extra = housings + [garnish, red, mirror_x(red, "reflector_l")] + tp["bezel"] + left["bezel"]
    extra += tp["reverse"] + left["reverse"]
    return g, nodes, extra
