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
import lamps  # noqa: E402
import layout  # noqa: E402
import mirrors  # noqa: E402
from kit import ao, common, glazing, light, scene, wheels  # noqa: E402
from kit.lamps import materials as lamp_materials  # noqa: E402


def build():
    scene.start()
    M = lamp_materials(wheels.materials(common.materials(), "#b2b5b9"))
    shell, ref = body.build(M)
    rims, calipers = wheels.fit(M, **layout.WHEELS)
    # Everything is cut into the shell while it is whole, windows and all.
    lamp_nodes, units, covers = lamps.build(shell, ref, M)
    wing, solid, lying = details.build(shell, ref, M)
    glass = glazing.glass(shell, M)
    quads, mirror_out, mirror_in = mirrors.build(M)
    gauges, needles = dials.build(M)
    dash_parts, steering, lever = cockpit.build(M)
    trim = cabin.build(ref, M)
    common.join("body", [shell] + calipers + solid)
    common.join("skin", mirror_out + [glazing.marks(glass)] + lying)
    common.join("interior", mirror_in + gauges + dash_parts + trim)
    scene.driver(layout.EYE, layout.HEAD_ROOM)


if __name__ == "__main__":
    build()
    ao.shade_car()
    scene.export(os.path.join(HERE, "coupe90.glb"))
    light.export(os.path.join(HERE, "coupe90"), bpy.data.objects["ref"], layout)
