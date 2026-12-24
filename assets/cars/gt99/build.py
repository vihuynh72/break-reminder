"""Rebuild the gt99 model and export gt99.glb next to this script.

    blender -b -P assets/cars/gt99/build.py

glTF: meters, y up, the car faces -z, origin on the ground under the middle
of the wheelbase. See assets/cars/README.md for the nodes the game reads.
The body, wing, cabin and steering wheel carry baked ambient occlusion as
vertex colors (kit/ao.py).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.dirname(HERE)]
sys.dont_write_bytecode = True

import dash  # noqa: E402
import front  # noqa: E402
import lamps  # noqa: E402
import layout  # noqa: E402
import seats  # noqa: E402
import shell  # noqa: E402
import trim  # noqa: E402
import views  # noqa: E402
import wing  # noqa: E402
from kit import ao, common, glazing, parts, scene, wheels  # noqa: E402
from kit.lamps import materials as lamp_materials  # noqa: E402


def build():
    scene.start()
    M = lamp_materials(wheels.materials(common.materials(), "#6a6c6f", caliper="#a8741e"))
    M["gap"] = common.mat("shut_gap", "#070707", rough=0.8)
    body, ref = shell.build(M, front.cutters(M))
    front_size = dict(layout.TIRE, half_track=layout.HALF_TRACK_F, disc=0.162)
    rear_size = dict(layout.TIRE, half_track=layout.HALF_TRACK_R, disc=0.150)
    rims, calipers = wheels.fit(M, front_size, rear_size, layout.AXLE_F, layout.AXLE_R, "twin")
    # Everything is cut into the shell while it is whole, windows and all.
    lamp_nodes, units, covers = lamps.build(body, ref, M)
    plate = parts.plate(body, ref, 0.545, "RAIJIN", M)
    tail = parts.valance(body, ref, 0.385, 0.50, 0.075, M)
    for x in (-0.432, -0.324):
        tail += parts.exhaust(body, ref, x, 0.368, 0.044, M, both=False)
    glass = glazing.glass(body, M)
    rear_wing = wing.build(M)
    quads, mirror_out, mirror_in = views.build(ref, M)
    nose, lying = front.build(ref, M)
    dash_parts, needles, steering, lever = dash.build(M)
    cabin = seats.build(ref, M)
    common.join("body", [body] + calipers + tail + nose)
    common.join("skin", mirror_out + [glazing.marks(glass)] + plate + lying + trim.build(ref, M))
    common.join("interior", mirror_in + dash_parts + cabin)
    scene.driver(layout.EYE, layout.HEAD_ROOM)


if __name__ == "__main__":
    build()
    ao.shade_car()
    scene.export(os.path.join(HERE, "gt99.glb"))
