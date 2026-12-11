"""Rebuild the coupe90 model and export coupe90.glb next to this script.

    blender -b -P assets/cars/coupe90/build.py
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.dont_write_bytecode = True

import body  # noqa: E402
import common  # noqa: E402
import details  # noqa: E402
import glass_lights  # noqa: E402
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
    common.join("body", [shell] + calipers + lamp_parts + detail_parts + mirror_out)
    common.join("interior", mirror_in)
    bpy.data.objects.remove(ref)


def export(path=os.path.join(HERE, "coupe90.glb")):
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", export_yup=True,
                              export_apply=True, export_texcoords=True, export_normals=True,
                              export_materials="EXPORT", export_cameras=False, export_lights=False)
    tris = sum(common.tri_count(o) for o in bpy.data.objects if o.type == "MESH")
    print(f"exported {path}: {tris} triangles")


if __name__ == "__main__":
    build()
    export()
