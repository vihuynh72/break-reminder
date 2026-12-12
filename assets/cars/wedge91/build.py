"""Rebuild the wedge91 model and export wedge91.glb next to this script.

    blender -b -P assets/cars/wedge91/build.py

The general helpers (materials, meshes, curves, the ambient occlusion bake)
are coupe90's; see assets/cars/README.md for what the game reads. The
body, wing, cabin and steering wheel carry baked ambient occlusion as
vertex colors.
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "coupe90")]
sys.dont_write_bytecode = True

import ao  # noqa: E402
import cluster  # noqa: E402
import common  # noqa: E402
import dash  # noqa: E402
import exterior  # noqa: E402
import glazing  # noqa: E402
import interior  # noqa: E402
import lamps  # noqa: E402
import layout  # noqa: E402
import rims  # noqa: E402
import shell  # noqa: E402
import views  # noqa: E402


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    common._mats.clear()
    common._cut = None
    M = layout.materials()
    body, ref = shell.build(M, exterior.cutters(M))
    wheels, calipers = rims.build(M)
    glass, lamp_nodes, lamp_parts = lamps.build(body, ref, M)
    wing, stop, detail_parts = exterior.build(ref, M)
    common.join("lights_brake", [lamp_nodes["lights_brake"]] + stop)
    quads, mirror_out, mirror_in = views.build(M)
    dials, needles = cluster.build(M)
    dash_parts, steering, lever = dash.build(M)
    trim = interior.build(ref, M)
    common.join("body", [body, glazing.marks(glass)] + calipers + lamp_parts + detail_parts + mirror_out)
    common.join("interior", mirror_in + dials + dash_parts + trim)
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
    ao.bake(["body", "wing"], distance=0.3, floor=0.3)
    ao.bake(["interior", "steering_wheel"], distance=10.0, floor=0.22)
    export()
