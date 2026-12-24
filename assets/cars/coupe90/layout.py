"""Where everything sits on the coupe90, from game/crates/vehicle/src/cars/coupe90.rs.

Blender axes: x right, y forward, z up; origin on the ground under the
middle of the wheelbase.
"""
from mathutils import Vector

WHEELBASE = 2.55
AXLE_F = WHEELBASE / 2
AXLE_R = -WHEELBASE / 2
RIM_R = 17 * 0.0254 / 2
TIRE_F = dict(half_track=0.760, width=0.235, radius=RIM_R + 0.235 * 0.45, rim=RIM_R)
TIRE_R = dict(half_track=0.7625, width=0.255, radius=RIM_R + 0.255 * 0.40, rim=RIM_R)

WHEELS = dict(front=TIRE_F, rear=TIRE_R, axle_f=AXLE_F, axle_r=AXLE_R, design="star")
ARCH = (0.372, 0.372)          # radius of the wheel arches, front and rear
# For the lighter versions: the doors' front and rear lines along the car, and the trunk's gap: half
# its width, its foot and its top.
DOORS = (0.56, -0.955)
GATE = (0.70, 0.885, 1.0)

# Driver's eye, left seat, low enough that the windscreen fills the view ahead.
EYE = Vector((-0.37, -0.70, 1.07))
# The box the eye can move in: middle and half sizes.
HEAD_ROOM = (Vector((-0.135, -0.635, 1.065)), Vector((0.385, 0.185, 0.065)))
