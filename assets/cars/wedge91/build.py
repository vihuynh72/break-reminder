"""Rebuild the wedge91 model and export wedge91.glb next to this script.

    blender -b -P assets/cars/wedge91/build.py

The general helpers (materials, meshes, curves, the ambient occlusion bake)
are coupe90's; see assets/cars/README.md for what the game reads.
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "coupe90")]
sys.dont_write_bytecode = True

import common  # noqa: E402
import layout  # noqa: E402
import shell  # noqa: E402


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    common._mats.clear()
    common._cut = None
    M = layout.materials()
    body, ref = shell.build(M)
    bpy.data.objects.remove(ref)
    eye = common.link(bpy.data.objects.new("driver_eye", None))
    eye.location = layout.EYE
    room = common.link(bpy.data.objects.new("head_room", None))
    room.empty_display_type = "CUBE"
    room.location, room.scale = layout.HEAD_ROOM


def export(path=os.path.join(HERE, "wedge91.glb")):
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", export_yup=True,
                              export_apply=True, export_texcoords=True, export_normals=True,
                              export_materials="EXPORT", export_cameras=False, export_lights=False,
                              export_extras=True, export_vertex_color="ACTIVE")
    tris = sum(common.tri_count(o) for o in bpy.data.objects if o.type == "MESH")
    print(f"exported {path}: {tris} triangles")
    print("nodes:", " ".join(sorted(o.name for o in bpy.data.objects)))


if __name__ == "__main__":
    build()
    export()
