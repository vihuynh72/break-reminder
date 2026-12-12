"""Rebuild the coupe90 model and export coupe90.glb next to this script.

    blender -b -P assets/cars/coupe90/build.py

glTF: meters, y up, the car faces -z, origin on the ground under the middle
of the wheelbase. driver_eye is an empty at the eye point the mirrors are
aimed from, and head_room a cube empty round the space it moves in. The body, wing, cabin and steering wheel carry baked ambient
occlusion as vertex colors (see ao.py).
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.dont_write_bytecode = True

import ao  # noqa: E402
import body  # noqa: E402
import cabin  # noqa: E402
import cockpit  # noqa: E402
import common  # noqa: E402
import details  # noqa: E402
import gauges  # noqa: E402
import glass_lights  # noqa: E402
import glazing  # noqa: E402
import mirrors  # noqa: E402
import wheels  # noqa: E402


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    common._mats.clear()
    common._cut = None
    M = common.materials()
    shell, ref = body.build(M)
    rims, calipers = wheels.build(M)
    glass, lamps, lamp_parts = glass_lights.build(shell, ref, M)
    wing, detail_parts = details.build(ref, M)
    quads, mirror_out, mirror_in = mirrors.build(M)
    dials, needles = gauges.build(M)
    dash_parts, steering, lever = cockpit.build(M)
    trim = cabin.build(ref, M)
    common.join("body", [shell, glazing.marks(glass)] + calipers + lamp_parts + detail_parts + mirror_out)
    common.join("interior", mirror_in + dials + dash_parts + trim)
    bpy.data.objects.remove(ref)
    eye = common.link(bpy.data.objects.new("driver_eye", None))
    eye.location = common.EYE
    # The box the eye moves in, 5 cm or more clear of the cabin: a cube empty
    # whose scale is the box's half size.
    room = common.link(bpy.data.objects.new("head_room", None))
    room.empty_display_type = "CUBE"
    room.location = (-0.135, -0.635, 1.065)
    room.scale = (0.385, 0.185, 0.065)


def export(path=os.path.join(HERE, "coupe90.glb")):
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", export_yup=True,
                              export_apply=True, export_texcoords=True, export_normals=True,
                              export_materials="EXPORT", export_cameras=False, export_lights=False,
                              export_extras=True, export_vertex_color="ACTIVE")
    tris = sum(common.tri_count(o) for o in bpy.data.objects if o.type == "MESH")
    print(f"exported {path}: {tris} triangles")
    print("nodes:", " ".join(sorted(o.name for o in bpy.data.objects)))


if __name__ == "__main__":
    build()
    ao.bake(["body", "wing"], distance=0.3, floor=0.3)
    ao.bake(["interior", "steering_wheel"], distance=10.0, floor=0.22)
    export()
