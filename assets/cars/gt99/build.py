"""Rebuild the gt99 model and export gt99.glb next to this script.

    blender -b -P assets/cars/gt99/build.py

glTF: meters, y up, the car faces -z, origin on the ground under the middle
of the wheelbase. See assets/cars/README.md for the nodes the game reads.
The body, wing, cabin and steering wheel carry baked ambient occlusion as
vertex colors (kit/ao.py).
"""
import os
import sys

import bpy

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
from kit import ao, common, glazing, scene, wheels  # noqa: E402


def build():
    scene.start()
    M = wheels.materials(common.materials(), "#6a6c6f", caliper="#a8741e")
    M["gap"] = common.mat("shut_gap", "#070707", rough=0.8)
    body, ref = shell.build(M, front.cutters(M))
    front_size = dict(layout.TIRE, half_track=layout.HALF_TRACK_F, disc=0.162)
    rear_size = dict(layout.TIRE, half_track=layout.HALF_TRACK_R, disc=0.150)
    rims, calipers = wheels.fit(M, front_size, rear_size, layout.AXLE_F, layout.AXLE_R, "twin")
    glass, lamp_nodes, lamp_parts = lamps.build(body, ref, M)
    rear_wing, exhaust = wing.build(M)
    quads, mirror_out, mirror_in = views.build(ref, M)
    parts = front.build(ref, M) + trim.build(ref, M)
    dash_parts, needles, steering, lever = dash.build(M)
    cabin = seats.build(ref, M)
    common.join("body", [body, glazing.marks(glass)] + calipers + lamp_parts + exhaust + parts + mirror_out)
    common.join("interior", mirror_in + dash_parts + cabin)
    bpy.data.objects.remove(ref)
    scene.driver(layout.EYE, layout.HEAD_ROOM)


if __name__ == "__main__":
    build()
    ao.bake(["body", "wing"], distance=0.3, floor=0.3)
    ao.bake(["interior", "steering_wheel"], distance=10.0, floor=0.22)
    scene.export(os.path.join(HERE, "gt99.glb"))
