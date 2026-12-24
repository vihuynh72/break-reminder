"""The wedge91's layout and materials.

Blender axes: x right, y forward, z up; the origin is on the ground under
the middle of the wheelbase.
"""
from mathutils import Vector

from kit.common import mat

# From game/crates/vehicle/src/cars/wedge91.rs.
WHEELBASE = 2.53
AXLE_F = WHEELBASE / 2
AXLE_R = -WHEELBASE / 2
TIRE_F = dict(half_track=0.755, width=0.205, rim=15 * 0.0254 / 2, radius=15 * 0.0254 / 2 + 0.205 * 0.50)
TIRE_R = dict(half_track=0.765, width=0.225, rim=16 * 0.0254 / 2, radius=16 * 0.0254 / 2 + 0.225 * 0.50)
WHEELS = dict(front=TIRE_F, rear=TIRE_R, axle_f=AXLE_F, axle_r=AXLE_R, design="blade")
ARCH = (0.3345, 0.3535)        # radius of the wheel arches, front and rear
# For the lighter versions: the doors' front and rear lines along the car, and the gap of the deck's
# lid: half its width, its foot and its top.
DOORS = (0.853, -0.580)
GATE = (0.604, 0.80, 0.87)

# Driver's eye, left seat: the seat is low and close to the middle of the car.
EYE = Vector((-0.36, -0.25, 0.98))
# The box the eye may move in: (centre, half sizes).
HEAD_ROOM = (Vector((-0.325, -0.235, 0.98)), Vector((0.105, 0.095, 0.035)))


def materials():
    """Every material the car uses, by short name. Few, so that the car draws in few pieces: what
    only differs in shade is one material with tints (see kit/common.py)."""
    return dict(
        paint=mat("paint", "#b00c0c", rough=0.3, coat=0.3),
        # Blacks that reflect as much as a plain dielectric show the city's fill light as a pale
        # veil; the paint gets the same cure in the game (paint.rs).
        canopy=mat("canopy_black", "#070708", rough=0.3, coat=1.0, specular=0.08),
        trim=mat("trim_black", "#141415", rough=0.5, specular=0.08),
        glass=mat("glass", "#0d1418", rough=0.03, alpha=0.45),
        tip=mat("bright_metal", "#c4c6ca", metallic=1.0, rough=0.2),
        head=mat("lamp_head", "#d9dde2", metallic=0.6, rough=0.12),
        # Colored lenses as glossy as glass would turn white in the shade, for the same reason.
        tail=mat("lamp_tail", "#7a0a10", rough=0.12, specular=0.1),
        brake_lamp=mat("lamp_brake", "#86090f", rough=0.12, specular=0.1),
        turn=mat("lamp_turn", "#a04408", rough=0.12, specular=0.1),
        reverse=mat("lamp_reverse", "#7d7678", rough=0.2, specular=0.1),
        smoke=mat("lamp_smoke", "#5c0a10", rough=0.12, specular=0.1),
        plate=mat("plate", "#d9d9d4", rough=0.45),
        mirror=mat("mirror_glass", "#c8ccd0", metallic=1.0, rough=0.02),
        dash=mat("interior_dash", "#1c1d1f", rough=0.68),
        plastic=mat("interior_plastic", "#34363a", rough=0.5),
        leather=mat("interior_leather", "#9a6a42", rough=0.52),
        lining=mat("interior_lining", "#38393c", rough=0.95),
        dial=mat("dial_face", "#0b0b0c", rough=0.5),
        marking=mat("dial_marking", "#f2f2f2", rough=0.5, emit=("#f2f2f2", 0.35)),
        needle=mat("needle", "#ff4a10", rough=0.4, emit=("#ff4a10", 0.6)),
        metal=mat("metal", "#8a8c8f", metallic=1.0, rough=0.35),
    )
