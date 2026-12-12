"""Build the fixture: a test rig of flat boxes that is plainly no real car,
for checking that the game swaps to a car with its own layout, gauges and
mirrors. It follows assets/cars/README.md and exports fixture.glb here.

    blender -b -P assets/cars/fixture/build.py

Blender axes: x right, y forward, z up; origin on the ground half way
between the axles.
"""
import math
import os

import bmesh
import bpy
from mathutils import Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))

# As in game/crates/vehicle/src/cars/fixture.rs.
WHEELBASE = 2.30
HALF_TRACK = 0.78
RADIUS = 0.30
EYE = Vector((-0.30, -0.20, 1.12))
# The box the eye moves in: its middle and half sizes.
ROOM = (Vector((-0.28, -0.20, 1.12)), Vector((0.20, 0.17, 0.10)))


def srgb(h):
    def lin(c):
        c /= 255
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    return tuple(lin(int(h[i:i + 2], 16)) for i in (1, 3, 5))


def mat(name, color, metallic=0.0, rough=0.5, alpha=1.0, emit=None):
    m = bpy.data.materials.new(name)
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*srgb(color), 1)
    b.inputs["Metallic"].default_value = metallic
    b.inputs["Roughness"].default_value = rough
    if alpha < 1:
        b.inputs["Alpha"].default_value = alpha
        m.surface_render_method = "BLENDED"
    if emit:
        b.inputs["Emission Color"].default_value = (*srgb(emit), 1)
        b.inputs["Emission Strength"].default_value = 0.4
    return m


def link(ob):
    bpy.context.scene.collection.objects.link(ob)
    return ob


def mesh(name, bm, material):
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(material)
    return link(bpy.data.objects.new(name, me))


def box(name, a, b, material, frame=Matrix.Identity(4)):
    """A box between corners a and b, placed by frame."""
    lo = Vector([min(p, q) for p, q in zip(a, b)])
    hi = Vector([max(p, q) for p, q in zip(a, b)])
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    size = Matrix.Diagonal((*(hi - lo), 1))
    bmesh.ops.transform(bm, matrix=frame @ Matrix.Translation((lo + hi) / 2) @ size, verts=bm.verts)
    return mesh(name, bm, material)


def join(name, obs):
    with bpy.context.temp_override(active_object=obs[0], selected_editable_objects=obs):
        bpy.ops.object.join()
    obs[0].name = obs[0].data.name = name
    return obs[0]


def origin_at(ob, point):
    """Moves ob's origin to point without moving its mesh."""
    ob.data.transform(Matrix.Translation(-Vector(point)))
    ob.location = point
    return ob


def wheel(name, x, y, M):
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, segments=24, radius1=RADIUS, radius2=RADIUS, depth=0.20)
    bmesh.ops.rotate(bm, matrix=Matrix.Rotation(math.pi / 2, 3, "Y"), verts=bm.verts)
    tire = mesh(name, bm, M["rubber"])
    hub = box(name + "_hub", (-0.105, -0.16, -0.04), (0.105, 0.16, 0.04), M["alloy"])
    ob = join(name, [tire, hub])
    ob.location = (x, y, RADIUS)


def dial(name, centre, r, top, red, M):
    """A face with a tick at each whole number from 0 to top, the ones from
    red on in red, and its needle as its own node pointing at 0."""
    c, sweep = Vector(centre), 270.0
    bm = bmesh.new()
    bmesh.ops.create_circle(bm, cap_ends=True, segments=32, radius=r)
    bmesh.ops.rotate(bm, matrix=Matrix.Rotation(math.pi / 2, 3, "X"), verts=bm.verts)
    parts = [mesh("face", bm, M["dial"])]
    for v in range(top + 1):
        # Clockwise from straight up as the driver, looking along +y, sees it.
        phi = math.radians(-sweep / 2 + sweep * v / top)
        material = M["redline"] if red is not None and v >= red else M["marking"]
        parts.append(box("tick", (-0.002, -0.004, r * 0.72), (0.002, -0.002, r * 0.95), material,
                         Matrix.Rotation(phi, 4, "Y")))
    face = join(name + "_face", parts)
    face.data.transform(Matrix.Translation(c))
    phi = math.radians(-sweep / 2)
    tip = Vector((math.sin(phi), 0, math.cos(phi))) * r * 0.85
    side = Vector((math.cos(phi), 0, -math.sin(phi))) * 0.003
    bm = bmesh.new()
    lift = Vector((0, -0.006, 0))
    bm.faces.new([bm.verts.new(p + lift) for p in (-side - tip * 0.1, side - tip * 0.1, side * 0.3 + tip,
                                                    -side * 0.3 + tip)])
    needle = mesh(name, bm, M["needle"])
    needle.location = c
    return face, needle


def mirror(name, centre, look, M):
    """A flat glass facing the eye, aimed so the eye sees along look, u right
    and v up as seen; and its back and stalk, which join the body."""
    c = Vector(centre)
    n = (Vector(look).normalized() - (c - EYE).normalized()).normalized()
    u = Vector((0, 0, 1)).cross(n).normalized()
    v = n.cross(u)
    w, h = 0.12, 0.08
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(c + u * a * w / 2 + v * b * h / 2) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))],
                   [], [(0, 1, 2, 3)])
    me.materials.append(M["mirror"])
    uv = me.uv_layers.new(name="UVMap")
    for loop, co in zip(me.loops, ((0, 0), (1, 0), (1, 1), (0, 1))):
        uv.data[loop.index].uv = co
    origin_at(link(bpy.data.objects.new(name, me)), c)
    frame = Matrix.Translation(c - n * 0.002) @ Matrix((u, n, v)).transposed().to_4x4()
    back = box("back", (-0.07, -0.02, -0.05), (0.07, 0.0, 0.05), M["trim"], frame)
    side = math.copysign(0.59, c.x)
    stalk = box("stalk", (side, c.y - 0.01, 0.72), (c.x, c.y + 0.01, c.z - 0.05), M["trim"])
    return [back, stalk]


def steering_wheel(M):
    """A plain rim with a bar across, origin on the column, facing the driver."""
    bpy.ops.mesh.primitive_torus_add(major_radius=0.16, minor_radius=0.015, major_segments=28, minor_segments=8)
    rim = bpy.context.active_object
    rim.data.materials.append(M["trim"])
    rim.data.transform(Matrix.Rotation(math.pi / 2, 4, "X"))
    bar = box("bar", (-0.16, -0.012, -0.015), (0.16, 0.012, 0.015), M["trim"])
    ob = join("steering_wheel", [rim, bar])
    ob.location = (-0.30, 0.28, 0.86)


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    M = dict(
        paint=mat("paint", "#e8b400", rough=0.3),
        trim=mat("trim_black", "#121212", rough=0.6),
        rubber=mat("rubber", "#141414", rough=0.9),
        alloy=mat("alloy", "#9a9da1", metallic=1.0, rough=0.3),
        glass=mat("glass", "#0d1418", rough=0.03, alpha=0.3),
        head=mat("lamp_head", "#d9dde2", metallic=0.6, rough=0.12),
        tail=mat("lamp_tail", "#5a0606", rough=0.15),
        brake=mat("lamp_brake", "#7a0808", rough=0.15),
        turn=mat("lamp_turn", "#c86a10", rough=0.15),
        reverse=mat("lamp_reverse", "#d8d8d8", rough=0.15),
        mirror=mat("mirror_glass", "#c8ccd0", metallic=1.0, rough=0.02),
        seat=mat("interior_cloth", "#2a3a5a", rough=0.95),
        panel=mat("interior_dash", "#3a3c40", rough=0.7),
        dial=mat("dial_face", "#f2f2ee", rough=0.5),
        marking=mat("dial_marking", "#101010", rough=0.5),
        redline=mat("dial_redline", "#e01010", rough=0.5),
        needle=mat("needle", "#ff4a10", rough=0.4, emit="#ff4a10"),
    )
    yf, yr = WHEELBASE / 2, -WHEELBASE / 2
    # A flat tub with square sides, a nose and tail of plain blocks, a bulkhead
    # for the gauges and a roll hoop behind the seat; the wheels stand outside.
    body = [
        box("floor", (-0.62, -1.80, 0.20), (0.62, 1.80, 0.28), M["paint"]),
        box("side", (-0.62, -1.80, 0.28), (-0.56, 1.80, 0.72), M["paint"]),
        box("side", (0.56, -1.80, 0.28), (0.62, 1.80, 0.72), M["paint"]),
        box("nose", (-0.56, 0.62, 0.28), (0.56, 1.80, 0.66), M["paint"]),
        box("tail", (-0.56, -1.80, 0.28), (0.56, -0.70, 0.78), M["paint"]),
        box("stripe", (-0.12, 0.62, 0.66), (0.12, 1.80, 0.67), M["trim"]),
        box("hoop", (-0.58, -0.66, 0.72), (-0.52, -0.60, 1.42), M["trim"]),
        box("hoop", (0.52, -0.66, 0.72), (0.58, -0.60, 1.42), M["trim"]),
        box("hoop", (-0.58, -0.66, 1.42), (0.58, -0.60, 1.48), M["trim"]),
        box("bumper", (-0.70, 1.80, 0.26), (0.70, 1.88, 0.40), M["trim"]),
        box("bumper", (-0.70, -1.88, 0.26), (0.70, -1.80, 0.40), M["trim"]),
    ]
    body += [box("reverse", (sx * 0.30, -1.81, 0.60), (sx * 0.22, -1.80, 0.66), M["reverse"]) for sx in (-1, 1)]
    body += [box("arm", (sx * 0.62, y - 0.03, 0.27), (sx * 0.69, y + 0.03, 0.33), M["trim"])
             for sx in (-1, 1) for y in (yf, yr)]
    for side, sx in (("left", -1), ("right", 1)):
        body += mirror("mirror_" + side, (sx * 0.80, 0.55, 0.98), (sx * 0.10, -1, -0.02), M)
    join("body", body)
    tach, tach_needle = dial("needle_tach", (-0.40, 0.515, 0.84), 0.075, 8, 7, M)
    speed, speed_needle = dial("needle_speed", (-0.16, 0.515, 0.84), 0.06, 12, None, M)
    tach_needle["min"], tach_needle["max"], tach_needle["sweep_deg"] = 0, 8, 270
    speed_needle["min"], speed_needle["max"], speed_needle["sweep_deg"] = 0, 120, 270
    join("interior", [
        box("seat", (-0.52, -0.55, 0.28), (-0.08, -0.05, 0.42), M["seat"]),
        box("seat_back", (-0.52, -0.60, 0.42), (-0.08, -0.48, 0.95), M["seat"]),
        box("bulkhead", (-0.56, 0.52, 0.28), (0.56, 0.62, 0.93), M["panel"]),
        box("column", (-0.32, 0.30, 0.80), (-0.28, 0.52, 0.84), M["trim"]),
        tach, speed,
    ])
    # One pane, its front face outward, as the game draws glass.
    me = bpy.data.meshes.new("glass")
    me.from_pydata([(-0.56, 0.61, 0.93), (-0.56, 0.61, 1.06), (0.56, 0.61, 1.06), (0.56, 0.61, 0.93)], [],
                   [(0, 1, 2, 3)])
    me.materials.append(M["glass"])
    link(bpy.data.objects.new("glass", me))
    steering_wheel(M)
    lamps = {
        "lights_head": [box("lamp", (sx * 0.48, 1.80, 0.50), (sx * 0.30, 1.81, 0.60), M["head"]) for sx in (-1, 1)],
        "lights_tail": [box("lamp", (sx * 0.48, -1.81, 0.62), (sx * 0.36, -1.80, 0.72), M["tail"])
                        for sx in (-1, 1)],
        "lights_brake": [box("lamp", (sx * 0.36, -1.81, 0.62), (sx * 0.30, -1.80, 0.72), M["brake"])
                         for sx in (-1, 1)],
    }
    for side, sx in (("left", -1), ("right", 1)):
        lamps["lights_turn_" + side] = [box("lamp", (sx * 0.56, 1.80, 0.50), (sx * 0.49, 1.81, 0.60), M["turn"]),
                                        box("lamp", (sx * 0.56, -1.81, 0.62), (sx * 0.49, -1.80, 0.72), M["turn"])]
    for name, parts in lamps.items():
        join(name, parts)
    for name, x, y in (("wheel_fl", -HALF_TRACK, yf), ("wheel_fr", HALF_TRACK, yf),
                       ("wheel_rl", -HALF_TRACK, yr), ("wheel_rr", HALF_TRACK, yr)):
        wheel(name, x, y, M)
    link(bpy.data.objects.new("driver_eye", None)).location = EYE
    room = link(bpy.data.objects.new("head_room", None))
    room.empty_display_type = "CUBE"
    room.location, room.scale = ROOM


def export(path=os.path.join(HERE, "fixture.glb")):
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", export_yup=True, export_apply=True,
                              export_texcoords=True, export_normals=True, export_materials="EXPORT",
                              export_cameras=False, export_lights=False, export_extras=True)
    print("nodes:", " ".join(sorted(o.name for o in bpy.data.objects)))


if __name__ == "__main__":
    build()
    export()
