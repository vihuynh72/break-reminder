"""The windows, and what tells bonded glass from a hole when seen from outside: a black ceramic band
round the windscreen and the rear window, and the bars of the rear window's heater.

    glass(body, M) -> the windows, taken out of the body
    marks(glass) -> object to join into the body

A pane that faces up, forward or back rather than across the car is the windscreen or the rear
window, by which way it leans; side glass gets neither. Both marks are laid just inside the pane
at a fixed width whatever its mesh, and with no sheen of their own: from outside they show under
the glass's reflection, as a print on the glass does. They are seen from outside only. In a real
car the cabin's trim hides most of the band; drawn from the seat at a width that shows from outside,
it walled in the view out.
"""
import bmesh
from mathutils import Vector
from mathutils.bvhtree import BVHTree

from kit.common import mat, mesh_object, split_by_material

BAND = 0.07        # the band's width, m
BAR = 0.012        # a heater bar's width
CLEAR = 0.004      # and how far inside the band it lies
LIFT = 0.0015      # inside the glass
SIDEWAYS = 0.3     # side glass faces further across the car than this
STEP = 0.02        # along a heater bar, between points laid on the glass


def glass(body, M):
    """One-sided glass, seen from outside only. Lit from inside by the open
    sky the cabin hides, a pane's back would veil the whole view out."""
    g = split_by_material(body, M["glass"], "glass")
    M["glass"].use_backface_culling = True
    return g


def islands(bm):
    """The panes: faces joined by edges."""
    seen, out = set(), []
    for f in bm.faces:
        if f in seen:
            continue
        seen.add(f)
        stack, pane = [f], []
        while stack:
            g = stack.pop()
            pane.append(g)
            for e in g.edges:
                for h in e.link_faces:
                    if h not in seen:
                        seen.add(h)
                        stack.append(h)
        out.append(pane)
    return out


def outline(pane):
    """The pane's outer edge as an ordered ring of vertices."""
    faces = set(pane)
    # In the mesh's own order, so that a car comes out the same every time it is built.
    left = dict.fromkeys(e for f in pane for e in f.edges if sum(g in faces for g in e.link_faces) == 1)
    at = {}
    for e in left:
        for v in e.verts:
            at.setdefault(v, []).append(e)
    # The longest ring: a pane's own outer edge, not a hole's.
    rings = []
    while left:
        e = next(iter(left))
        del left[e]
        ring, v = [e.verts[0]], e.verts[1]
        while v != ring[0]:
            ring.append(v)
            e = next((x for x in at[v] if x in left), None)
            if e is None:
                break
            del left[e]
            v = e.other_vert(v)
        rings.append(ring)
    return max(rings, key=len)


def ribbon(points, normals, across):
    """Quads along a polyline, from each point to the point `across` from it, facing along normals."""
    verts, faces = [], []
    for p in points:
        verts += [p, p + across]
    for i in range(len(points) - 1):
        a, b, c, d = 2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1
        n = (verts[b] - verts[a]).cross(verts[d] - verts[a])
        faces.append((a, b, c, d) if n.dot(normals[i]) > 0 else (a, d, c, b))
    return verts, faces


def band(tree, ring):
    """The black band inside the ring, laid on the glass."""
    n = len(ring)
    pts = [v.co.copy() for v in ring]

    def inward(i):
        a, b = pts[i], pts[(i + 1) % n]
        face = ring[i].normal + ring[(i + 1) % n].normal
        w = face.cross(b - a).normalized()
        middle = (a + b) / 2
        _, _, _, d = tree.find_nearest(middle + w * 0.01)
        return w if d is not None and d < 0.005 else -w

    edge_in = [inward(i) for i in range(n)]
    verts, faces = [], []
    outer, inner = [], []
    for i in range(n):
        w0, w1 = edge_in[i - 1], edge_in[i]
        w = (w0 + w1).normalized()
        reach = BAND / max(0.5, w.dot(w1))
        for p, to in ((pts[i], outer), (pts[i] + w * reach, inner)):
            hit, normal, _, _ = tree.find_nearest(p)
            to.append(hit - normal * LIFT)
    # Triangles, each turned outward on its own: where a sharp corner twists
    # the strip, a quad would face the cabin in part and show from the seat.
    for i in range(n):
        j = (i + 1) % n
        up = ring[i].normal + ring[j].normal
        for tri in ((outer[i], outer[j], inner[j]), (outer[i], inner[j], inner[i])):
            e = (tri[1] - tri[0]).cross(tri[2] - tri[0])
            if e.length < 1e-9:
                continue
            base = len(verts)
            verts += list(tri if e.dot(up) > 0 else tri[::-1])
            faces.append((base, base + 1, base + 2))
    return verts, faces


def heater(tree, pane, ring):
    """The two bars that feed the rear window's heater, up its sides along the band. The wires between
    them are a hair wide: any that could be drawn would lie over the window in broken dashes when
    seen from behind the car."""
    area = sum(f.calc_area() for f in pane)
    n = sum((f.normal * f.calc_area() for f in pane), Vector()) / area
    n.normalize()
    centre = sum((f.calc_center_median() * f.calc_area() for f in pane), Vector()) / area
    up = (Vector((0, 0, 1)) - n * n.z).normalized()
    across = up.cross(n).normalized()
    edges = [(ring[i].co, ring[(i + 1) % len(ring)].co) for i in range(len(ring))]

    def inside(h, x):
        """The place on the glass, and its normal, or None on the band or off the pane."""
        hit, normal, _, _ = tree.ray_cast(centre + up * h + across * x + n * 0.3, -n, 0.6)
        if hit is None:
            return None
        for a, b in edges:
            ab = b - a
            t = max(0.0, min(1.0, (hit - a).dot(ab) / max(ab.length_squared, 1e-12)))
            if (a + ab * t - hit).length < BAND + CLEAR:
                return None
        return hit - normal * LIFT, normal

    heights = [(v.co - centre).dot(up) for f in pane for v in f.verts]
    wide = max(abs((v.co - centre).dot(across)) for f in pane for v in f.verts)
    verts, faces = [], []
    for side in (1, -1):
        run, h = [], min(heights)
        while h < max(heights):
            if inside(h, 0.0):
                near, far = 0.0, wide            # the last place inside, going out from the middle
                for _ in range(12):
                    x = (near + far) / 2
                    near, far = (x, far) if inside(h, side * x) else (near, x)
                run.append(inside(h, side * near))
            h += STEP
        v, f = ribbon([p for p, _ in run], [m for _, m in run], across * -side * BAR)
        base = len(verts)
        verts += v
        faces += [tuple(k + base for k in q) for q in f]
    return verts, faces


def marks(glass):
    """The band and the heater bars for the car's `glass` object, as one object."""
    frit = mat("frit", "#060606", rough=0.6, specular=0.0)
    frit.use_backface_culling = True
    lines = mat("heater_line", "#24170f", rough=0.6, specular=0.0)
    lines.use_backface_culling = True
    bm = bmesh.new()
    bm.from_mesh(glass.data)
    bm.transform(glass.matrix_world)
    bm.normal_update()
    verts, faces, kinds = [], [], []
    for pane in islands(bm):
        area = sum(f.calc_area() for f in pane)
        facing = sum((f.normal * f.calc_area() for f in pane), Vector()) / area
        if abs(facing.x) > SIDEWAYS:
            continue
        sub = bmesh.new()
        index = {}
        for f in pane:
            sub.faces.new([index.setdefault(v, sub.verts.new(v.co)) for v in f.verts])
        sub.normal_update()
        tree = BVHTree.FromBMesh(sub)
        ring = outline(pane)
        parts = [(band(tree, ring), 0)]
        if facing.y < 0:
            parts.append((heater(tree, pane, ring), 1))
        sub.free()
        for (v, f), kind in parts:
            base = len(verts)
            verts += v
            faces += [tuple(k + base for k in q) for q in f]
            kinds += [kind] * len(f)
    bm.free()
    return mesh_object("glazing", verts, faces, [frit, lines], kinds, smooth=False)
