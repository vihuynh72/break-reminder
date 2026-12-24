"""Check pictures of any car, from its finished model, always from the same places.

    blender -b -P assets/cars/kit/render.py -- <out dir> <car or .glb>... [views=a,b] [paint=#rrggbb]

A car is its id, `coupe90`, or the path of a .glb, such as an older one to compare with. Views:

    chase    the game's chase camera at rest, 7 m back and 2.3 m up: the car's part of a 1920 by
             1200 picture, as large as the game shows it
    dark     the same after dark: tail and brake lamps and the left signal lit
    tail     from the same place, close up
    front    three-quarter, from ahead on the driver's side
    rear     three-quarter, from behind on the passenger's side
    side     square on, without perspective
    wheel    the front wheel, close up
    seat     from the driver's eye
    night    the tail after dark: tail and brake lamps and the left signal lit
    nose     the front after dark, headlamps and the right signal lit
    sizes    side, front and top as silhouettes over the published size of the kind of car it stands
             for (sizes.json), with what differs in millimeters

Each view is <out dir>/<car>-<view>.png, and <car>-sheet.png has them all.
"""
import json
import math
import os
import struct
import sys

import bpy
import numpy as np
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
CARS = os.path.dirname(HERE)
sys.path.insert(0, CARS)
sys.dont_write_bytecode = True

from kit.common import link, srgb  # noqa: E402

VIEWS = ("chase", "dark", "tail", "night", "front", "nose", "rear", "side", "wheel", "seat", "sizes")
SIZE = (960, 600)
# What the game lights a lamp's lens with (car/lights.rs).
LIT = dict(lamp_head=(4.0, 3.9, 3.6), lamp_tail=(0.5, 0.01, 0.005), lamp_brake=(3.0, 0.05, 0.02),
           lamp_turn=(3.0, 1.0, 0.0), lamp_reverse=(1.5, 1.5, 1.5))


def kind(material):
    """A material's name in the model: Blender numbers the second of two that are called alike."""
    return material.name.split(".")[0]


def load(path, paint):
    """The model as the game has it: its baked shading over its colors, single-sided, the paint
    in `paint` under a clear coat."""
    with open(path, "rb") as f:
        head = f.read(20)
        listed = json.loads(f.read(struct.unpack("<I", head[12:16])[0]))["materials"]
    colors_of = {m["name"]: m.get("pbrMetallicRoughness", {}).get("baseColorFactor", (1, 1, 1, 1)) for m in listed}
    bpy.ops.wm.read_factory_settings(use_empty=True)
    if [m["name"] for m in listed] == ["car"]:
        return light_version(path, paint)
    bpy.ops.import_scene.gltf(filepath=path)
    for ob in bpy.data.objects:
        if ob.type != "MESH":
            continue
        colors = ob.data.color_attributes
        if not colors:
            white = colors.new("Color", "BYTE_COLOR", "CORNER")
            white.data.foreach_set("color", [1.0] * (4 * len(white.data)))
        colors[0].name = "shade"
    for m in bpy.data.materials:
        if not m.node_tree:
            continue
        nt = m.node_tree
        b = next((n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"), None)
        if b is None:
            continue
        # The game draws glass with the tint the model gives, on its front faces.
        m.use_backface_culling = True
        base = b.inputs["Base Color"]
        color = colors_of.get(kind(m), (1, 1, 1, 1))
        if kind(m) == "paint":
            color = (*srgb(paint), 1)
            b.inputs["Roughness"].default_value = 0.35
            b.inputs["Coat Weight"].default_value = 1.0
            b.inputs["Coat Roughness"].default_value = 0.03
        shade = nt.nodes.new("ShaderNodeAttribute")
        shade.attribute_name = "shade"
        mix = nt.nodes.new("ShaderNodeMix")
        mix.data_type, mix.blend_type = "RGBA", "MULTIPLY"
        mix.inputs["Factor"].default_value = 1.0
        mix.inputs["A"].default_value = color
        nt.links.new(shade.outputs["Color"], mix.inputs["B"])
        nt.links.new(mix.outputs["Result"], base)
        if kind(m) == "glass":
            # As the game blends it: the view dims by its alpha, its own reflection stays whole.
            m.surface_render_method = "BLENDED"
            times, clear = nt.nodes.new("ShaderNodeMath"), nt.nodes.new("ShaderNodeBsdfTransparent")
            times.operation = "MULTIPLY_ADD"
            times.inputs[1].default_value, times.inputs[2].default_value = -color[3], 1.0
            both, out = nt.nodes.new("ShaderNodeAddShader"), next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
            b.inputs["Alpha"].default_value = 1.0
            for l in list(b.inputs["Alpha"].links):
                nt.links.remove(l)
            nt.links.new(shade.outputs["Alpha"], times.inputs[0])
            nt.links.new(times.outputs[0], clear.inputs["Color"])
            nt.links.new(clear.outputs[0], both.inputs[0])
            nt.links.new(b.outputs[0], both.inputs[1])
            nt.links.new(both.outputs[0], out.inputs["Surface"])


# How the game draws what a lighter version's surfaces are, by their number (kit/light.py): rough,
# metallic, coat; paint in the car's color.
SURFACE = {0: (0.35, 0.0, 1.0), 1: (0.6, 0.0, 0.0), 2: (0.16, 1.0, 0.0), 3: (0.05, 0.0, 1.0), 8: (0.7, 0.0, 0.0)}
LENS = {4: "lamp_head", 5: "lamp_tail", 6: "lamp_turn", 7: "lamp_turn"}


def light_version(path, paint):
    """Loads a lighter version. Blender's importer holds colors to 0 to 1, and a corner's alpha is its
    surface's number here, so the file is read straight."""
    with open(path, "rb") as f:
        data = f.read()
    size = struct.unpack("<I", data[12:16])[0]
    head, blob = json.loads(data[20:20 + size]), data[28 + size:]

    def array(k):
        a = head["accessors"][k]
        kind, wide = {5126: np.float32, 5123: np.uint16}[a["componentType"]], {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
        return np.frombuffer(blob, kind, a["count"] * wide, head["bufferViews"][a["bufferView"]]["byteOffset"]).reshape(-1, wide)
    made = {}

    def material(w, windows):
        """What the game draws surface w as; the near version's windows, a mesh of their own, clear."""
        m = bpy.data.materials.new(LENS.get(w, f"surface_{w}"))
        m.use_backface_culling = True
        nt, b = m.node_tree, m.node_tree.nodes["Principled BSDF"]
        b.inputs["Roughness"].default_value, b.inputs["Metallic"].default_value, b.inputs["Coat Weight"].default_value = SURFACE.get(
            w, (0.15, 0.0, 0.0))
        shade, mix = nt.nodes.new("ShaderNodeAttribute"), nt.nodes.new("ShaderNodeMix")
        shade.attribute_name = "shade"
        mix.data_type, mix.blend_type = "RGBA", "MULTIPLY"
        mix.inputs["Factor"].default_value = 1.0
        mix.inputs["A"].default_value = {0: (*srgb(paint), 1), 3: (0.02, 0.025, 0.03, 1), 8: (0.05, 0.05, 0.05, 1)}.get(w, (1, 1, 1, 1))
        nt.links.new(shade.outputs["Color"], mix.inputs["B"])
        nt.links.new(mix.outputs["Result"], b.inputs["Base Color"])
        if windows:
            m.surface_render_method = "BLENDED"
            clear, both = nt.nodes.new("ShaderNodeBsdfTransparent"), nt.nodes.new("ShaderNodeAddShader")
            clear.inputs["Color"].default_value = (0.55, 0.55, 0.55, 1)
            nt.links.new(clear.outputs[0], both.inputs[0])
            nt.links.new(b.outputs[0], both.inputs[1])
            nt.links.new(both.outputs[0], next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL").inputs["Surface"])
        return m
    for node in head["nodes"]:
        part = head["meshes"][node["mesh"]]["primitives"][0]
        p, n, c = (array(part["attributes"][k]) for k in ("POSITION", "NORMAL", "COLOR_0"))
        tris = array(part["indices"]).reshape(-1, 3)
        me = bpy.data.meshes.new(node["name"])
        me.from_pydata((p[:, [0, 2, 1]] * [1, -1, 1]).tolist(), [], tris.tolist())
        shade = me.color_attributes.new("shade", "FLOAT_COLOR", "POINT")
        rgb = c.copy()
        rgb[:, 3] = 1.0
        shade.data.foreach_set("color", rgb.ravel())
        what = np.rint(c[tris[:, 0], 3]).astype(int)
        for slot, w in enumerate(sorted(set(what.tolist()))):
            key = (w, node["name"] == "glass")
            if key not in made:
                made[key] = material(*key)
            me.materials.append(made[key])
        slots = {w: k for k, w in enumerate(sorted(set(what.tolist())))}
        me.polygons.foreach_set("material_index", [slots[w] for w in what.tolist()])
        me.normals_split_custom_set_from_vertices((n[:, [0, 2, 1]] * [1, -1, 1]).tolist())
        x, y, z = node.get("translation", (0, 0, 0))
        ob = link(bpy.data.objects.new(node["name"], me))
        ob.location = (x, -z, y)
        ob["open_deg"] = node.get("extras", {}).get("open_deg", 0.0)


def background(stops, street):
    """A sky from straight down to straight up, with a street of blocks round the horizon for the
    paint to reflect."""
    w = bpy.data.worlds.new("sky")
    bpy.context.scene.world = w
    nt = w.node_tree
    nt.nodes.clear()
    new = nt.nodes.new
    at, split = new("ShaderNodeTexCoord"), new("ShaderNodeSeparateXYZ")
    height, ramp = new("ShaderNodeMapRange"), new("ShaderNodeValToRGB")
    height.inputs["From Min"].default_value = -1
    cr = ramp.color_ramp
    cr.elements[0].position, cr.elements[0].color = stops[0][0], (*stops[0][1], 1)
    cr.elements[1].position, cr.elements[1].color = stops[-1][0], (*stops[-1][1], 1)
    for p, c in stops[1:-1]:
        cr.elements.new(p).color = (*c, 1)
    turn, blocks, roof, over = new("ShaderNodeMath"), new("ShaderNodeTexWhiteNoise"), new("ShaderNodeMapRange"), new(
        "ShaderNodeMath")
    turn.operation, blocks.noise_dimensions, over.operation = "ARCTAN2", "1D", "LESS_THAN"
    step = new("ShaderNodeMath")
    step.operation, step.inputs[1].default_value = "SNAP", 0.07
    roof.inputs["To Min"].default_value, roof.inputs["To Max"].default_value = 0.02, 0.11
    above = new("ShaderNodeMath")
    above.operation, above.inputs[1].default_value = "GREATER_THAN", 0.0
    both = new("ShaderNodeMath")
    both.operation = "MULTIPLY"
    mix, bg, out = new("ShaderNodeMix"), new("ShaderNodeBackground"), new("ShaderNodeOutputWorld")
    mix.data_type = "RGBA"
    mix.inputs["B"].default_value = (*street, 1)
    link_ = nt.links.new
    link_(at.outputs["Generated"], split.inputs[0])
    link_(split.outputs["Z"], height.inputs["Value"])
    link_(height.outputs["Result"], ramp.inputs["Fac"])
    link_(split.outputs["X"], turn.inputs[0])
    link_(split.outputs["Y"], turn.inputs[1])
    link_(turn.outputs[0], step.inputs[0])
    link_(step.outputs[0], blocks.inputs["W"])
    link_(blocks.outputs["Value"], roof.inputs["Value"])
    link_(split.outputs["Z"], over.inputs[0])
    link_(roof.outputs["Result"], over.inputs[1])
    link_(split.outputs["Z"], above.inputs[0])
    link_(over.outputs[0], both.inputs[0])
    link_(above.outputs[0], both.inputs[1])
    link_(both.outputs[0], mix.inputs["Factor"])
    link_(ramp.outputs["Color"], mix.inputs["A"])
    link_(mix.outputs["Result"], bg.inputs["Color"])
    link_(bg.outputs[0], out.inputs[0])


def light(kind, energy, color=(1, 1, 1), at=(0, 0, 0), towards=(0, 0, 0), size=None):
    data = bpy.data.lights.new(kind.lower(), kind)
    data.energy, data.color = energy, color
    if kind == "SUN":
        data.angle = math.radians(size or 1)
    elif size:
        data.size = size
    ob = link(bpy.data.objects.new("light", data))
    ob.location = at
    ob.rotation_euler = (Vector(towards) - Vector(at)).to_track_quat("-Z", "Y").to_euler()


def road(color):
    me = bpy.data.meshes.new("road")
    me.from_pydata([(-900, -900, 0), (900, -900, 0), (900, 900, 0), (-900, 900, 0)], [], [(0, 1, 2, 3)])
    m = bpy.data.materials.new("road")
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*color, 1)
    b.inputs["Roughness"].default_value = 0.9
    me.materials.append(m)
    link(bpy.data.objects.new("road", me))


def day():
    background([(0.0, (0.09, 0.09, 0.09)), (0.495, (0.16, 0.155, 0.15)), (0.505, (0.75, 0.80, 0.86)),
                (0.62, (0.42, 0.58, 0.82)), (1.0, (0.13, 0.28, 0.62))], (0.20, 0.19, 0.185))
    road((0.085, 0.085, 0.085))
    light("SUN", 4.0, (1.0, 0.95, 0.88), at=(-4, -3, 7))


def night():
    background([(0.0, (0.002, 0.002, 0.002)), (0.5, (0.012, 0.013, 0.018)), (1.0, (0.003, 0.004, 0.008))],
               (0.02, 0.016, 0.012))
    road((0.06, 0.06, 0.06))
    for at in ((4.5, -5, 8), (4.5, 9, 8)):
        light("AREA", 500, (1.0, 0.78, 0.5), at=at, towards=(0, at[1] + 2, 0), size=0.4)


def light_lamps(names, node=None):
    """Lights the lenses of these materials as the game does, a signal only in `node`, and raises
    headlamps that pop up."""
    for name in ("popup_left", "popup_right"):
        lamp = bpy.data.objects.get(name)
        if lamp:
            lamp.rotation_mode = "XYZ"
            lamp.rotation_euler.x += math.radians(lamp["open_deg"])
    for name in names:
        for ob in bpy.data.objects:
            if ob.type != "MESH" or (name == "lamp_turn" and ob.name != node):
                continue
            for slot in ob.material_slots:
                if slot.material and kind(slot.material) == name:
                    m = slot.material.copy()
                    b = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
                    b.inputs["Emission Color"].default_value = (*LIT[name], 1)
                    b.inputs["Emission Strength"].default_value = 1.0
                    slot.material = m


def shoot(path, at, towards, fov=None, lens=None, ortho=None, size=SIZE, part=None):
    sc = bpy.context.scene
    cd = bpy.data.cameras.new("view")
    ob = link(bpy.data.objects.new("view", cd))
    ob.location = at
    ob.rotation_euler = (Vector(towards) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    cd.clip_start = 0.02
    if ortho:
        cd.type, cd.ortho_scale = "ORTHO", ortho
    elif fov:
        cd.sensor_fit, cd.angle = "VERTICAL", math.radians(fov)
    else:
        cd.lens = lens
    sc.camera = ob
    sc.render.engine = "BLENDER_EEVEE"
    sc.eevee.taa_render_samples = 24
    sc.eevee.use_raytracing = True
    sc.view_settings.view_transform = "AgX"
    sc.view_settings.look = "AgX - Medium High Contrast"
    sc.render.resolution_x, sc.render.resolution_y = size
    r = sc.render
    r.use_border = r.use_crop_to_border = part is not None
    if part:
        r.border_min_x, r.border_max_x, r.border_min_y, r.border_max_y = part
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)


def view(name, path):
    ob = bpy.data.objects
    if name in ("chase", "dark"):
        if name == "dark":
            light_lamps(("lamp_tail", "lamp_brake", "lamp_turn"), "lights_turn_left")
        # Aimed at a point 12 m ahead of the car and 1 m up, as camera/mod.rs has it.
        shoot(path, (0, -7.0, 2.3), (0, 12.0, 1.0), fov=56, size=(1920, 1200), part=(1 / 3, 2 / 3, 0.12, 0.12 + 1 / 3))
    elif name == "tail":
        shoot(path, (0, -7.0, 2.3), (0, -2.0, 0.72), lens=78)
    elif name == "front":
        shoot(path, (-3.5, 5.3, 1.35), (0.05, 0.35, 0.52), lens=43)
    elif name == "rear":
        shoot(path, (3.5, -5.3, 1.55), (0.0, -0.45, 0.55), lens=43)
    elif name == "side":
        shoot(path, (-12, 0, 0.62), (0, 0, 0.62), ortho=4.9)
    elif name == "wheel":
        w = ob["wheel_fl"].matrix_world.translation
        shoot(path, w + Vector((-1.25, 0.72, 0.25)), w + Vector((0.0, -0.02, 0.0)), lens=62)
    elif name == "seat":
        eye = ob["driver_eye"].matrix_world.translation
        light("AREA", 12, at=eye + Vector((0.35, 0.1, 0.1)), towards=eye + Vector((0.35, 0.5, -0.5)), size=0.6)
        shoot(path, eye, eye + Vector((0, 1, -0.05)), fov=58)
    elif name == "night":
        light_lamps(("lamp_tail", "lamp_brake", "lamp_turn"), "lights_turn_left")
        shoot(path, (-1.2, -6.6, 1.7), (0.0, -2.0, 0.72), lens=70)
    elif name == "nose":
        light_lamps(("lamp_head", "lamp_turn"), "lights_turn_right")
        shoot(path, (1.6, 6.4, 1.3), (0.0, 1.9, 0.55), lens=70)


# ---- the silhouettes ---------------------------------------------------------------

def points(names=None, but=()):
    """The corners of every drawn part, in the car's frame."""
    out = []
    for ob in bpy.data.objects:
        if ob.type == "MESH" and (names is None or ob.name in names) and not ob.name.startswith(but):
            v = np.empty(3 * len(ob.data.vertices))
            ob.data.vertices.foreach_get("co", v)
            m = np.array(ob.matrix_world)
            out.append(v.reshape(-1, 3) @ m[:3, :3].T + m[:3, 3])
    return np.concatenate(out)


def measure():
    """The model's own size, m, by the names sizes.json uses."""
    p = points(but=("mirror_",))
    wheels = {n: bpy.data.objects[f"wheel_{n}"].matrix_world.translation for n in ("fl", "fr", "rl", "rr")}
    # A car's published width leaves its mirrors out, which hang above the door handles.
    low = p[p[:, 2] < 0.70]
    return dict(length=np.ptp(p[:, 1]), width=np.ptp(low[:, 0]), height=p[:, 2].max(),
                wheelbase=wheels["fl"].y - wheels["rl"].y, front_overhang=p[:, 1].max() - wheels["fl"].y,
                rear_overhang=wheels["rl"].y - p[:, 1].min(), front_track=wheels["fr"].x - wheels["fl"].x,
                rear_track=wheels["rr"].x - wheels["rl"].x)


def flat(name, color):
    m = bpy.data.materials.new(name)
    nt = m.node_tree
    nt.nodes.clear()
    glow, out = nt.nodes.new("ShaderNodeEmission"), nt.nodes.new("ShaderNodeOutputMaterial")
    glow.inputs["Color"].default_value = (*srgb(color), 1)
    nt.links.new(glow.outputs[0], out.inputs[0])
    return m


def stroke(points_, material, w=0.008, closed=True):
    """A flat line through (x, y) points, in the paper's plane, over the silhouettes."""
    cu = bpy.data.curves.new("stroke", "CURVE")
    cu.dimensions, cu.bevel_depth = "3D", w / 2
    s = cu.splines.new("POLY")
    s.points.add(len(points_) - 1)
    for q, (x, y) in zip(s.points, points_):
        q.co = (x, y, 1.0, 1)
    s.use_cyclic_u = closed
    cu.materials.append(material)
    link(bpy.data.objects.new("stroke", cu))


def write(text, x, y, material, size=0.085):
    cu = bpy.data.curves.new("text", "FONT")
    cu.body, cu.size = text, size
    cu.materials.append(material)
    link(bpy.data.objects.new("text", cu)).location = (x, y, 1.0)


def silhouettes(car, path):
    """Lays the car's side, front and top on one sheet, drawn flat, under the box of its kind's
    published size, and lists what differs."""
    with open(os.path.join(HERE, "sizes.json")) as f:
        published = json.load(f).get(car)
    own = measure()
    body, box, paper, faint = (flat(n, c) for n, c in (("shape", "#39424e"), ("box", "#e0461e"), ("ink", "#111111"),
                                                       ("tire", "#8b95a3")))
    cars = [o for o in bpy.data.objects if o.type == "MESH"]
    y_front = bpy.data.objects["wheel_fl"].matrix_world.translation.y
    # Nobody publishes how the length splits before and behind the wheels: the box is centred on ours.
    middle = y_front + own["front_overhang"] - own["length"] / 2
    # Each drawing: which axes of the car run right and up on the paper, and where it lies.
    drawings = {"side": ((1, 2), (0.0, 1.55)), "front": ((0, 2), (3.9, 1.55)), "top": ((1, 0), (0.0, 0.0))}
    for (right, up), (dx, dy) in drawings.values():
        for ob in cars:
            c = link(ob.copy())
            c.data = ob.data.copy()
            m = np.array(ob.matrix_world)
            v = np.empty(3 * len(c.data.vertices))
            c.data.vertices.foreach_get("co", v)
            v = v.reshape(-1, 3) @ m[:3, :3].T + m[:3, 3]
            on = np.stack([v[:, right] + dx, v[:, up] + dy, 0 * v[:, 0]], 1)
            c.data.vertices.foreach_set("co", on.ravel())
            c.data.update()
            c.matrix_world.identity()
            c.data.materials.clear()
            c.data.materials.append(faint if ob.name.startswith("wheel") else body)
            c.location.z = 0.1 if ob.name.startswith("wheel") else 0.0
        if published:
            long, wide = published["length"] / 2, published["width"] / 2
            lo_hi = {1: (middle - long, middle + long), 0: (-wide, wide), 2: (0.0, published["height"])}
            (x0, x1), (y0, y1) = lo_hi[right], lo_hi[up]
            stroke([(x0 + dx, y0 + dy), (x1 + dx, y0 + dy), (x1 + dx, y1 + dy), (x0 + dx, y1 + dy)], box)
    if published:
        for y in (y_front, y_front - published["wheelbase"]):
            stroke([(y, 1.5), (y, 1.6)], box, 0.012, closed=False)
    for ob in cars:
        ob.hide_render = True
    write(f"{car}     red: published size", 2.75, 0.72, paper, 0.095)
    for i, (what, mine) in enumerate(own.items()):
        line = f"{what.replace('_', ' '):16s}{1000 * mine:6.0f}"
        if published and what in published:
            line += f"  of {1000 * published[what]:5.0f}   {1000 * (mine - published[what]):+5.0f} mm"
        write(line, 2.75, 0.55 - 0.125 * i, paper, 0.082)
        print(car, line)
    w = bpy.data.worlds.new("paper")
    bpy.context.scene.world = w
    w.node_tree.nodes["Background"].inputs["Color"].default_value = (0.92, 0.92, 0.9, 1)
    shoot(path, (1.45, 0.95, 5), (1.45, 0.95, 0), ortho=8.2, size=(1500, 800))


def sheet(path, shots, cols=3, w=640, h=400):
    """The pictures side by side in one, each w by h."""
    rows = (len(shots) + cols - 1) // cols
    out = np.ones((rows * h, cols * w, 4), dtype=np.float32)
    for i, s in enumerate(shots):
        img = bpy.data.images.load(s)
        img.scale(w, h)
        r, c = rows - 1 - i // cols, i % cols
        out[r * h:(r + 1) * h, c * w:(c + 1) * w] = np.array(img.pixels[:], dtype=np.float32).reshape(h, w, 4)
    im = bpy.data.images.new("sheet", cols * w, rows * h, alpha=True)
    im.pixels = out.ravel()
    im.filepath_raw, im.file_format = path, "PNG"
    im.save()


def main():
    args = sys.argv[sys.argv.index("--") + 1:]
    opts = dict(a.split("=", 1) for a in args if "=" in a)
    out, *cars = [a for a in args if "=" not in a]
    out = os.path.abspath(out)
    os.makedirs(out, exist_ok=True)
    views = opts.get("views", ",".join(VIEWS)).split(",")
    with open(os.path.join(CARS, "cars.json")) as f:
        paints = {c["id"]: c["paints"][0]["color"] for c in json.load(f)}
    for car in cars:
        path = os.path.abspath(car) if car.endswith(".glb") else os.path.join(CARS, car, car + ".glb")
        name = os.path.basename(path)[:-4]
        # An older or a lighter model's name starts with its car's.
        known = next((c for c in paints if name.startswith(c)), None)
        shots = []
        for v in views:
            load(path, opts.get("paint", paints.get(known, "#8a0a0a")))
            to = os.path.join(out, f"{name}-{v}.png")
            if v == "sizes":
                silhouettes(known, to)
            else:
                (night if v in ("dark", "night", "nose") else day)()
                view(v, to)
                shots.append(to)
            print("rendered", to)
        if len(shots) > 1:
            sheet(os.path.join(out, f"{name}-sheet.png"), shots)


main()
