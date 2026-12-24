"""Rebuild the coupe90 model and export coupe90.glb next to this script.

    blender -b -P assets/cars/coupe90/build.py

glTF: meters, y up, the car faces -z, origin on the ground under the middle
of the wheelbase. See assets/cars/README.md for the nodes the game reads and
assets/cars/kit/ for what the cars share. The body, wing, cabin and steering
wheel carry baked ambient occlusion as vertex colors (kit/ao.py).
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.dirname(HERE)]
sys.dont_write_bytecode = True

import body  # noqa: E402
import cabin  # noqa: E402
import cockpit  # noqa: E402
import details  # noqa: E402
import dials  # noqa: E402
import glass_lights  # noqa: E402
import layout  # noqa: E402
import mirrors  # noqa: E402
from kit import ao, common, glazing, scene, wheels  # noqa: E402


def build():
    scene.start()
    M = wheels.materials(common.materials(), "#b2b5b9")
    shell, ref = body.build(M)
    rims, calipers = wheels.fit(M, layout.TIRE_F, layout.TIRE_R, layout.AXLE_F, layout.AXLE_R, "star")
    glass, lamps, lamp_parts = glass_lights.build(shell, ref, M)
    wing, detail_parts = details.build(ref, M)
    quads, mirror_out, mirror_in = mirrors.build(M)
    gauges, needles = dials.build(M)
    dash_parts, steering, lever = cockpit.build(M)
    trim = cabin.build(ref, M)
    common.join("body", [shell, glazing.marks(glass)] + calipers + lamp_parts + detail_parts + mirror_out)
    common.join("interior", mirror_in + gauges + dash_parts + trim)
    bpy.data.objects.remove(ref)
    scene.driver(layout.EYE, layout.HEAD_ROOM)


if __name__ == "__main__":
    build()
    ao.bake(["body", "wing"], distance=0.3, floor=0.3)
    ao.bake(["interior", "steering_wheel"], distance=10.0, floor=0.22)
    scene.export(os.path.join(HERE, "coupe90.glb"))
