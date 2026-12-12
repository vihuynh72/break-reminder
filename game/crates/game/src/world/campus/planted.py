"""Writes planted.rs: the main campus's planted ground that OpenStreetMap
does not map, read from USGS NAIP four-band aerial imagery (public domain).

    python3 planted.py <osm.json> <red.png> <nir.png> --walls walls.json \
        --doors doors.json > planted.rs

<osm.json> is osm.py's saved Overpass answer for the main campus; the two
pictures are NAIP's red and near-infrared bands over the same box
(37.3315,-121.8875 to 37.3410,-121.8750), raw, from The National Map's
USGSNAIPImagery ImageServer: exportImage with bbox=-121.8875,37.3315,
-121.8750,37.3410, bboxSR=imageSR=4326, size=1840,1760, format=png,
pixelType=U8, bandIds=0 (red) or 3 (near infrared) and the raster function
"None". walls.json is the walls the game draws, a map building's outline or
a landmark's own walls where it stands in for one, written from the map by
`PITSTOP_PACK=<pack> PITSTOP_WALLS=walls.json cargo test -p pitstop-game
write_the_walls -- --ignored`; doors.json the doors the buildings draw, by
`PITSTOP_PACK=<pack> PITSTOP_DOORS=doors.json cargo test -p pitstop-game
write_the_doors -- --ignored`. Needs numpy, scipy and Pillow.

Ground green in the near infrared is planted: lawn where it is open, a bed
under the crown of a tree that stands in planting and along a building's
walls. A tree stands in planting when the ground round its crown is green;
under the crown of one standing in paving there is paving. What the map
has wins: its paths, steps, plazas, lawns, beds and the walls drawn, and
the gates and entrances, are cleared of planting, and are drawn over it.
"""

import argparse, json, math, re, sys

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

# osm.py beside this, without leaving its bytecode in the tree.
sys.dont_write_bytecode = True
import osm

W, S, E, N = -121.8875, 37.3315, -121.8750, 37.3410
X0, Z0, X1, Z1, R = 330.0, -440.0, 1230.0, 410.0, 0.25
NX, NZ = int((X1 - X0) / R), int((Z1 - Z0) / R)
# Near-infrared greenness above which ground is planted.
GREEN = 0.18
# Planting is kept this far from paths and steps, gates and entrances, m.
CLEAR, GATE, DOOR = 0.3, 3.0, 2.5
# Beds lie along walls this deep, m; the ring round a crown read for its
# ground lies this far outside it.
WALL, RING = 2.0, (1.0, 2.5)
# Traced edges are smoothed over this, m; nothing narrower than this
# stays, m; an edge this near a walk, an area or a wall runs flush with
# it, m. Smaller pieces are dropped, m².
SMOOTH, NARROWEST, REACH = 0.5, 1.5, 1.5
# Ground narrower than this between walls and walks is a strip, m. What
# lies beyond the ground along a wall is read this far past it, m.
STRIP, BEYOND = 6.0, 2.0
SMALLEST = 12.0
# An entrance stands on the wall drawn within this of it, m; its landing
# runs half a meter past its doors either side, this deep, before doors
# this wide, a main entrance's pair or another's single leaf, m. A mapped
# entrance whose landing lies this near a drawn door's is that door, m.
ON_WALL, LANDING, DOORWAY, SAME_DOOR = 1.5, 2.4, {"main": 2.4}, 2.5
# A landing with planting before it gets a walk out to paving this near, m;
# it keeps this far from a trunk, half a tree well's side, m.
WALK, WELL_HALF = 12.0, 0.75


def cell(p):
    return ((p[0] - X0) / R, (p[1] - Z0) / R)


def canvas():
    return Image.new("1", (NX, NZ), 0)


def mask(img):
    return np.asarray(img, dtype=bool)


def fill(draw, pts):
    if len(pts) >= 3:
        draw.polygon([cell(p) for p in pts], fill=1)


def stroke(draw, pts, width):
    draw.line([cell(p) for p in pts], fill=1, width=max(1, round(width / R)))
    for p in pts:
        disk(draw, p, width / 2)


def disk(draw, p, r):
    (cx, cz), rr = cell(p), r / R
    draw.ellipse([cx - rr, cz - rr, cx + rr, cz + rr], fill=1)


def metres(m):
    """How far each cell is from the nearest unset cell of `m`, m."""
    return ndimage.distance_transform_edt(m) * R


def opening(m, r):
    """`m` without what a disk of radius `r` m cannot reach inside it."""
    return metres(~(metres(m) > r)) <= r


def along_walls(band, walls):
    """`band` labelled by the side of a wall it lies along: the way away
    from the walls, square to the campus's grid, splits it at corners."""
    # Smoothed a little, so walls off the cells' axes face true.
    gz, gx = np.gradient(ndimage.gaussian_filter(metres(~walls), 2.0))
    # The grid's bearing, Paseo de San Carlos's, as an angle from east
    # toward south.
    grid = math.atan2(-math.cos(math.radians(56.7)), math.sin(math.radians(56.7)))
    way = np.round((np.arctan2(gz, gx) - grid) / (math.pi / 2)).astype(int) % 4
    labels, n = np.zeros(band.shape, int), 0
    for k in range(4):
        side, m = ndimage.label(band & (way == k))
        labels[side > 0] = side[side > 0] + n
        n += m
    return labels, n


def landing(door, walls):
    """The landing before an entrance on a wall drawn: its middle, its
    length along the wall and depth out from it, the wall's bearing and
    the way out; None if the entrance is on no wall drawn, as a gate's is."""
    at, kind = door
    best = None
    for o in walls:
        for a, b in zip(o, o[1:] + o[:1]):
            dx, dz = b[0] - a[0], b[1] - a[1]
            length = math.hypot(dx, dz)
            if length < 1e-6:
                continue
            t = max(0.0, min(length, ((at[0] - a[0]) * dx + (at[1] - a[1]) * dz) / length))
            foot = (a[0] + dx / length * t, a[1] + dz / length * t)
            d = math.dist(at, foot)
            if d < ON_WALL and (best is None or d < best[0]):
                best = (d, foot, (dx / length, dz / length), o)
    if best is None:
        return None
    _, foot, (ux, uz), o = best
    out = (uz, -ux)
    if osm.inside((foot[0] + out[0] * 0.1, foot[1] + out[1] * 0.1), o):
        out = (-out[0], -out[1])
    middle = (foot[0] + out[0] * LANDING / 2, foot[1] + out[1] * LANDING / 2)
    return middle, (DOORWAY.get(kind, 1.2) + 1.0, LANDING), math.degrees(math.atan2(ux, -uz)) % 360, out


def corners(middle, size, bearing):
    """A rectangle's corners: its middle, its length along `bearing`
    (degrees clockwise from north) and its width across."""
    b = math.radians(bearing)
    along = (math.sin(b) * size[0] / 2, -math.cos(b) * size[0] / 2)
    across = (math.cos(b) * size[1] / 2, math.sin(b) * size[1] / 2)
    return [(middle[0] + sa * along[0] + sc * across[0], middle[1] + sa * along[1] + sc * across[1])
            for sa, sc in ((-1, -1), (1, -1), (1, 1), (-1, 1))]


def greenness(red, nir):
    r = np.asarray(Image.open(red), dtype=float)
    n = np.asarray(Image.open(nir), dtype=float)
    h, w = r.shape
    xs = X0 + (np.arange(NX) + 0.5) * R
    zs = Z0 + (np.arange(NZ) + 0.5) * R
    lon = xs / (osm.PER_DEGREE * osm.COS) + osm.ORIGIN[1]
    lat = osm.ORIGIN[0] - zs / osm.PER_DEGREE
    col = np.clip(((lon - W) / (E - W) * w).astype(int), 0, w - 1)
    row = np.clip(((N - lat) / (N - S) * h).astype(int), 0, h - 1)
    r, n = r[np.ix_(row, col)], n[np.ix_(row, col)]
    return (n - r) / np.maximum(n + r, 1.0)


def trees():
    data = open("plants/data.rs").read()
    found = re.findall(r"Plant\(\w+, \[(-?[\d.]+), (-?[\d.]+)\], [\d.]+, ([\d.]+)\)", data)
    return [((float(x), float(z)), float(c)) for x, z, c in found]


def rings(m):
    """The boundaries of `m`, as closed rings of world points (marching
    squares on cell corners), each with its nesting depth."""
    p = np.pad(m, 1).astype(np.uint8)
    # Edges between a set cell and an unset one, as segments between
    # corners, each turning the same way round the set cells.
    segs = {}
    zs, xs = np.nonzero(p[:, 1:] != p[:, :-1])
    for z, x in zip(zs, xs):
        a, b = (x + 1, z), (x + 1, z + 1)
        s, t = (a, b) if p[z, x] else (b, a)
        segs.setdefault(s, []).append(t)
    zs, xs = np.nonzero(p[1:, :] != p[:-1, :])
    for z, x in zip(zs, xs):
        a, b = (x, z + 1), (x + 1, z + 1)
        s, t = (b, a) if p[z, x] else (a, b)
        segs.setdefault(s, []).append(t)
    out = []
    while segs:
        start, ends = next(iter(segs.items()))
        nxt = ends.pop()
        if not ends:
            del segs[start]
        ring = [start]
        while nxt != start and nxt in segs:
            ring.append(nxt)
            ends = segs[nxt]
            following = ends.pop()
            if not ends:
                del segs[nxt]
            nxt = following
        pts = [(X0 + (x - 1) * R, Z0 + (z - 1) * R) for x, z in ring]
        if len(pts) >= 4:
            out.append(osm.simplify(pts + [pts[0]], 0.3)[:-1])
    out = [r for r in out if len(r) >= 3 and abs(area(r)) >= SMALLEST]
    depth = [sum(osm.inside(r[0], o) for o in out if o is not r) for r in out]
    return list(zip(out, depth))


def area(r):
    return sum(r[k][0] * r[(k + 1) % len(r)][1] - r[(k + 1) % len(r)][0] * r[k][1] for k in range(len(r))) / 2


def main():
    args = argparse.ArgumentParser()
    args.add_argument("osm")
    args.add_argument("red")
    args.add_argument("nir")
    args.add_argument("--walls", required=True)
    args.add_argument("--doors", required=True)
    args = args.parse_args()
    els = json.load(open(args.osm))["elements"]
    nodes = {e["id"]: osm.local(e["lat"], e["lon"]) for e in els if e["type"] == "node"}
    ways = [e for e in els if e["type"] == "way"]
    green = greenness(args.red, args.nir) > GREEN

    grounds, mapped, buildings, crowns, lawns = canvas(), canvas(), canvas(), canvas(), canvas()
    g, m, b, c, ln = (ImageDraw.Draw(i) for i in (grounds, mapped, buildings, crowns, lawns))
    precinct = [nodes[n] for n in next(w for w in ways if w["id"] == osm.PRECINCT)["nodes"]]
    fill(g, precinct)
    # The walls drawn, not OpenStreetMap's outlines, which miss them by meters.
    walls = [o for outlines in json.load(open(args.walls)).values() for o in outlines]
    for o in walls:
        fill(b, o)
    for e in ways:
        tags, pts = e.get("tags", {}), [nodes[n] for n in e["nodes"] if n in nodes]
        if tags.get("building") or tags.get("building:part"):
            continue
        if e["nodes"][0] == e["nodes"][-1] and osm.area_kind(tags):
            fill(m, pts)
            if osm.area_kind(tags) in ("Lawn", "Bed", "Field", "Turf"):
                fill(ln, pts)
        kind = osm.line_kind(tags)
        if kind in ("Path", "Steps"):
            stroke(m, pts, osm.width(tags, osm.WIDTHS.get(tags.get("highway"), 2.0)) + 2 * CLEAR)
        elif kind == "Wall":
            stroke(m, pts, 0.3 + 2 * CLEAR)
    # A landing before each door the buildings draw, and before each mapped
    # entrance on a wall drawn that is not one of those.
    landings = []
    for x, z, facing, width in json.load(open(args.doors)):
        out = (math.sin(math.radians(facing)), -math.cos(math.radians(facing)))
        middle = (x + out[0] * LANDING / 2, z + out[1] * LANDING / 2)
        landings.append((middle, (width + 1.0, LANDING), (facing + 90) % 360, out))
    drawn, mapped_doors = len(landings), 0
    for e in els:
        tags = e.get("tags", {})
        if e["type"] == "node" and tags.get("barrier") == "gate":
            disk(m, nodes[e["id"]], GATE)
        elif e["type"] == "node" and "entrance" in tags:
            disk(m, nodes[e["id"]], DOOR)
            if tags.get("indoor") == "door":
                continue
            found = landing((nodes[e["id"]], tags["entrance"]), walls)
            if found and not any(math.dist(found[0], other[0]) < SAME_DOOR for other in landings):
                landings.append(found)
                mapped_doors += 1
    landings = [d for d in landings if all(osm.inside(p, precinct) for p in corners(*d[:3]))]
    for middle, (length, depth), bearing, _ in landings:
        fill(m, corners(middle, (length + 2 * CLEAR, depth + 2 * CLEAR), bearing))
    print(f"{drawn} doors drawn and {mapped_doors} more mapped: {len(landings)} landings on the grounds",
          file=sys.stderr)
    for p, crown in trees():
        disk(c, p, crown / 2)
    grounds, mapped, buildings, crowns, lawns = map(mask, (grounds, mapped, buildings, crowns, lawns))

    # A tree stands in planting where the ground just outside its crown,
    # and under no other's, is mostly green.
    yz, yx = np.mgrid[0:NZ, 0:NX]
    planted_crowns = canvas()
    pc = ImageDraw.Draw(planted_crowns)
    for p, crown in trees():
        (cx, cz), r = cell(p), crown / 2 / R
        lo, hi = r + RING[0] / R, r + RING[1] / R
        z0, z1 = max(int(cz - hi), 0), min(int(cz + hi) + 1, NZ)
        x0, x1 = max(int(cx - hi), 0), min(int(cx + hi) + 1, NX)
        d = np.hypot(yx[z0:z1, x0:x1] - cx, yz[z0:z1, x0:x1] - cz)
        ring = (d >= lo) & (d <= hi) & ~crowns[z0:z1, x0:x1] & ~buildings[z0:z1, x0:x1]
        if ring.sum() and green[z0:z1, x0:x1][ring].mean() > 0.5:
            disk(pc, p, crown / 2 * 0.9)
    planted_crowns = mask(planted_crowns)

    allowed = grounds & ~mapped & ~buildings
    traced = ((green & ~crowns) | planted_crowns) & allowed
    # Smoothed, so no pixel steps show where a piece stands free.
    traced = ndimage.gaussian_filter(traced.astype(float), SMOOTH / R) > 0.5
    # A strip between two walks, or between a wall's ground and a walk,
    # ended by a crossing walk, a door or the open ground it meets, is
    # planted whole where the imagery shows green along most of it, and not
    # at all where less.
    along = allowed & (metres(~buildings) <= WALL)
    strips, n = ndimage.label(allowed & ~opening(allowed, STRIP / 2) & ~along)
    share = ndimage.mean(traced, strips, np.arange(1, n + 1))
    whole = np.concatenate([[False], share >= 0.5])[strips]
    none = np.concatenate([[False], share < 0.5])[strips]
    traced = (traced | whole) & ~none
    # The ground along each side of a wall, ended likewise, is planted whole
    # where the imagery shows green along most of it; where less, it is
    # lawn running to the wall if planting lies beyond it, and paved only
    # if paving does: no paving between a wall and a lawn but a walk.
    sides, m = along_walls(along, buildings)
    green_along = ndimage.mean(traced, sides, np.arange(1, m + 1)) >= 0.5
    _, (iz, ix) = ndimage.distance_transform_edt(sides == 0, return_indices=True)
    out = grounds & ~buildings & (metres(~buildings) > WALL) & (metres(~buildings) <= WALL + BEYOND)
    beyond = ndimage.mean(traced | lawns, np.where(out, sides[iz, ix], 0), np.arange(1, m + 1))
    lawn_to_wall = ~green_along & (np.nan_to_num(beyond) >= 0.5)
    planted_side = np.concatenate([[False], green_along | lawn_to_wall])[sides]
    paved_side = np.concatenate([[False], ~green_along & ~lawn_to_wall])[sides]
    lawned = np.concatenate([[False], lawn_to_wall])[sides]
    print(f"{n} strips: {int((share >= 0.5).sum())} planted whole, {int((share < 0.5).sum())} cleared; "
          f"{m} sides of walls: {int(green_along.sum())} planted as the imagery shows, "
          f"{int(lawn_to_wall.sum())} lawn to the wall, {int(m - green_along.sum() - lawn_to_wall.sum())} paved",
          file=sys.stderr)
    traced = (traced | planted_side) & ~paved_side
    none |= paved_side
    # Pieces and necks narrower than a mower's pass are dropped, but for
    # those beside a lawn the map has.
    planted = opening(traced | lawns, NARROWEST / 2) & allowed
    # Within reach of a walk, an area, a wall or the grounds' edge, an
    # edge runs flush with it, square at the corners, and so does a mapped
    # lawn's with a walk or wall; never back into ground left bare whole.
    near = (metres(~planted) <= REACH) & (metres(allowed) <= REACH)
    near |= (metres(~lawns) <= REACH) & (metres(allowed | lawns) <= REACH)
    planted = (planted | near) & allowed & ~none
    # Where planting meets a mapped lawn it runs half a meter under it, so
    # no seam opens between them when their edges are simplified.
    planted |= lawns & (metres(lawns) <= 0.5) & (metres(~planted) <= 0.6)
    beds = planted & (planted_crowns | ((metres(~buildings) <= WALL) & ~lawned))
    beds = opening(beds, NARROWEST / 2)
    before, n = ndimage.label(traced)
    kept = np.unique(before[planted & traced])
    snapped = np.unique(before[ndimage.binary_dilation(planted & ~traced) & traced])
    print(f"{n} pieces traced, {n - len(kept[kept > 0])} dropped, "
          f"{len(snapped[snapped > 0])} squared to an edge", file=sys.stderr)

    # Before a landing with planting before it, a walk of its pavers as
    # wide as its doors runs straight out to the nearest paving, if near.
    paved = grounds & ~buildings & ~planted & ~lawns
    walks, far, treed, trunks = [], [], [], trees()
    for middle, (length, depth), bearing, out in landings:
        along = (math.sin(math.radians(bearing)), -math.cos(math.radians(bearing)))
        width = length - 1.0
        edge = (middle[0] + out[0] * depth / 2, middle[1] + out[1] * depth / 2)

        def ahead(s):
            """How much of the doors' width s m out from the landing is
            paving, and whether a wall stands there."""
            at = [cell((edge[0] + out[0] * s + along[0] * t, edge[1] + out[1] * s + along[1] * t))
                  for t in np.linspace(-width / 2, width / 2, 5)]
            at = [(int(cz), int(cx)) for cx, cz in at if 0 <= cx < NX and 0 <= cz < NZ]
            return (np.mean([paved[i] for i in at]) if at else 0.0), any(buildings[i] for i in at)

        # Planting within a few meters straight out, before any wall, and
        # the paving past it.
        steps = np.arange(0.25, WALK, 0.25)
        start = next((s for s in steps if s <= 3.0 and (ahead(s)[1] or ahead(s)[0] < 0.25)), None)
        if start is None or ahead(start)[1]:
            continue
        reach = next((s for s in steps if s > start and (ahead(s)[1] or ahead(s)[0] >= 0.75)), None)
        if reach is None or ahead(reach)[1]:
            far.append(middle)
            continue
        long = reach + 0.3

        def walk_at(shift):
            """The walk shifted `shift` m along the wall, if no trunk's
            well would lie on it."""
            middle = (edge[0] + out[0] * long / 2 + along[0] * shift, edge[1] + out[1] * long / 2 + along[1] * shift)
            for (x, z), _ in trunks:
                u = (x - middle[0]) * out[0] + (z - middle[1]) * out[1]
                v = (x - middle[0]) * along[0] + (z - middle[1]) * along[1]
                if abs(u) < long / 2 + WELL_HALF and abs(v) < width / 2 + WELL_HALF:
                    return None
            return middle, (long, width), math.degrees(math.atan2(out[0], -out[1])) % 360

        # Beside a tree on its line rather than into its well.
        walk = walk_at(0.0) or walk_at(width) or walk_at(-width)
        if walk is None:
            treed.append(middle)
            continue
        walks.append(walk)
        cleared = canvas()
        fill(ImageDraw.Draw(cleared), corners(walk[0], (long, width + 2 * CLEAR), walk[2]))
        planted &= ~mask(cleared)
        beds &= ~mask(cleared)
    print(f"{len(walks)} walks laid out to landings; no paving within {WALK:.0f} m of "
          + ", ".join(f"{x:.0f},{z:.0f}" for x, z in far) + "; trees in the way of "
          + ", ".join(f"{x:.0f},{z:.0f}" for x, z in treed), file=sys.stderr)

    layers = {"PLANTED": [], "PAVED": [], "BEDS": [], "CLEARINGS": []}
    for r, depth in rings(planted):
        if depth == 0:
            layers["PLANTED"].append(("Lawn", r))
        elif depth == 1:
            layers["PAVED"].append(("Grounds", r))
    for r, depth in rings(beds):
        if depth == 0:
            layers["BEDS"].append(("Bed", r))
        elif depth == 1:
            (cx, cz) = cell(r[0])
            inner = planted[min(max(int(cz), 0), NZ - 1), min(max(int(cx), 0), NX - 1)]
            layers["CLEARINGS"].append(("Lawn" if inner else "Grounds", r))

    out = sys.stdout
    out.write(
        "//! The main campus's planted ground that OpenStreetMap does not map,\n"
        "//! read from USGS NAIP four-band aerial imagery (public domain) and\n"
        "//! cleared of what OpenStreetMap maps (© OpenStreetMap contributors,\n"
        "//! ODbL). Generated by `planted.py`; do not edit by hand. Its header\n"
        "//! says how to regenerate it.\n\n"
        "use super::plan::{Area, Cover};\n\n"
        "/// Laid in this order, each over the last: planted ground, the\n"
        "/// grounds' paving showing through it, beds, and what shows through\n"
        "/// those.\n"
        "pub const LAYERS: &[&[Area]] = &[PLANTED, PAVED, BEDS, CLEARINGS];\n\n"
        "/// The landings before the buildings' doors on the grounds, and the\n"
        "/// walks out to those with planting before them, kept clear of\n"
        "/// planting: each one's middle, its length and width, and the bearing\n"
        "/// of its length, m and degrees clockwise from north.\n"
        "pub const LANDINGS: &[([f32; 2], [f32; 2], f32)] = &["
        + ", ".join(f"([{x:.1f}, {z:.1f}], [{l:.1f}, {d:.1f}], {b:.1f})"
                    for (x, z), (l, d), b in [d[:3] for d in landings] + walks)
        + "];\n"
    )
    for name, areas in layers.items():
        out.write(f"\nconst {name}: &[Area] = &[\n")
        for cover, r in areas:
            out.write(f"    Area {{ cover: Cover::{cover}, name: \"\", outline: {osm.rust(r)} }},\n")
        out.write("];\n")


if __name__ == "__main__":
    main()
