"""Rebuild the roadster90 model and export roadster90.glb next to this script.

    blender -b -P assets/cars/roadster90/build.py

Exported as assets/cars/README.md asks: meters, y up, the car facing -z,
origin on the ground under the middle of the wheelbase. driver_eye and
head_room are empties. The body and the interior carry baked ambient
occlusion as vertex colors (coupe90/ao.py).
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.dont_write_bytecode = True

import layout  # noqa: E402  (puts coupe90's helpers on the path)
import ao  # noqa: E402
import common  # noqa: E402
import dash  # noqa: E402
import dials  # noqa: E402
import glazing  # noqa: E402
import lamps  # noqa: E402
import rims  # noqa: E402
import screen  # noqa: E402
import shape  # noqa: E402
import trim  # noqa: E402
import tub  # noqa: E402


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    common._mats.clear()
    common._cut = None
    M = layout.materials()
    body, ref = shape.build(M)
    wheels, calipers = rims.build(M)
    lamp_nodes, lamp_parts = lamps.build(ref, M)
    glass, quads, frame, screen_inside = screen.build(ref, M)
    strips, details = trim.build(ref, M)
    gauges, needles = dials.build(M)
    dash_parts, steering, lever = dash.build(M)
    cabin = tub.build(body, M)
    common.join("body", [body, glazing.marks(glass)] + calipers + frame + details)
    common.join("skin", strips + lamp_parts)
    common.join("interior", cabin + gauges + dash_parts + screen_inside)
    bpy.data.objects.remove(ref)
    eye = common.link(bpy.data.objects.new("driver_eye", None))
    eye.location = layout.EYE
    room = common.link(bpy.data.objects.new("head_room", None))
    room.empty_display_type = "CUBE"
    room.location, room.scale = layout.HEAD_ROOM


def export(path=os.path.join(HERE, "roadster90.glb")):
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", export_yup=True,
                              export_apply=True, export_texcoords=True, export_normals=True,
                              export_materials="EXPORT", export_cameras=False, export_lights=False,
                              export_extras=True, export_vertex_color="ACTIVE")
    tris = sum(common.tri_count(o) for o in bpy.data.objects if o.type == "MESH")
    print(f"exported {path}: {tris} triangles")
    print("nodes:", " ".join(sorted(o.name for o in bpy.data.objects)))


def rays(names, seen):
    """Whether the bake's rays see the named objects."""
    for name in names:
        ob = bpy.data.objects[name]
        ob.visible_diffuse = ob.visible_glossy = ob.visible_shadow = seen


def bake():
    """Ambient occlusion into vertex colors. The lenses and strips lying a millimetre over the
    paint would shade it in blotches, so the body is baked without them, then they are baked
    over it and joined to it."""
    lying = ["skin"] + [o.name for o in bpy.data.objects if o.name.startswith("lights_")]
    rays(lying, False)
    ao.bake(["body"], distance=0.3, floor=0.3)
    rays(lying, True)
    ao.bake(["skin"], distance=0.3, floor=0.3)
    common.join("body", [bpy.data.objects["body"], bpy.data.objects["skin"]])
    ao.bake(["interior", "steering_wheel"], distance=10.0, floor=0.22)


if __name__ == "__main__":
    build()
    bake()
    export()
