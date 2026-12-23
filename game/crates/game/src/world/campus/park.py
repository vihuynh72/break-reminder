#!/usr/bin/env python3
"""Writes St. James Park's ground plan and its trees into park/data.rs.

    python3 park.py <cache folder> > park/data.rs

Works as `osm.py` and `plants.py` do and through them: they say what else
to install and what the sources are. OpenStreetMap (ODbL) gives the park's
two halves, its walks, benches and lamps; USGS lidar of 2020 and USDA NAIP
imagery of 2022 (both public domain) give each tree inside where it stands,
as tall and as wide as it is. Trees in the city's inventory are drawn by the
map already and are left out.

Nothing comes within CLEAR m of a track, and no trunk within CLEAR m of the
middle of a walk, a wall or a monument: the lidar shows a crown, not its
trunk, so a trunk found too near moves out from under its crown's middle,
and one with nowhere to go is left out.
"""

import json
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode = True
import osm  # noqa: E402
import plants  # noqa: E402

HALVES = (25902962, 1099433970)  # west and east of North 2nd Street
BOX = (37.3372, -121.8928, 37.3400, -121.8895)
CLEAR = 3.0
# Walks by their surface, and how wide each is on the imagery, m. The
# paving stones are red brick in photographs of the park ("St. James Park in
# the City of San Jose 06.jpg", Wikimedia Commons); the fine gravel is laid
# as asphalt, the nearest to its dull gray.
WALKS = {
    "paving_stones": ("Brick", 4.0),
    "concrete": ("Concrete", 2.4),
    "asphalt": ("Asphalt", 2.4),
    "fine_gravel": ("Asphalt", 2.0),
}
# One lamp to this much of a brick or concrete walk, this far off its edge,
# on either side in turn: OpenStreetMap has only two of them.
LAMPS = (24.0, 0.7)
# McKinley's and Naglee's monuments (landmarks/st_james_monuments.rs) and
# the ring where the fountain was: middle and radius.
STANDING = [((-185.6, -410.1), 5.4), ((-46.6, -375.2), 3.5), ((-125.6, -419.4), 5.0)]


def nearest(p, segments):
    """How far `p` is from the nearest of `segments`, and the way out."""
    best = (math.inf, 1.0, 0.0)
    for (ax, az), (bx, bz) in segments:
        dx, dz = bx - ax, bz - az
        t = max(0.0, min(1.0, ((p[0] - ax) * dx + (p[1] - az) * dz) / max(dx * dx + dz * dz, 1e-9)))
        ox, oz = p[0] - ax - dx * t, p[1] - az - dz * t
        d = math.hypot(ox, oz)
        if d < best[0]:
            best = (d, ox / max(d, 1e-9), oz / max(d, 1e-9))
    return best


def pairs(points):
    return list(zip(points, points[1:]))


def stations(path, every):
    """Points `every` m along `path`, each with the way the path runs."""
    out, at = [], every / 2
    for (ax, az), (bx, bz) in pairs(path):
        length = math.hypot(bx - ax, bz - az)
        while at < length:
            ux, uz = (bx - ax) / length, (bz - az) / length
            out.append(((ax + ux * at, az + uz * at), (ux, uz)))
            at += every
        at -= length
    return out


def hull(points):
    """The convex outline round `points`."""
    points = sorted(set(points))
    turn = lambda o, a, b: (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    out = []
    for run in (points, points[::-1]):
        side = []
        for p in run:
            while len(side) > 1 and turn(side[-2], side[-1], p) <= 0:
                side.pop()
            side.append(p)
        out += side[:-1]
    return out


def main():
    cache = sys.argv[1]
    os.makedirs(cache, exist_ok=True)
    fetch = lambda: json.dumps(osm.fetch(BOX)).encode()
    elements = json.load(open(plants.cached(cache, "osm.json", fetch)))["elements"]
    nodes = {e["id"]: osm.local(e["lat"], e["lon"]) for e in elements if e["type"] == "node"}
    ways = {e["id"]: (e.get("tags", {}), [nodes[n] for n in e["nodes"] if n in nodes])
            for e in elements if e["type"] == "way"}
    halves = [ways[w][1][:-1] for w in HALVES]
    outline = hull(halves[0] + halves[1])
    in_park = lambda p: any(osm.inside(p, half) for half in halves)
    lines = lambda keep: [s for tags, path in ways.values() if keep(tags) for s in pairs(path)]
    tracks = lines(lambda t: t.get("railway") in ("light_rail", "tram"))
    walls = lines(lambda t: "building" in t or t.get("barrier") == "wall")

    # The walks, cut where they come near a track.
    walks = []
    for way, (tags, path) in sorted(ways.items()):
        if osm.line_kind(tags) != "Path" or sum(map(in_park, path)) * 2 < len(path):
            continue
        cover, width = WALKS.get(tags.get("surface"), WALKS["concrete"])
        fine = [p for p, _ in stations(path, 0.5)]
        run = []
        for p in [path[0]] + fine + [path[-1], None]:
            if p and nearest(p, tracks)[0] >= CLEAR + width / 2:
                run.append(p)
            elif len(run) > 4:
                walks.append((way, cover, width, osm.simplify(run)))
                run = []
            else:
                run = []
    middles = [s for w in walks for s in pairs(w[3])]

    lamps, benches = [], []
    for e in elements:
        tags, p = e.get("tags", {}), nodes.get(e["id"])
        if e["type"] != "node" or not in_park(p) or nearest(p, tracks)[0] < CLEAR:
            continue
        if tags.get("highway") == "street_lamp":
            lamps.append(p)
        if tags.get("amenity") == "bench":
            # Off the edge of the walk nearest it, which it faces unless the
            # map says otherwise; one mapped twice is one.
            off = lambda w: nearest(p, pairs(w[3]))[0] - w[2] / 2
            walk = min(walks, key=off)
            _, ox, oz = nearest(p, pairs(walk[3]))
            out = max(0.0, 0.5 - off(walk))
            p = (p[0] + ox * out, p[1] + oz * out)
            toward = math.degrees(math.atan2(-ox, oz)) % 360
            facing = tags.get("direction", "")
            if all(math.dist(p, q) > 2.0 for q, _ in benches):
                benches.append((p, float(facing) % 360 if facing.lstrip("-").isdigit() else toward))
    for _, cover, width, path in walks:
        if cover == "Asphalt":
            continue
        for k, ((x, z), (ux, uz)) in enumerate(stations(path, LAMPS[0])):
            off = (width / 2 + LAMPS[1]) * (-1 if k % 2 else 1)
            p = (x - uz * off, z + ux * off)
            clear = nearest(p, middles)[0] > width / 2 + 0.3 and nearest(p, tracks)[0] > CLEAR
            if in_park(p) and clear and all(math.dist(p, q) > 12 for q in lamps):
                lamps.append(p)

    xs, zs = zip(*outline)
    box = (min(xs) - 20, min(zs) - 20, max(xs) + 20, max(zs) + 20)
    shape = (int((box[3] - box[1]) / plants.CELL), int((box[2] - box[0]) / plants.CELL))
    x, z, h, cls = plants.lidar(cache, box)
    ground, canopy, _, veg = plants.ground_and_canopy(x, z, h, cls, box, shape)
    green, _ = plants.ndvi(cache, box, shape, "-park")
    recorded = plants.city_trees(cache, box, "-park")

    def stand(p, reach):
        """`p` moved within `reach` to stand clear of everything, or None."""
        q = p
        for _ in range(8):
            gap, ox, oz = min(nearest(q, middles), nearest(q, tracks), nearest(q, walls))
            for (cx, cz), radius in STANDING:
                d = math.dist(q, (cx, cz))
                if d - radius < gap:
                    gap, ox, oz = d - radius, (q[0] - cx) / d, (q[1] - cz) / d
            if gap >= CLEAR:
                return q if in_park(q) and math.dist(p, q) <= reach else None
            q = (q[0] + ox * (CLEAR + 0.1 - gap), q[1] + oz * (CLEAR + 0.1 - gap))
        return None

    # The widest crowns first: a lesser top under one is a limb of it.
    trees = []
    for t in sorted(plants.trees(canopy, ground, x, z, h, veg, box), key=lambda t: -t["crown"]):
        kind = plants.kind(t)
        # The only palms in the park stand along 1st Street, in the city's
        # inventory; one found inside is the bare-trunked top of a sycamore.
        kind = kind if kind == "Conifer" else "Broadleaf"
        at = t["top"] if kind == "Conifer" else t["middle"]
        j, i = (int((t["top"][k] - box[k]) / plants.CELL) for k in (1, 0))
        leaves = green[max(j - 2, 0):j + 3, max(i - 2, 0):i + 3].mean()
        if not in_park(at) or t["height"] < 6 or t["crown"] < 5.8 or leaves < 0.06:
            continue
        if np.hypot(*(recorded - np.array(at)).T).min() < 5.0:
            continue
        if any(math.dist(at, q) < max(width * 0.45, 5.0) for _, q, _, width in trees):
            continue
        placed = stand(at, max(t["crown"] / 2, 2.0))
        if placed:
            trees.append((kind, placed, t["height"], max(t["crown"], min(t["spread"], 1.4 * t["crown"]))))

    out = sys.stdout
    out.write(
        "//! St. James Park's walks, lamps and benches, and the trees inside it,\n"
        "//! from `park.py`; do not edit by hand. The plan © OpenStreetMap\n"
        "//! contributors (ODbL); the trees from USGS 3DEP lidar\n"
        "//! (CA_SantaClaraCounty_2020) and USDA NAIP imagery of 2022, both public\n"
        "//! domain.\n\n"
        "use super::super::plan::{Cover, Line, Point, Stroke, Thing};\n"
        "use super::super::plants::{Kind::*, Plant};\n\n"
        "/// Round both halves of the park, ways %d and %d.\n" % HALVES
    )
    out.write(f"pub const OUTLINE: &[[f32; 2]] = {osm.rust(osm.simplify(outline + outline[:1])[:-1])};\n\n")
    out.write("pub const WALKS: &[Line] = &[\n")
    for way, cover, width, path in walks:
        out.write(f"    Line {{ stroke: Stroke::Path, cover: Cover::{cover}, width: {width:.1f}, "
                  f'name: "", path: {osm.rust(path)} }}, // way {way}\n')
    out.write("];\n\npub const LAMPS: &[Point] = &[\n")
    for px, pz in lamps:
        out.write(f'    Point {{ thing: Thing::Lamp, name: "", at: [{px:.1f}, {pz:.1f}] }},\n')
    out.write("];\n\n/// Each bench's place and the bearing it faces.\n")
    out.write("pub const BENCHES: &[([f32; 2], f32)] = &[\n")
    for (px, pz), facing in benches:
        out.write(f"    ([{px:.1f}, {pz:.1f}], {facing:.1f}),\n")
    out.write("];\n\n/// Kind, trunk [x, z], height and crown width in meters.\n")
    out.write("pub const TREES: &[Plant] = &[\n")
    for kind, (px, pz), height, crown in sorted(trees, key=lambda t: t[1]):
        out.write(f"    Plant({kind}, [{px:.1f}, {pz:.1f}], {height:.1f}, {crown:.1f}),\n")
    out.write("];\n")
    kinds = [t[0] for t in trees]
    print(f"{len(trees)} trees, {kinds.count('Conifer')} of them conifers; {len(walks)} walks; "
          f"{len(lamps)} lamps; {len(benches)} benches", file=sys.stderr)


if __name__ == "__main__":
    main()
