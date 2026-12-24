"""Glass and lamps.

Lenses are cut from the clean shell, so they sit flush on the paint and
follow its curvature. Each lamp group the game lights is its own node:
lights_head, lights_tail, lights_brake, lights_turn_left/right.
"""
from mathutils import Matrix

from kit.common import circle, join, lathe, mat, mirror_x, patch, prism, rounded_rect, surface_frame
from kit.glazing import glass
from trim import rounded_poly

FRONT, BACK = (0, 1, 0), (0, -1, 0)


def front_patch(ref, outline, name, material, offset, y=2.3):
    """The part of the front inside outline, an (x, z) shape seen from straight ahead."""
    return patch(ref, prism(outline, (0, y, 0), (1, 0, 0), (0, 0, 1), FRONT, 0.35), name, material, offset)


def rear_patch(ref, outline, name, material, offset):
    return patch(ref, prism(outline, (0, -2.3, 0), (1, 0, 0), (0, 0, 1), BACK, 0.35), name, material, offset)


# The right headlamp seen from ahead: a wedge, tall at the corner and narrowing to a point
# beside the grille.
HEADLAMP = [(0.37, 0.722), (0.760, 0.664), (0.792, 0.684), (0.796, 0.748), (0.775, 0.771), (0.350, 0.779),
            (0.322, 0.768)]


def headlamps(ref, M):
    # Seen through clear glass, the reflectors fill the lamp with bright metal.
    housing = front_patch(ref, rounded_poly(HEADLAMP, 0.018), "lamp_housing", M["reflector_chrome"], 0.0015)
    eyes = ((0.462, 0.742, 0.030), (0.640, 0.722, 0.042))
    rings = [front_patch(ref, circle(r + 0.008, 28, x, z), "lamp_ring", M["chrome"], 0.0028) for x, z, r in eyes]
    lenses = [front_patch(ref, circle(r, 28, x, z), "head", M["head"], 0.004) for x, z, r in eyes]
    side = front_patch(ref, circle(0.016, 16, 0.768, 0.716), "side_lamp", M["reverse"], 0.0028)
    head = join("lights_head", lenses)
    head = join("lights_head", [head, mirror_x(head, "head_l")])
    parts = [housing, side] + rings
    return parts + [mirror_x(o, o.name + "_l") for o in parts], head


def front_turns(ref, M):
    right = front_patch(ref, rounded_poly([(0.62, 0.538), (0.76, 0.538), (0.772, 0.566), (0.62, 0.566)], 0.008),
                        "turn_fr", M["turn"], 0.0015)
    p, n, u, v = surface_frame(ref, (2.0, 1.86, 0.60), (-1, 0, 0))
    repeater = patch(ref, prism(rounded_rect(0.05, 0.022, 0.009, 2), p, u, v, n, 0.1), "repeater", M["turn"],
                     0.0012)
    right = join("turn_fr", [right, repeater])
    return right, mirror_x(right, "turn_fl")


# Two round lamps a side: the outer one tail and brake, the inner one tail and turn.
TAILS = ((0.625, 0.84, 0.086, "brake"), (0.44, 0.84, 0.073, "turn"))


def tail_lamps(ref, M):
    """Each lamp a shallow drum standing out of the tail: a dark rim, a red ring and a domed centre."""
    parts = {"bezel": [], "tail": [], "brake": [], "turn": []}
    for x, z, r, centre in TAILS:
        p, n, u, v = surface_frame(ref, (x, -3.0, z), (0, 1, 0))
        place = Matrix((u, v, n)).transposed().to_4x4()
        place.translation = p - n * 0.002
        rim = [(r + 0.012, 0.0), (r + 0.012, 0.010), (r + 0.006, 0.014), (r, 0.013)]
        ring = [(r, 0.013), (r * 0.80, 0.0135), (r * 0.78, 0.011), (r * 0.56, 0.0115)]
        dome = [(r * 0.56, 0.0115), (r * 0.42, 0.016), (r * 0.2, 0.0185), (0.0, 0.019)]
        for key, prof, m in (("bezel", rim, M["satin"]), ("tail", ring, M["tail"]),
                             (centre, dome, M["brake_lamp"] if centre == "brake" else M["turn"])):
            ob = lathe(key, prof, 40, [m], axis="Z", sharp_angle=50)
            ob.data.transform(place)
            parts[key].append(ob)
    return parts


def rear_bumper_lamps(ref, M):
    """Reverse lamp left of the plate, a red reflector to the right; the plate between them."""
    rect = rounded_rect(0.12, 0.035, 0.008, 2)
    rev = rear_patch(ref, [(a - 0.40, b + 0.615) for a, b in rect], "reverse", M["reverse"], 0.0018)
    refl = rear_patch(ref, [(a + 0.40, b + 0.615) for a, b in rect], "reflector", M["reflector"], 0.0018)
    plate = rear_patch(ref, [(a, b + 0.52) for a, b in rounded_rect(0.33, 0.165, 0.012, 3)], "plate_recess",
                       M["trim"], 0.0012)
    blank = rear_patch(ref, [(a, b + 0.52) for a, b in rounded_rect(0.305, 0.152, 0.01, 3)], "plate",
                       M["plate"], 0.004)
    return rev, [refl, plate, blank]


def high_stop(ref, M):
    p, n, u, v = surface_frame(ref, (0, -2.17, 1.5), (0, 0, -1), up=(0, -1, 0))
    return patch(ref, prism(rounded_rect(0.20, 0.016, 0.006, 2), p, u, v, n, 0.1), "high_stop", M["brake_lamp"],
                 0.0015)


def build(body, ref, M):
    """Returns (glass, lamp nodes by name, parts that join the body)."""
    M["reflector"] = mat("reflector", "#6a0a08", rough=0.2)
    M["reflector_chrome"] = mat("lamp_reflector", "#9a9ea3", metallic=1.0, rough=0.22)
    M["plate"] = mat("plate", "#d6d6cf", rough=0.6)
    g = glass(body, M)
    housings, head = headlamps(ref, M)
    fr, fl = front_turns(ref, M)
    tp = tail_lamps(ref, M)
    left = {k: [mirror_x(o, o.name + "_l") for o in v] for k, v in tp.items()}
    rev, bumper = rear_bumper_lamps(ref, M)
    nodes = {
        "lights_head": head,
        "lights_tail": join("lights_tail", tp["tail"] + left["tail"]),
        "lights_brake": join("lights_brake", tp["brake"] + left["brake"] + [high_stop(ref, M)]),
        "lights_turn_right": join("lights_turn_right", [fr] + tp["turn"]),
        "lights_turn_left": join("lights_turn_left", [fl] + left["turn"]),
    }
    extra = housings + tp["bezel"] + left["bezel"] + [rev] + bumper
    return g, nodes, extra
