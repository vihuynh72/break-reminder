"""Ambient occlusion baked into each part's vertex colors.

The game multiplies vertex colors into the base colors and has no occlusion
of its own at this scale, so without this the cabin is lit as brightly as
the street. Inside, the bake is how much of the sky a point sees through the
glass, never below a floor that stands in for light bounced round the cabin;
outside, only creases and wheel arches darken. Tints a part was given (see
common.tint) go into the same colors.
"""
import bpy

from kit.common import apply_modifiers, borrow_normals, join

SAMPLES = 256


def bake(names, distance, floor):
    """Bakes occlusion within distance (m) into the named objects, lifted to at least floor. The glass
    lets the sky in."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = SAMPLES
    scene.world = scene.world or bpy.data.worlds.new("ao")
    scene.world.light_settings.distance = distance
    _rays([o.name for o in bpy.data.objects if o.name in ("glass", "lamp_covers")], False)
    for name in names:
        ob = bpy.data.objects[name]
        # A point on a sharp edge belongs to each side by itself: shared, the dark wall of a recess
        # would smudge the paint round it.
        ob.modifiers.new("split", "EDGE_SPLIT").use_edge_angle = False
        apply_modifiers(ob)
        colors = ob.data.color_attributes
        attr = colors.active_color = colors.new("ao", "BYTE_COLOR", "POINT")
        bpy.ops.object.select_all(action="DESELECT")
        ob.select_set(True)
        bpy.context.view_layer.objects.active = ob
        bpy.ops.object.bake(type="AO", target="VERTEX_COLORS")
        values = [0.0] * (len(attr.data) * 4)
        attr.data.foreach_get("color", values)
        tints = ob.data.attributes.get("tint")
        shades = [1.0] * len(attr.data)
        if tints:
            tints.data.foreach_get("value", shades)
        values = [v if i % 4 == 3 else shades[i // 4] * (floor + (1 - floor) * v) for i, v in enumerate(values)]
        attr.data.foreach_set("color", values)


def _rays(names, seen):
    """Whether the bake's rays see the named objects."""
    for name in names:
        ob = bpy.data.objects[name]
        ob.visible_diffuse = ob.visible_glossy = ob.visible_shadow = seen
        ob.visible_transmission = ob.visible_volume_scatter = seen


def shade_car():
    """A whole car. What lies a millimetre over the paint (the object `skin`) and in its pockets
    (`lamp_units`, the lenses) would shade it in blotches, so the body is baked without them, then
    they are, and joined to it. The object `ref`, the skin before anything was cut into it, lends
    the body its normals and leaves the scene."""
    have = bpy.data.objects
    lying = [o.name for o in have if o.name in ("skin", "lamp_units") or o.name.startswith("lights_")]
    _rays(lying + ["ref"], False)
    bake([n for n in ("body", "wing") if n in have], distance=0.3, floor=0.3)
    _rays(lying, True)
    bake(["skin"], distance=0.3, floor=0.3)
    # A reflector's own depth, not the pocket's: it is made to be bright. Lamps that pop up get their
    # shade for its vertex colors too: paint without any is a kind of its own to the game, which
    # would stop for a moment to draw the first.
    bake(["lamp_units"] + [n for n in ("popup_left", "popup_right") if n in have], distance=0.04, floor=0.45)
    join("body", [have["body"], have["skin"], have["lamp_units"]])
    borrow_normals(have["body"], have["ref"])
    # Out of the scene, so not exported, but at hand for the lighter versions.
    bpy.context.scene.collection.objects.unlink(have["ref"])
    bake(["interior", "steering_wheel"], distance=10.0, floor=0.22)
