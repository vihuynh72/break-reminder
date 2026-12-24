"""Ambient occlusion baked into each part's vertex colors.

The game multiplies vertex colors into the base colors and has no occlusion
of its own at this scale, so without this the cabin is lit as brightly as
the street. Inside, the bake is how much of the sky a point sees through the
glass, never below a floor that stands in for light bounced round the cabin;
outside, only creases and wheel arches darken. Tints a part was given (see
common.tint) go into the same colors.
"""
import bpy

SAMPLES = 256


def bake(names, distance, floor, glass="glass"):
    """Bakes occlusion within distance (m) into the named objects, lifted to at least floor. The
    object `glass`, if any, lets the sky in."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = SAMPLES
    scene.world = scene.world or bpy.data.worlds.new("ao")
    scene.world.light_settings.distance = distance
    if glass:
        glass = bpy.data.objects[glass]
        glass.visible_diffuse = glass.visible_glossy = glass.visible_shadow = False
        glass.visible_transmission = glass.visible_volume_scatter = False
    for name in names:
        ob = bpy.data.objects[name]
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
