"""Rebuild the wedge91 model and export wedge91.glb next to this script.

    blender -b -P assets/cars/wedge91/build.py

skin.py and canopy.py lay the body as two smooth surfaces; bodywork.py, nose.py, tail.py and
canopy.py cut the panels, lamps and windows into them with the kit's panels; trim.py, dashboard.py
and inside.py add the rest. Wheels, mirrors' glass, dials and the bake are the kit's; see
assets/cars/README.md for what the game reads.
"""
import os
import sys

import bmesh
import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.dirname(HERE)]
sys.dont_write_bytecode = True

import bodywork  # noqa: E402
import canopy  # noqa: E402
import dashboard  # noqa: E402
import inside  # noqa: E402
import layout  # noqa: E402
import nose  # noqa: E402
import skin  # noqa: E402
import tail  # noqa: E402
import trim  # noqa: E402
from kit import ao, glazing, light, scene, wheels  # noqa: E402
from kit.cabin import smoothstep  # noqa: E402
from kit.common import copy_object, join, mat, mirror_x, tint  # noqa: E402
from kit.panels import Skin, carve, drop_slots, finish, keep_only  # noqa: E402


def gather(name, parts, uv=False):
    """Joins parts, each with a tint."""
    for p in parts:
        if "tint" not in p.data.attributes:
            tint(p, 1.0)
        while p.data.uv_layers and not uv:
            p.data.uv_layers.remove(p.data.uv_layers[0])
    return join(name, parts)


def split(ob, material):
    """Takes the faces that are not in `material` out into an object of their own: a point that
    paint and a dark wall share could only have one shade."""
    rest = copy_object(ob, ob.name + "_walls")
    keep_only(ob, material)
    bm = bmesh.new()
    bm.from_mesh(rest.data)
    k = [i for i, m in enumerate(rest.data.materials) if m == material]
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index in k], context="FACES")
    bm.to_mesh(rest.data)
    bm.free()
    return rest


def drop_slivers(ob):
    """Takes out the hair-thin triangles the cuts leave along a pane's edge: one that lies edge-on to
    the driver counts as a pane that faces them."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=.0008)
    bmesh.ops.triangulate(bm, faces=bm.faces)
    thin = [f for f in bm.faces if f.calc_area() < 5e-7 or f.normal.dot(f.calc_center_median() - layout.EYE) * f.calc_area() < 1e-6]
    assert sum(f.calc_area() for f in thin) < 5e-5, "a pane faces the driver"
    bmesh.ops.delete(bm, geom=thin, context="FACES")
    bm.to_mesh(ob.data)
    bm.free()


def shade_paint(ob):
    """The paint's shade is a rule, not a bake: whole above the wheels, a little less towards the
    road and under the wing. A bake at the points a cut leaves behind would show as stains in the paint."""
    me = ob.data
    tints = [0.0] * len(me.vertices)
    me.attributes["tint"].data.foreach_get("value", tints)
    a = me.color_attributes.active_color = me.color_attributes.new("ao", "BYTE_COLOR", "POINT")
    for v, t, c in zip(me.vertices, tints, a.data):
        x, y, z = v.co
        k = t * (.72 + .28 * smoothstep(.10, .44, z))
        if abs(x) < tail.SPAN and .78 < z < .866:           # the deck under the wing sees little sky
            k *= 1 - .75 * smoothstep(-1.70, -1.80, y) * smoothstep(-2.13, -2.02, y)
        c.color = (k, k, k, 1)


# Five wide, flat blades that merge into the hub, with small rounded openings out by the lip.
wheels.DESIGNS["blade"] = dict(spokes=5, openings=[dict(at=0.5, ends=(0.485, 0.91), half=(0.10, 0.165, 0.22, 0.26, 0.285),
                                                        round=(0.14, 0.18), sweep=0.0)],
                               dish=1.2, step=0.009, thick=0.036, relief=((0.14, 0.0014), (0.32, 0.0030), (0.5, 0.0035), (0.68, 0.0030), (0.86, 0.0014)))


def build():
    scene.start()
    M = wheels.materials(layout.materials(), "#c3c6ca", caliper="#2a2b2d")
    shell, fine = skin.build(M["paint"])
    S = Skin(shell, fine, skin.Y_NOSE)
    for c in bodywork.wells(M):
        S.cut(c)
    ref = copy_object(shell, "ref")
    paint = [bodywork.arch(S, i, s, M) for i in (0, 1) for s in (1, -1)] + bodywork.panels(S, M)
    body = bodywork.scoop(S, M) + bodywork.vent(S, ref, M)

    wing, tail_cover, right, left, parts, units = tail.build(S, ref, M)
    body += parts
    front, parts, more, doors = nose.build(S, ref, M)
    body += parts
    units += more

    top, top_fine = canopy.build(M["canopy"])
    ring = canopy.foot_ring(top)
    canopy.close_foot(top, mat("_slot"))
    C = Skin(top, top_fine)
    top_ref = copy_object(top, "top_ref")
    screens, sides, parts, bare = canopy.windows(C, top_ref, M)
    body.append(canopy.seal(S, ring, M))
    C.tag_normals(M["canopy"])
    drop_slots(top)
    paint += [top] + parts
    room = inside.build(C, bare, M)

    amber, red, parts = trim.markers(S, M)
    body += parts + trim.handles(C, S, M) + trim.wipers(S, M) + trim.washers(S, M) + trim.floor(M)
    parts, rear_view = trim.mirrors(M)
    paint += parts
    dash_parts = dashboard.build(M)

    S.tag_normals(M["paint"])
    bodywork.drop_floor(shell)
    drop_slots(shell)
    popups = nose.take_doors(S, doors, M)
    body.append(split(shell, M["paint"]))
    paint.append(shell)

    panes = join("panes", screens + sides)
    body.append(glazing.marks(panes))
    M["glass"].use_backface_culling = True
    for name, group in (("glass", [panes]), ("lamp_covers", [tail_cover] + front["cover"])):
        pane = join(name, group)
        drop_slivers(pane)
        finish(pane)
    _, calipers = wheels.fit(M, **layout.WHEELS)
    gather("paintwork", paint)
    gather("body", body + calipers)
    gather("lamp_units", units)
    finish(gather("interior", rear_view + dash_parts + room, uv=True))
    finish(gather("wing", [wing]))
    for name, node in popups.items():
        finish(gather(name, [node]))
    for name, group in (("lights_head", front["head"]), ("lights_tail", right["tail"] + left["tail"] + [red, mirror_x(red, "red_l")]),
                        ("lights_brake", right["brake"] + left["brake"]), ("lights_turn_right", right["turn"] + front["turn_right"] + [amber]),
                        ("lights_turn_left", left["turn"] + front["turn_left"] + [mirror_x(amber, "amber_l")])):
        finish(join(name, group))
    for ob in (fine, ref, top_fine, top_ref):
        bpy.data.objects.remove(ob)
    scene.driver(layout.EYE, layout.HEAD_ROOM)


def bake():
    have = bpy.data.objects
    shade_paint(have["paintwork"])
    ao.bake(["body", "wing"], distance=0.3, floor=0.3)
    # What stands in a lamp and a lamp door that opens are shaded by themselves alone.
    ao.bake(["lamp_units", "popup_left", "popup_right"], distance=0.04, floor=0.45)
    ao.bake(["interior", "steering_wheel"], distance=10.0, floor=0.22)
    finish(join("body", [have["body"], have["paintwork"], have["lamp_units"]]))


def uncut():
    """The skin with nothing cut into it, body and canopy one closed piece, for the lighter versions."""
    body, body_fine = skin.build(mat("paint"))
    top, top_fine = canopy.build(mat("canopy_black"))
    canopy.close_foot(top, mat("_slot"))
    carve(body, top, "UNION")
    for ob in (body_fine, top_fine):
        bpy.data.objects.remove(ob)
    return body


if __name__ == "__main__":
    build()
    bake()
    path = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else os.path.join(HERE, "wedge91.glb")
    scene.export(path)
    light.export(path[:-4], uncut(), layout)
