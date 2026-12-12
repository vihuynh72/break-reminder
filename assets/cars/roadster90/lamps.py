"""Lamps, cut from the clean shell so they sit flush and follow its curves.

The headlamps fold away under lids in the hood, so the lamps that light at
the front are the clear lenses at the bumper's corners. At the back, each
oval lamp has a red tail lens with a round brake lens in it, an amber turn
signal and a clear reverse lamp.
"""
from common import circle, join, mirror_x, rounded_rect, surface_frame
from glass_lights import both_sides, on_surface
from shape import superellipse as oval

Y_TAIL_FACE = -3.0


def clip(outline, lo, hi):
    """The part of a convex outline with lo <= a <= hi."""
    def cut(pts, keep, at):
        out = []
        for i, p in enumerate(pts):
            q = pts[(i + 1) % len(pts)]
            if keep(p):
                out.append(p)
            if keep(p) != keep(q):
                t = (at - p[0]) / (q[0] - p[0])
                out.append((at, p[1] + t * (q[1] - p[1])))
        return out
    return cut(cut(outline, lambda p: p[0] >= lo, lo), lambda p: p[0] <= hi, hi)


def front(ref, M):
    """Clear lenses on the bumper corners, amber at their inner ends, and amber side markers."""
    # u runs towards the centre line here.
    frame = surface_frame(ref, (1.05, 3.0, 0.468), (-0.40, -1, -0.02))
    lens = oval(0.205, 0.064)
    housing = both_sides(lambda: on_surface(ref, oval(0.219, 0.078), frame, "lamp_bezel", M["housing"], 0.0012))
    clear = on_surface(ref, clip(lens, -1, 0.045), frame, "head", M["head"], 0.0026)
    amber = on_surface(ref, clip(lens, 0.045, 1), frame, "turn_f", M["turn"], 0.0026)
    marker = on_surface(ref, rounded_rect(0.075, 0.026, 0.011), surface_frame(ref, (2.0, 1.63, 0.37), (-1, 0, 0)),
                        "marker_f", M["turn"], 0.0015)
    return list(housing), (clear, mirror_x(clear, "head_l")), (amber, marker)


def tail(ref, M):
    """One oval lamp a side on the tail face, and the red side reflectors."""
    frame = surface_frame(ref, (0.54, Y_TAIL_FACE, 0.715), (0, 1, 0))
    lens = oval(0.36, 0.125)

    def lens_patch(outline, name, material, off):
        return on_surface(ref, outline, frame, name, material, off)
    parts = dict(
        bezel=lens_patch(oval(0.376, 0.141), "tail_bezel", M["housing"], 0.0012),
        tail=lens_patch(clip(lens, 0.0, 1), "tail", M["tail"], 0.0024),
        turn=lens_patch(clip(lens, -0.085, 0.0), "turn_r", M["turn"], 0.0024),
        reverse=lens_patch(clip(lens, -1, -0.085), "reverse", M["reverse"], 0.0024),
        ring=lens_patch(circle(0.044, 32, 0.095), "brake_ring", M["chrome"], 0.0032),
        brake=lens_patch(circle(0.036, 32, 0.095), "brake", M["brake_lamp"], 0.0040),
        reflector=on_surface(ref, rounded_rect(0.07, 0.024, 0.01), surface_frame(ref, (2.0, -1.70, 0.40), (-1, 0, 0)),
                             "reflector", M["tail"], 0.0015),
    )
    return parts


def third_brake(ref, M):
    """A thin red bar on the trunk lid's back edge."""
    frame = surface_frame(ref, (0, -3.0, 1.45), (0, 1.0, -0.62))
    return on_surface(ref, rounded_rect(0.17, 0.020, 0.008), frame, "brake_high", M["brake_lamp"], 0.0015)


def build(ref, M):
    """(lamp nodes by name, parts that join the body)"""
    housings, head, (amber_f, marker_f) = front(ref, M)
    t = tail(ref, M)
    left = {k: mirror_x(o, o.name + "_l") for k, o in t.items()}
    front_left = [mirror_x(amber_f, "turn_fl"), mirror_x(marker_f, "marker_fl")]
    nodes = {
        "lights_head": join("lights_head", list(head)),
        "lights_tail": join("lights_tail", [t["tail"], left["tail"], t["reflector"], left["reflector"]]),
        "lights_brake": join("lights_brake", [t["brake"], left["brake"], third_brake(ref, M)]),
        "lights_turn_right": join("lights_turn_right", [amber_f, marker_f, t["turn"]]),
        "lights_turn_left": join("lights_turn_left", front_left + [left["turn"]]),
    }
    extra = housings + [t["bezel"], left["bezel"], t["ring"], left["ring"], t["reverse"], left["reverse"]]
    return nodes, extra
