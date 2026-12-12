"""Rebuild the gt99 model and export gt99.glb next to this script.

    blender -b -P assets/cars/gt99/build.py

glTF: meters, y up, the car faces -z, origin on the ground under the middle
of the wheelbase. See assets/cars/README.md for the nodes the game reads.
The body, wing, cabin and steering wheel carry baked ambient occlusion as
vertex colors (coupe90/ao.py).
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
import dash  # noqa: E402
import front  # noqa: E402
import glazing  # noqa: E402
import lamps  # noqa: E402
import rims  # noqa: E402
import seats  # noqa: E402
import shell  # noqa: E402
import trim  # noqa: E402
import views  # noqa: E402
import wing  # noqa: E402


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    common._mats.clear()
    common._cut = None
    M = common.materials()
    M["gap"] = common.mat("shut_gap", "#070707", rough=0.8)
    body, ref = shell.build(M, front.cutters(M))
    wheels, calipers = rims.build(M)
    glass, lamp_nodes, lamp_parts = lamps.build(body, ref, M)
    rear_wing, exhaust = wing.build(M)
    quads, mirror_out, mirror_in = views.build(ref, M)
    parts = front.build(ref, M) + trim.build(ref, M)
    dash_parts, needles, steering, lever = dash.build(M)
    cabin = seats.build(ref, M)
    common.join("body", [body, glazing.marks(glass)] + calipers + lamp_parts + exhaust + parts + mirror_out)
    common.join("interior", mirror_in + dash_parts + cabin)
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
    ao.bake(["body", "wing"], distance=0.3, floor=0.3)
    ao.bake(["interior", "steering_wheel"], distance=10.0, floor=0.22)
    export()
