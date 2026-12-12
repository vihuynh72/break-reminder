"""The wedge91's layout and materials. The general helpers come from
coupe90/common.py, which build.py puts on the import path.

Blender axes: x right, y forward, z up; the origin is on the ground under
the middle of the wheelbase.
"""
from mathutils import Vector

from common import mat

# From game/crates/vehicle/src/cars/wedge91.rs.
WHEELBASE = 2.53
AXLE_F = WHEELBASE / 2
AXLE_R = -WHEELBASE / 2
TIRE_F = dict(half_track=0.755, width=0.205, rim=15 * 0.0254 / 2, radius=15 * 0.0254 / 2 + 0.205 * 0.50)
TIRE_R = dict(half_track=0.765, width=0.225, rim=16 * 0.0254 / 2, radius=16 * 0.0254 / 2 + 0.225 * 0.50)

# Driver's eye, left seat: the seat is low and close to the middle of the car.
EYE = Vector((-0.36, -0.25, 1.0))
# The box the eye may move in: (centre, half sizes).
HEAD_ROOM = (Vector((-0.34, -0.25, 1.0)), Vector((0.12, 0.10, 0.04)))


def materials():
    """Every material the car uses, by short name."""
    M = dict(
        paint=mat("paint", "#b00c0c", rough=0.3, coat=0.3),
        canopy=mat("canopy_black", "#060607", rough=0.3),
        trim=mat("trim_black", "#121212", rough=0.55),
        satin=mat("trim_satin", "#1c1c1e", rough=0.35),
        glass=mat("glass", "#0d1418", rough=0.03, alpha=0.32),
        rubber=mat("rubber", "#141414", rough=0.85),
        chrome=mat("chrome", "#e8e8e8", metallic=1.0, rough=0.08),
        tip=mat("exhaust_tip", "#6b6d70", metallic=1.0, rough=0.3),
        alloy=mat("alloy", "#8f9399", metallic=1.0, rough=0.45),
        brake=mat("brake_disc", "#3a3c3f", metallic=0.3, rough=0.6),
        caliper=mat("caliper", "#2a2b2d", metallic=0.5, rough=0.45),
        head=mat("lamp_head", "#d9dde2", metallic=0.6, rough=0.12),
        tail=mat("lamp_tail", "#4a0508", rough=0.1),
        brake_lamp=mat("lamp_brake", "#5a0609", rough=0.1),
        turn=mat("lamp_turn", "#9a4a0c", rough=0.1),
        reverse=mat("lamp_reverse", "#5a5456", rough=0.25),
        smoke=mat("lamp_smoke", "#24080a", rough=0.08),
        housing=mat("lamp_housing", "#2a2c2f", metallic=0.8, rough=0.3),
        mirror=mat("mirror_glass", "#c8ccd0", metallic=1.0, rough=0.02),
        dash=mat("interior_dash", "#1a1b1d", rough=0.75),
        plastic=mat("interior_plastic", "#242528", rough=0.6),
        leather=mat("interior_leather", "#1c1c1e", rough=0.5),
        leather_insert=mat("interior_leather_insert", "#2a2b2e", rough=0.55),
        lining=mat("interior_lining", "#2e2f32", rough=0.95),
        carpet=mat("interior_carpet", "#1a1a1b", rough=1.0),
        dial=mat("dial_face", "#0b0b0c", rough=0.5),
        marking=mat("dial_marking", "#f2f2f2", rough=0.5, emit=("#f2f2f2", 0.35)),
        redline=mat("dial_redline", "#e01010", rough=0.5),
        needle=mat("needle", "#ff4a10", rough=0.4, emit=("#ff4a10", 0.6)),
        metal=mat("metal", "#8a8c8f", metallic=1.0, rough=0.35),
    )
    # A black that reflects as much as a plain dielectric shows the city's fill light as
    # a pale veil; the paint gets the same cure in the game (paint.rs). The glTF export
    # carries this as KHR_materials_specular, which the game reads as reflectance.
    for name in ("canopy", "trim", "satin", "rubber", "brake"):
        M[name].node_tree.nodes["Principled BSDF"].inputs["Specular IOR Level"].default_value = 0.08
    return M
