"""Rebuild the roadster90 model and export roadster90.glb next to this script.

    blender -b -P assets/cars/roadster90/build.py

Exported as assets/cars/README.md asks: meters, y up, the car facing -z,
origin on the ground under the middle of the wheelbase. driver_eye and
head_room are empties. The body and the interior carry baked ambient
occlusion as vertex colors (kit/ao.py).
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.dirname(HERE)]
sys.dont_write_bytecode = True

import dash  # noqa: E402
import dials  # noqa: E402
import lamps  # noqa: E402
import layout  # noqa: E402
import screen  # noqa: E402
import shape  # noqa: E402
import trim  # noqa: E402
import tub  # noqa: E402
from kit import ao, common, glazing, light, parts, scene, wheels  # noqa: E402
from kit.lamps import materials as lamp_materials  # noqa: E402


def build():
    scene.start()
    M = lamp_materials(wheels.materials(layout.materials(), "#c6c8ca", caliper="#6f7174"))
    body, ref = shape.build(M)
    rims, calipers = wheels.fit(M, **layout.WHEELS)
    lamp_nodes, units, covers, wells = lamps.build(body, ref, M)
    plate = parts.plate(body, ref, 0.60, "SORAMI", M)
    exhaust = parts.exhaust(body, ref, 0.42, 0.352, 0.034, M, both=False)
    glass, quads, frame, screen_inside = screen.build(ref, M)
    strips, details = trim.build(ref, M)
    gauges, needles = dials.build(M)
    dash_parts, steering, lever = dash.build(M)
    cabin = tub.build(body, M)
    common.join("body", [body] + calipers + exhaust + frame + details)
    common.join("skin", [glazing.marks(glass)] + strips + plate + wells)
    common.join("interior", cabin + gauges + dash_parts + screen_inside)
    scene.driver(layout.EYE, layout.HEAD_ROOM)


if __name__ == "__main__":
    build()
    ao.shade_car()
    scene.export(os.path.join(HERE, "roadster90.glb"))
    light.export(os.path.join(HERE, "roadster90"), bpy.data.objects["ref"], layout)
