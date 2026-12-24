"""What every car's build.py does alike: starts from an empty scene, seats the driver and exports
the model as the game reads it (see assets/cars/README.md)."""
import bpy

from kit import common


def start():
    """An empty scene, with nothing left of a car built before."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    common._mats.clear()


def driver(eye, head_room):
    """The empties for the driver's eye and the box it moves in, (centre, half sizes), 5 cm or
    more clear of the cabin: a cube empty whose scale is the box's half size."""
    common.link(bpy.data.objects.new("driver_eye", None)).location = eye
    room = common.link(bpy.data.objects.new("head_room", None))
    room.empty_display_type = "CUBE"
    room.location, room.scale = head_room


def export(path):
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", export_yup=True,
                              export_apply=True, export_texcoords=True, export_normals=True,
                              export_materials="EXPORT", export_cameras=False, export_lights=False,
                              export_extras=True, export_vertex_color="ACTIVE")
    drawn = bpy.context.scene.objects
    print(f"exported {path}: {sum(common.tri_count(o) for o in drawn if o.type == 'MESH')} triangles")
    print("nodes:", " ".join(sorted(o.name for o in drawn)))
