"""Rebuild the gt99 model and export gt99.glb next to this script.

    blender -b -P assets/cars/gt99/build.py

glTF: meters, y up, the car faces -z, origin on the ground under the middle
of the wheelbase. See assets/cars/README.md for the nodes the game reads.
The body carries baked ambient occlusion as vertex colors (coupe90/ao.py).
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.dont_write_bytecode = True

import layout  # noqa: E402  (puts coupe90's shared helpers on the path)
import ao  # noqa: E402
import common  # noqa: E402
import glass_lights  # noqa: E402
import rims  # noqa: E402
import shell  # noqa: E402


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    common._mats.clear()
    common._cut = None
    M = common.materials()
    body, ref = shell.build(M)
    glass_lights.glass(body, M)
    wheels, calipers = rims.build(M)
    common.join("body", [body] + calipers)
    bpy.data.objects.remove(ref)
    eye = common.link(bpy.data.objects.new("driver_eye", None))
    eye.location = layout.EYE
    room = common.link(bpy.data.objects.new("head_room", None))
    room.empty_display_type = "CUBE"
    room.location, room.scale = layout.HEAD_ROOM


def export(path=os.path.join(HERE, "gt99.glb")):
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", export_yup=True,
                              export_apply=True, export_texcoords=True, export_normals=True,
                              export_materials="EXPORT", export_cameras=False, export_lights=False,
                              export_extras=True, export_vertex_color="ACTIVE")
    tris = sum(common.tri_count(o) for o in bpy.data.objects if o.type == "MESH")
    print(f"exported {path}: {tris} triangles")
    print("nodes:", " ".join(sorted(o.name for o in bpy.data.objects)))


if __name__ == "__main__":
    build()
    ao.bake(["body"], distance=0.3, floor=0.3)
    export()
