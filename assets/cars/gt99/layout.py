"""The gt99's layout, from game/crates/vehicle/src/cars/gt99.rs: origin on the
ground under the middle of the wheelbase, Blender axes (x right, y forward, z up).

The part scripts share coupe90's helpers (materials, lofts, lathes, patches)
from ../coupe90; only this car's numbers live here.
"""
import os
import sys

from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
SHARED = os.path.join(os.path.dirname(HERE), "coupe90")
for p in (SHARED, HERE):
    if p not in sys.path:
        sys.path.insert(0, p)

WHEELBASE = 2.665
AXLE_F = WHEELBASE / 2
AXLE_R = -WHEELBASE / 2
RIM_R = 18 * 0.0254 / 2
TIRE = dict(width=0.245, radius=RIM_R + 0.245 * 0.40)
HALF_TRACK_F, HALF_TRACK_R = 0.740, 0.745

LENGTH, WIDTH, HEIGHT = 4.60, 1.785, 1.36
NOSE, TAIL = 2.27, -2.33                  # front and rear faces, front overhang 0.94

# Driver's eye, left seat, and the box it may move in (centre, half sizes).
EYE = Vector((-0.37, -0.38, 1.13))
HEAD_ROOM = (Vector((-0.195, -0.315, 1.125)), Vector((0.325, 0.185, 0.065)))
