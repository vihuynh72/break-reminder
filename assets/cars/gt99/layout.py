"""The gt99's layout, from game/crates/vehicle/src/cars/gt99.rs: origin on the
ground under the middle of the wheelbase, Blender axes (x right, y forward, z up).
"""
from mathutils import Vector

WHEELBASE = 2.665
AXLE_F = WHEELBASE / 2
AXLE_R = -WHEELBASE / 2
RIM_R = 18 * 0.0254 / 2
TIRE = dict(width=0.245, radius=RIM_R + 0.245 * 0.40, rim=RIM_R)
HALF_TRACK_F, HALF_TRACK_R = 0.740, 0.745
WHEELS = dict(front=dict(TIRE, half_track=HALF_TRACK_F, disc=0.162), rear=dict(TIRE, half_track=HALF_TRACK_R, disc=0.150),
              axle_f=AXLE_F, axle_r=AXLE_R, design="twin")
ARCH = (0.364, 0.364)          # radius of the wheel arches, front and rear
# For the lighter versions: the doors' front and rear lines along the car, and the trunk's gap: half
# its width, its foot and its top.
DOORS = (0.955, -0.43)
GATE = (0.345, 0.745, 0.95)

LENGTH, WIDTH, HEIGHT = 4.60, 1.785, 1.36
NOSE, TAIL = 2.27, -2.33                  # front and rear faces, front overhang 0.94

# Driver's eye, left seat, and the box it may move in (centre, half sizes).
EYE = Vector((-0.37, -0.38, 1.13))
HEAD_ROOM = (Vector((-0.195, -0.315, 1.125)), Vector((0.325, 0.185, 0.065)))
