"""Build the car and render check pictures (not part of the export).

    blender -b -P assets/cars/wedge91/render.py -- <out dir> [views]

views is a comma list of: ext, side, wire, cockpit (default all).
"""
import math
import os
import sys
import tempfile

import bpy
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "coupe90")]
sys.dont_write_bytecode = True

import build  # noqa: E402
from common import link, mat  # noqa: E402
from layout import EYE  # noqa: E402

args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
OUT = args[0] if args else os.path.join(tempfile.gettempdir(), "wedge91-shots")
VIEWS = set((args[1] if len(args) > 1 else "ext,side,cockpit").split(","))
os.makedirs(OUT, exist_ok=True)


def stage():
    """A sky that grades from ground to blue, a grey floor and a low sun."""
    w = bpy.data.worlds.new("sky")
    bpy.context.scene.world = w
    nt = w.node_tree
    nt.nodes.clear()
    tc, sep, rng = nt.nodes.new("ShaderNodeTexCoord"), nt.nodes.new("ShaderNodeSeparateXYZ"), nt.nodes.new(
        "ShaderNodeMapRange")
    ramp, bg, out = nt.nodes.new("ShaderNodeValToRGB"), nt.nodes.new("ShaderNodeBackground"), nt.nodes.new(
        "ShaderNodeOutputWorld")
    rng.inputs["From Min"].default_value = -1
    cr = ramp.color_ramp
    cr.elements[0].position, cr.elements[0].color = 0.0, (0.05, 0.05, 0.05, 1)
    cr.elements[1].position, cr.elements[1].color = 1.0, (0.25, 0.45, 0.85, 1)
    cr.elements.new(0.49).color = (0.12, 0.11, 0.10, 1)
    cr.elements.new(0.52).color = (0.85, 0.88, 0.92, 1)
    nt.links.new(tc.outputs["Generated"], sep.inputs[0])
    nt.links.new(sep.outputs["Z"], rng.inputs["Value"])
    nt.links.new(rng.outputs["Result"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bg.inputs["Color"])
    nt.links.new(bg.outputs[0], out.inputs[0])
    bpy.ops.mesh.primitive_plane_add(size=60, location=(0, 0, 0))
    bpy.context.active_object.data.materials.append(mat("ground", "#6b6b68", rough=0.85))
    sun = bpy.data.lights.new("sun", "SUN")
    sun.energy, sun.angle = 3.5, math.radians(3)
    link(bpy.data.objects.new("sun", sun)).rotation_euler = (math.radians(50), 0, math.radians(-35))
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_EEVEE"
    sc.eevee.taa_render_samples = 32
    sc.view_settings.view_transform = "AgX"
    sc.view_settings.look = "AgX - Medium High Contrast"


def camera(name, loc, target, angle=None, lens=None, ortho=None, res=(1280, 720)):
    sc = bpy.context.scene
    cd = bpy.data.cameras.new(name)
    ob = link(bpy.data.objects.new(name, cd))
    ob.location = loc
    d = Vector(target) - Vector(loc)
    ob.rotation_euler = (0, 0, math.pi / 2) if d.z < -0.99 * d.length else d.to_track_quat("-Z", "Y").to_euler()
    cd.clip_start = 0.02
    if ortho:
        cd.type, cd.ortho_scale = "ORTHO", ortho
    elif angle:
        cd.sensor_fit, cd.angle = "VERTICAL", math.radians(angle)
    else:
        cd.lens = lens or 50
    sc.camera = ob
    sc.render.resolution_x, sc.render.resolution_y = res
    sc.render.filepath = os.path.join(OUT, name + ".png")
    bpy.ops.render.render(write_still=True)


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


def main():
    build.build()
    # Cull back faces like the game does, so inward faces and gaps show as holes.
    for m in bpy.data.materials:
        m.use_backface_culling = m.name != "glass" or m.use_backface_culling
    stage()
    tgt = (0, 0.0, 0.55)
    if "ext" in VIEWS:
        for i in range(8):
            a = math.radians(i * 45)
            camera(f"ext_{i * 45:03d}", (8.2 * math.sin(a), 8.2 * math.cos(a), 1.55), tgt)
        sheet("sheet_ext_a", ["ext_000", "ext_045", "ext_090", "ext_135"])
        sheet("sheet_ext_b", ["ext_180", "ext_225", "ext_270", "ext_315"])
    if "side" in VIEWS:
        camera("side", (12, 0, 0.6), (0, 0, 0.6), ortho=4.9, res=(1400, 560))
        camera("front", (0, 12, 0.6), (0, 0, 0.6), ortho=2.2, res=(900, 640))
        camera("rear", (0, -12, 0.6), (0, 0, 0.6), ortho=2.2, res=(900, 640))
        camera("top", (0, 0, 12), (0, 0, 0), ortho=4.9, res=(1400, 640))
    if "close" in VIEWS:
        camera("close_nose", (2.0, 4.2, 1.3), (0, 1.7, 0.45), lens=50)
        camera("close_tail", (2.0, -4.4, 1.5), (0, -1.8, 0.65), lens=50)
        camera("close_front", (0.0, 4.6, 0.75), (0, 1.5, 0.5), lens=50)
        camera("close_rear", (0.0, -4.8, 0.95), (0, -1.5, 0.6), lens=50)
        camera("close_wheel", (-2.0, 1.75, 0.5), (-0.76, 1.265, 0.29), lens=60)
        sheet("sheet_close", ["close_nose", "close_tail", "close_front", "close_rear", "close_wheel"])
    if "wire" in VIEWS:
        b = bpy.data.objects["body"]
        w = link(b.copy())
        w.data = b.data.copy()
        w.modifiers.new("w", "WIREFRAME").thickness = 0.0015
        w.data.materials.clear()
        w.data.materials.append(mat("wire", "#000000"))
        camera("wire_nose", (2.0, 4.2, 1.3), (0, 1.7, 0.45), lens=50)
        camera("wire_tail", (2.0, -4.4, 1.5), (0, -1.8, 0.65), lens=50)
        camera("wire_side", (4.5, 0.0, 1.6), (0, -0.2, 0.8), lens=35)
        bpy.data.objects.remove(w)
    if "cabin" in VIEWS:
        for name in ("body", "glass", "wing"):
            bpy.data.objects[name].hide_render = True
        camera("cabin_top", (0, -0.1, 6), (0, -0.1, 0), ortho=2.6, res=(1000, 1000))
        camera("cabin_side", (-6, -0.1, 0.65), (0, -0.1, 0.65), ortho=2.8, res=(1400, 700))
        camera("cabin_34", (-1.6, -1.9, 1.9), (-0.1, 0.25, 0.65), lens=28)
        sheet("sheet_cabin", ["cabin_top", "cabin_side", "cabin_34"], cols=3, w=600, h=480)
        for name in ("body", "glass", "wing"):
            bpy.data.objects[name].hide_render = False
    if "cockpit" in VIEWS:
        # A soft fill under the roof so the dark trim can be judged; the game lights it its own way.
        fill = bpy.data.lights.new("fill", "AREA")
        fill.energy, fill.size = 25, 0.8
        link(bpy.data.objects.new("fill", fill)).location = (0, -0.3, 1.05)
        e = EYE
        ob = bpy.data.objects
        camera("cockpit_forward", e, e + Vector((0, 1, -0.08)), angle=50)
        camera("cockpit_wide", e, e + Vector((0.25, 1, -0.25)), angle=75)
        camera("cockpit_dials", e, ob["needle_tach"].location if "needle_tach" in ob else e + Vector((0, 1, -0.4)),
               angle=30)
        camera("cockpit_left", e, e + Vector((-1, 0.6, -0.1)), angle=60)
        camera("cockpit_right", e, e + Vector((1, 0.5, -0.1)), angle=60)
        camera("cockpit_behind", e, e + Vector((0.4, -1, -0.05)), angle=70)
        sheet("sheet_cockpit", ["cockpit_forward", "cockpit_wide", "cockpit_dials", "cockpit_left",
                                "cockpit_right", "cockpit_behind"])


main()
