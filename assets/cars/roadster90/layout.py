"""Where everything sits on the roadster90, and the shared helpers it borrows.

Blender axes: x right, y forward, z up; origin on the ground under the
middle of the wheelbase. Sizes from game/crates/vehicle/src/cars/roadster90.rs:
2.265 m wheelbase, 185/60R14 tires, 3.95 m long, 1.675 m wide.
"""
from mathutils import Vector

from kit import common

WHEELBASE = 2.265
AXLE_F = WHEELBASE / 2
AXLE_R = -WHEELBASE / 2
RIM_R = 14 * 0.0254 / 2
TIRE_F = dict(half_track=0.7025, width=0.185, radius=RIM_R + 0.185 * 0.60, rim=RIM_R, disc=0.1175)
TIRE_R = dict(half_track=0.710, width=0.185, radius=RIM_R + 0.185 * 0.60, rim=RIM_R, disc=0.1155)

WHEELS = dict(front=TIRE_F, rear=TIRE_R, axle_f=AXLE_F, axle_r=AXLE_R, design="club", nuts=4)
ARCH = (0.335, 0.335)          # radius of the wheel arches, front and rear
# For the lighter versions: the doors' front and rear lines along the car, and the trunk's gap: half
# its width, its foot and its top.
DOORS = (0.66, -0.48)
GATE = (0.58, 0.466, 0.87)

Y_NOSE, Y_TAIL = 1.9375, -2.0125
HALF_WIDTH = 0.8375

# Driver's eye, left seat; the seat's hip point is 0.68 m below and 0.12 m ahead.
EYE = Vector((-0.355, -0.50, 1.05))
# The box the eye can move in: middle and half sizes.
HEAD_ROOM = (Vector((-0.21, -0.46, 1.09)), Vector((0.31, 0.14, 0.14)))

# Cockpit opening in plan: door tops at +-X_DOOR, from the windscreen base back.
X_DOOR = 0.640
Y_SCREEN, Y_OPEN_REAR = 0.40, -0.985


def materials():
    """The kit's materials with this car's paint, top and seat colors."""
    M = common.materials()
    M["paint"].node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (
        *common.srgb("#1d3f86"), 1)
    M["paint"].diffuse_color = (*common.srgb("#1d3f86"), 1)
    M["top"] = common.mat("soft_top", "#1c1d1f", rough=0.6)
    M["vinyl"] = common.mat("interior_vinyl", "#161617", rough=0.55)
    M["frame"] = common.mat("screen_frame", "#0e0e0f", rough=0.4)
    M["plate"] = common.mat("plate_recess", "#202123", rough=0.6)
    M["seat"] = common.mat("seat_cloth", "#1f2022", rough=0.95)
    M["seat_insert"] = common.mat("seat_cloth_insert", "#2b2c2f", rough=0.95)
    return M
