"""Build the car and render check pictures (not part of the export).

    blender -b -P assets/cars/gt99/render.py -- <out dir> [views]

views is a comma list of: ext, side, top, wire, cockpit (default ext,side,cockpit).
"""
import math
import os
import sys
import tempfile

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode = True

import build  # noqa: E402  (puts the kit on the path)
from kit.common import link, mat  # noqa: E402
from layout import EYE  # noqa: E402

args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
OUT = args[0] if args else os.path.join(tempfile.gettempdir(), "gt99-shots")
VIEWS = set((args[1] if len(args) > 1 else "ext,side,cockpit").split(","))
os.makedirs(OUT, exist_ok=True)


def world():
    """Sky over a dark horizon, so paint shows its reflections."""
    w = bpy.data.worlds.new("sky")
    bpy.context.scene.world = w
    nt = w.node_tree
    nt.nodes.clear()
    tc = nt.nodes.new("ShaderNodeTexCoord")
    sep = nt.nodes.new("ShaderNodeSeparateXYZ")
    rng = nt.nodes.new("ShaderNodeMapRange")
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    bg = nt.nodes.new("ShaderNodeBackground")
    out = nt.nodes.new("ShaderNodeOutputWorld")
    rng.inputs["From Min"].default_value = -1
    rng.inputs["From Max"].default_value = 1
    cr = ramp.color_ramp
    cr.elements[0].position, cr.elements[0].color = 0.0, (0.05, 0.05, 0.05, 1)
    cr.elements[1].position, cr.elements[1].color = 1.0, (0.25, 0.45, 0.85, 1)
    e = cr.elements.new(0.49)
    e.color = (0.12, 0.11, 0.10, 1)
    e = cr.elements.new(0.52)
    e.color = (0.85, 0.88, 0.92, 1)
    nt.links.new(tc.outputs["Generated"], sep.inputs[0])
    nt.links.new(sep.outputs["Z"], rng.inputs["Value"])
    nt.links.new(rng.outputs["Result"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bg.inputs["Color"])
    bg.inputs["Strength"].default_value = 1.0
    nt.links.new(bg.outputs[0], out.inputs[0])


def stage():
    world()
    bpy.ops.mesh.primitive_plane_add(size=60, location=(0, 0, 0))
    g = bpy.context.active_object
    g.name = "ground"
    g.data.materials.append(mat("ground", "#6b6b68", rough=0.85))
    sun = bpy.data.lights.new("sun", "SUN")
    sun.energy = 3.5
    sun.angle = math.radians(3)
    s = link(bpy.data.objects.new("sun", sun))
    s.rotation_euler = (math.radians(50), 0, math.radians(-35))
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_EEVEE"
    sc.eevee.taa_render_samples = 32
    sc.view_settings.view_transform = "AgX"
    sc.view_settings.look = "AgX - Medium High Contrast"


def camera(name, loc, target, angle=None, lens=None, ortho=None, res=(1280, 720), euler=None):
    sc = bpy.context.scene
    cd = bpy.data.cameras.new(name)
    ob = link(bpy.data.objects.new(name, cd))
    ob.location = loc
    ob.rotation_euler = euler or (Vector(target) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
    cd.clip_start = 0.02
    if ortho:
        cd.type, cd.ortho_scale = "ORTHO", ortho
    elif angle:
        cd.sensor_fit = "VERTICAL"
        cd.angle = math.radians(angle)
    else:
        cd.lens = lens or 50
    sc.camera = ob
    sc.render.resolution_x, sc.render.resolution_y = res
    sc.render.filepath = os.path.join(OUT, name + ".png")
    bpy.ops.render.render(write_still=True)
    print("rendered", sc.render.filepath)


def main():
    build.build()
    # Cull back faces like the game does, so inward faces and gaps show as holes.
    for m in bpy.data.materials:
        if m.name != "glass":
            m.use_backface_culling = True
    stage()
    tgt = (0, 0.0, 0.6)
    ob = bpy.data.objects
    if "ext" in VIEWS:
        for i in range(8):
            a = math.radians(i * 45 + 20)
            camera(f"ext_{i * 45 + 20:03d}", (8.2 * math.sin(a), 8.2 * math.cos(a), 1.5), tgt)
        # The game's chase view: behind and above, looking over the car.
        camera("chase", (0, -6.8, 2.1), (0, 0.5, 0.9), angle=55)
    if "side" in VIEWS:
        camera("side", (12, 0, 0.68), (0, 0, 0.68), ortho=5.0, res=(1500, 560))
        camera("front", (0, 12, 0.68), (0, 0, 0.68), ortho=2.2, res=(900, 640))
        camera("rear", (0, -12, 0.68), (0, 0, 0.68), ortho=2.2, res=(900, 640))
    if "top" in VIEWS:
        camera("top", (0, 0, 12), None, ortho=5.0, res=(1400, 640), euler=(0, 0, math.pi / 2))
    if "wire" in VIEWS:
        b = ob["body"]
        w = link(b.copy())
        w.data = b.data.copy()
        m = w.modifiers.new("w", "WIREFRAME")
        m.thickness = 0.0015
        w.data.materials.clear()
        w.data.materials.append(mat("wire", "#000000"))
        camera("wire_nose", (1.9, 4.2, 1.3), (0, 1.9, 0.5), lens=50)
        camera("wire_tail", (1.9, -4.3, 1.5), (0, -1.9, 0.7), lens=50)
        camera("wire_cabin", (2.6, 0.4, 2.3), (0, -0.4, 0.95), lens=40)
        bpy.data.objects.remove(w)
    if "detail" in VIEWS:
        camera("detail_nose", (1.5, 4.0, 0.9), (0.1, 2.1, 0.5), lens=55)
        camera("detail_tail", (1.6, -4.1, 1.2), (0.1, -2.1, 0.7), lens=55)
        camera("detail_wheel", (2.6, 2.4, 0.6), (0.8, 1.33, 0.35), lens=60)
    if "cockpit" in VIEWS:
        # A soft fill under the roof so the dark trim can be judged; the game lights it its own way.
        fill = bpy.data.lights.new("fill", "AREA")
        fill.energy, fill.size = 25, 0.8
        link(bpy.data.objects.new("fill", fill)).location = (0, -0.3, 1.2)
        e = EYE
        camera("cockpit_forward", e, e + Vector((0, 1, -0.05)), angle=70)
        camera("cockpit_dials", e, (-0.15, 0.3, 0.75), angle=60)
        camera("cockpit_left_mirror", e, ob["mirror_left"].location, angle=28)
        camera("cockpit_right_mirror", e, ob["mirror_right"].location, angle=28)
        camera("cockpit_behind", e + Vector((0.3, 0.2, 0.0)), e + Vector((0.3, -1, -0.1)), angle=70)
        camera("cockpit_dials_zoom", e, ob["needle_tach"].location, angle=16)
        camera("cockpit_console", e, (0.05, 0.25, 0.65), angle=45)
        camera("cockpit_door", e, (-0.85, -0.2, 0.75), angle=70)


def sheet(name, shots, cols=2, w=640, h=360):
    """Tile rendered pictures into one image, each scaled to w x h."""
    import numpy as np
    rows = (len(shots) + cols - 1) // cols
    out = np.zeros((rows * h, cols * w, 4), dtype=np.float32)
    for i, s in enumerate(shots):
        img = bpy.data.images.load(os.path.join(OUT, s + ".png"))
        img.scale(w, h)
        px = np.array(img.pixels[:], dtype=np.float32).reshape(h, w, 4)
        r, c = rows - 1 - i // cols, i % cols
        out[r * h:(r + 1) * h, c * w:(c + 1) * w] = px
        bpy.data.images.remove(img)
    im = bpy.data.images.new(name, cols * w, rows * h, alpha=True)
    im.pixels = out.ravel()
    im.filepath_raw = os.path.join(OUT, name + ".png")
    im.file_format = "PNG"
    im.save()


main()
if "ext" in VIEWS:
    sheet("sheet_ext_a", ["ext_020", "ext_065", "ext_110", "ext_155"])
    sheet("sheet_ext_b", ["ext_200", "ext_245", "ext_290", "ext_335"])
if "cockpit" in VIEWS:
    sheet("sheet_cockpit", ["cockpit_forward", "cockpit_dials", "cockpit_left_mirror", "cockpit_right_mirror"])
