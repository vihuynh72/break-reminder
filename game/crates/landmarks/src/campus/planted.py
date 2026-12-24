"""Writes planted.rs: the main campus's planted ground that OpenStreetMap
does not map, read from USGS NAIP four-band aerial imagery (public domain).

    python3 planted.py <osm.json> <red.png> <nir.png> --walls walls.json \
        --doors doors.json > planted.rs

<osm.json> is osm.py's saved Overpass answer for the main campus; the two
pictures are NAIP's red and near-infrared bands over the same box, raw,
from The National Map's USGSNAIPImagery ImageServer: exportImage with
bbox=-121.8875,37.3315,-121.8750,37.3410, bboxSR=imageSR=4326,
size=1840,1760, format=png, pixelType=U8, bandIds=0 (red) or 3 (near
infrared), the raster function "None" and f=json. The server keeps its
pixels square in degrees, so it widens the box's shorter side: its answer
gives the picture's address and the extent it was drawn over. Save that
answer beside each picture as <picture>.json; the pictures are read over
its extent, and the script stops if the green it reads does not fall on
the grass the map has. walls.json is the walls the game draws, a map
building's outline or a landmark's own walls where it stands in for one,
written from the map by
`PITSTOP_PACK=<pack> PITSTOP_WALLS=walls.json cargo test -p pitstop-landmarks
write_the_walls -- --ignored`; doors.json the doors the buildings draw, by
`PITSTOP_PACK=<pack> PITSTOP_DOORS=doors.json cargo test -p pitstop-landmarks
write_the_doors -- --ignored`. Needs numpy, scipy and Pillow.

The South Campus's landings, into planted_south.rs, from osm.py's saved
answer for it and the two bands over its box (bbox=-121.8745,37.3140,
-121.8600,37.3260, size=2140,2220):

    python3 planted.py <south.json> <red.png> <nir.png> --walls walls.json \
        --doors doors.json --precinct 301341390 --plants plants/south.rs \
        --landings-only > planted_south.rs

Ground green in the near infrared is planted: lawn where it is open and
under the trees that stand in it, up to their trunks, and a bed along a
building's walls. A tree stands in planting when the ground round its crown
is green; under the crown of one standing in paving there is paving. What
the map has wins: its paths, steps, plazas, lawns, beds and the walls
drawn, and the gates and entrances, are cleared of planting, and are drawn
over it.
"""

import argparse, json, math, re, sys

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

# osm.py beside this, without leaving its bytecode in the tree.
sys.dont_write_bytecode = True
import osm

X0, Z0, X1, Z1, R = 330.0, -440.0, 1230.0, 410.0, 0.25
NX, NZ = int((X1 - X0) / R), int((Z1 - Z0) / R)
# The planting's trees and shrubs.
PLANTS = "plants/data.rs"
# Near-infrared greenness above which ground is planted.
GREEN = 0.18
# The least correlation of greenness with the grass each precinct's plan
# maps for its pictures to count as placed right. Over the box returned
# they read 0.33 and 0.55; over the box asked for, 0.12 and 0.40.
GRASS = ("Lawn", "Field", "Turf", "Soccer", "Football", "Baseball", "Softball")
PLACED = {osm.PRECINCT: 0.25, 301341390: 0.47}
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
# Planting is squared in cells this wide, the grounds' slabs, m.
SLAB = 1.5
# An entrance stands on the wall drawn within this of it, m; its landing
# runs half a meter past its doors either side, this deep, before doors
# this wide, a main entrance's pair or another's single leaf, m. A mapped
# entrance whose landing lies this near a drawn door's is that door, m.
ON_WALL, LANDING, DOORWAY, SAME_DOOR = 1.5, 2.4, {"main": 2.4}, 2.5
# A service door's apron of concrete runs this deep, m, and as wide as a
# landing.
APRON = 3.0
# A landing with planting before it gets a walk out to paving this near, m,
# which may run out at most this far before it turns along the wall, m;
# it keeps this far from a trunk, half a tree well's side, m.
WALK, TURN, WELL_HALF = 12.0, 6.0, 0.75
# The mapped areas that are paving; with --landings-only, where the map's
# own ground cover stands and not traced planting, a door is walked out to
# those, or to a mapped path, this near, m.
PAVED = ("Concrete", "Pavers", "Brick", "Asphalt", "Lot", "Court", "Tennis", "Basketball")
MAPPED_WALK = 15.0
# The paving kept round each kind of furniture the map places, m.
UNDER = {"Table": 1.6, "Bench": 1.0, "BikeRack": 1.0, "Bin": 0.5}
# A piece stands free in paving when this much of its edge meets open
# paving; one this big, m², is a lawn whatever stands round it.
FREE, GARDEN = 0.8, 150.0
# The car's way along the middle of a walk, through a mouth or a gate:
# its width and a margin, m. Between a planter and another solid a gap
# under the first reads as one and the car passes one of the second, m.
CAR_WAY, POCKET = 2.4, (0.5, 3.0)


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


def best_rectangle(w):
    """The rectangle of cells, at least two either way, whose weights in
    `w` sum highest: its sum and its rows and columns, end exclusive."""
    rows, cols = w.shape
    best = (-np.inf, 0, 0, 0, 0)
    if rows < 2 or cols < 2:
        return best
    for r0 in range(rows - 1):
        # Each later row's sums of the columns from r0, then along them.
        sums = np.cumsum(w[r0:], axis=0)[1:]
        run = np.concatenate([np.zeros((len(sums), 1)), np.cumsum(sums, axis=1)], axis=1)
        low = np.minimum.accumulate(run, axis=1)
        gain = run[:, 2:] - low[:, :-2]
        r, c = np.unravel_index(np.argmax(gain), gain.shape)
        if gain[r, c] > best[0]:
            end = c + 2
            start = int(np.argmin(run[r, :end - 1]))
            best = (gain[r, c], r0, r0 + r + 2, start, end)
    return best


def square(planted, allowed, none, grid):
    """Each piece of planting as the few rectangles that cover it best, laid
    square to the walls or walks it meets, or else to the slabs of the
    grounds' paving, on their joints: no edge wanders, and nothing narrower
    than two slabs stands out of it. Where a rectangle meets a walk, a wall
    or an area it ends at it."""
    regions, _ = ndimage.label(allowed)
    pieces, _ = ndimage.label(planted)
    reach = metres(allowed)
    edge = allowed & (reach <= REACH)
    gz, gx = np.gradient(ndimage.gaussian_filter(reach, 2.0))
    facing = np.degrees(np.arctan2(gz, gx)) % 90
    out = np.zeros_like(planted)
    pad = int(SLAB * 2 / R)
    for k, box in enumerate(ndimage.find_objects(pieces), 1):
        box = tuple(slice(max(s.start - pad, 0), s.stop + pad) for s in box)
        piece = pieces[box] == k
        region = regions[box] == regions[box][piece][0]
        # Square to what it meets most, along at least a few meters; else
        # to the slabs, from their origin.
        bearing, origin = grid
        met = piece & edge[box]
        if met.sum() * R * R / REACH >= 6.0:
            seen = np.bincount(facing[box][met].astype(int) % 90, minlength=90)
            seen = np.convolve(np.concatenate([seen[-3:], seen, seen[:3]]), np.ones(5), "valid")[1:-1]
            peak = float(np.argmax(seen)) + 0.5
            if abs((peak - grid[0] + 45) % 90 - 45) > 1.5:
                bearing, origin = peak, (0.0, 0.0)
        b = math.radians(bearing)
        zs, xs = np.mgrid[box[0], box[1]]
        x, z = X0 + (xs + 0.5) * R - origin[0], Z0 + (zs + 0.5) * R - origin[1]
        iu = np.floor((x * math.sin(b) - z * math.cos(b)) / SLAB).astype(int)
        iv = np.floor((x * math.cos(b) + z * math.sin(b)) / SLAB).astype(int)
        iu, iv = iu - iu.min(), iv - iv.min()
        # Its planting gains and paving lost to it costs twice as much, so
        # a rectangle that pays is two thirds planted: a strip standing out
        # of it narrower than two slabs does not. Paving costs little along
        # a walk or wall the planting would run to; beyond its region the
        # rectangle is cut off anyway.
        w = np.where(piece, 1.0, np.where(region & ~planted[box], np.where(edge[box], -0.1, -2.0),
                                          np.where(region, 0.0, -0.01)))
        shape = (iv.max() + 1, iu.max() + 1)
        cells = np.zeros(shape)
        np.add.at(cells, (iv, iu), w)
        kept = np.zeros(shape, bool)
        for _ in range(12):
            gain, r0, r1, c0, c1 = best_rectangle(cells)
            if gain * R * R < SMALLEST / 3:
                break
            kept[r0:r1, c0:c1] = True
            cells[r0:r1, c0:c1] = 0.0
        out[box] |= kept[iv, iu] & region
    return out & ~none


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


def extent(picture):
    """The box the server drew a picture over, from its answer saved beside
    it: west, south, east and north."""
    e = json.load(open(picture + ".json"))["extent"]
    return e["xmin"], e["ymin"], e["xmax"], e["ymax"]


def greenness(red, nir):
    r = np.asarray(Image.open(red), dtype=float)
    n = np.asarray(Image.open(nir), dtype=float)
    assert extent(red) == extent(nir), "the bands cover different boxes"
    w_, s_, e_, n_ = extent(red)
    h, w = r.shape
    xs = X0 + (np.arange(NX) + 0.5) * R
    zs = Z0 + (np.arange(NZ) + 0.5) * R
    lon = xs / (osm.PER_DEGREE * osm.COS) + osm.ORIGIN[1]
    lat = osm.ORIGIN[0] - zs / osm.PER_DEGREE
    col = np.clip(((lon - w_) / (e_ - w_) * w).astype(int), 0, w - 1)
    row = np.clip(((n_ - lat) / (n_ - s_) * h).astype(int), 0, h - 1)
    r, n = r[np.ix_(row, col)], n[np.ix_(row, col)]
    return (n - r) / np.maximum(n + r, 1.0)


def trees():
    data = open(PLANTS).read()
    found = re.findall(r"Plant\(\w+, \[(-?[\d.]+), (-?[\d.]+)\], [\d.]+, ([\d.]+)\)", data)
    return [((float(x), float(z)), float(c)) for x, z, c in found]


def shrubs():
    """The planting's shrubs and roses: where each stands and its radius."""
    data = open(PLANTS).read()
    if "pub const SHRUBS" not in data:
        return []
    found = re.findall(r"\[(-?[\d.]+), (-?[\d.]+), ([\d.]+), [\d.]+\]",
                       data[data.index("pub const SHRUBS"):])
    return [((float(x), float(z)), float(r)) for x, z, r in found]


def mouths():
    """The malls' and drives' mouths entrances.rs lists: where each meets
    the street, the bearing of the line across it and its width."""
    text = open("entrances.rs").read()
    found = re.findall(r"at: \[(-?[\d.]+), (-?[\d.]+)\],\s*along: ([\d.]+),\s*width: ([\d.]+),", text)
    return [((float(x), float(z)), float(a), float(w)) for x, z, a, w in found]


def segment_gap(a, b, c, d):
    """The distance between the segments a-b and c-d."""
    def side(p, q, r):
        return (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])

    def to(p, a, b):
        dx, dz = b[0] - a[0], b[1] - a[1]
        t = max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / max(dx * dx + dz * dz, 1e-12)))
        return math.hypot(p[0] - a[0] - dx * t, p[1] - a[1] - dz * t)

    if side(a, b, c) * side(a, b, d) < 0 and side(c, d, a) * side(c, d, b) < 0:
        return 0.0
    return min(to(a, c, d), to(b, c, d), to(c, a, b), to(d, a, b))


def gap(polygon, other, closed=True):
    """How far the polygon is from another polygon, or a line if not
    `closed`; 0 where they meet."""
    if any(osm.inside(p, polygon) for p in other) or (closed and any(osm.inside(p, other) for p in polygon)):
        return 0.0
    ring = list(zip(polygon, polygon[1:] + polygon[:1]))
    lines = zip(other, other[1:] + other[:1]) if closed else zip(other, other[1:])
    return min(segment_gap(a, b, c, d) for c, d in lines for a, b in ring)


def raised_planters(planted, allowed, plazas, hard, solids, ways, landings, walks):
    """Raised planters round the clusters of shrubs standing on open paving
    or a mapped plaza or path (`hard`), squared to the campus's grid: none on the car's way
    along a walk, through a gate or a mouth or to a door, and none leaving
    a gap against a wall, low wall, flight of steps or another planter that
    a car could wedge in: either they read as one or the car passes. Also
    the clusters left without one, each with its planter's footprint, and
    the car's way and the landings and walks, kept clear."""
    paving = (allowed & ~planted) | plazas | hard
    clear = canvas()
    for middle, (length, width), bearing, *_ in landings + walks:
        fill(ImageDraw.Draw(clear), corners(middle, (length + 2 * CLEAR, width + 2 * CLEAR), bearing))
    clear = mask(clear) | ways
    loose =[(p, r) for p, r in shrubs() if 0 <= cell(p)[0] < NX and 0 <= cell(p)[1] < NZ
             and paving[int(cell(p)[1]), int(cell(p)[0])]]
    group = list(range(len(loose)))

    def root(i):
        while group[i] != i:
            i = group[i]
        return i

    for i, (p, r) in enumerate(loose):
        for j, (q, s) in enumerate(loose[:i]):
            if math.dist(p, q) < r + s + 1.0:
                group[root(i)] = root(j)
    grid = (math.radians(56.7), math.radians(146.7))
    planters, others, crowded, in_way, pockets = [], [], 0, 0, 0
    for g0 in sorted({root(i) for i in range(len(loose))}):
        cluster = [loose[i] for i in range(len(loose)) if root(i) == g0]
        u = [[(p[0] * math.sin(g) - p[1] * math.cos(g)) for p, _ in cluster] for g in grid]
        reach = max(r for _, r in cluster) + 0.3
        lo, hi = [min(a) - reach for a in u], [max(a) + reach for a in u]
        mid = [(lo[i] + hi[i]) / 2 for i in range(2)]
        middle = (mid[0] * math.sin(grid[0]) + mid[1] * math.sin(grid[1]),
                  -mid[0] * math.cos(grid[0]) - mid[1] * math.cos(grid[1]))
        box = (middle, (hi[0] - lo[0], hi[1] - lo[1]), 56.7)
        footprint = canvas()
        fill(ImageDraw.Draw(footprint), corners(*box))
        footprint = mask(footprint)
        # Not over a walk, a wall or a lawn.
        if (footprint & ~paving).sum() > 0.05 * footprint.sum():
            crowded += 1
            others.append((cluster, footprint))
            continue
        if (footprint & clear).any():
            in_way += 1
            others.append((cluster, footprint))
            continue
        # Against the walls drawn, the low walls and steps (a line and its
        # half width) and the planters already placed.
        ring = corners(*box)
        near = [(o, closed, half) for o, closed, half in solids + [(corners(*p), True, 0.0) for p in planters]
                if min(math.dist(q, ring[0]) for q in o) < 60.0]
        if any(POCKET[0] <= gap(ring, o, closed) - half < POCKET[1] for o, closed, half in near):
            pockets += 1
            others.append((cluster, footprint))
            continue
        planters.append(box)
    print(f"{len(loose)} shrubs on open paving: {len(planters)} raised planters; none for {crowded} clusters "
          f"over a walk, wall or lawn, {in_way} in the car's way, {pockets} that would leave a pocket",
          file=sys.stderr)
    return planters, others, clear


def shrub_beds(others, green, allowed, clear):
    """Of the clusters of shrubs on paving with no planter, those the
    imagery shows planting under are real: each in a bed flush with the
    paving, its planter's footprint clear of the walks, walls, areas and
    the car's way. The rest stood where the lidar saw something low, a
    bench or a cart: gone. The beds, and the shrubs gone."""
    beds, bare, kept = np.zeros_like(allowed), [], 0
    for cluster, footprint in others:
        under = canvas()
        for p, r in cluster:
            disk(ImageDraw.Draw(under), p, r)
        bed = opening(footprint & allowed & ~clear, NARROWEST / 2)
        if green[mask(under)].mean() < 0.5 or not bed.any():
            bare += [p for p, _ in cluster]
            continue
        kept += 1
        beds |= bed
        bare += [p for p, _ in cluster if not bed[int(cell(p)[1]), int(cell(p)[0])]]
    print(f"{len(others)} clusters of shrubs on paving with no planter: {kept} planted as the imagery shows, "
          f"in beds; {len(others) - kept} gone; {len(bare)} shrubs gone", file=sys.stderr)
    return beds, bare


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
    global X0, Z0, X1, Z1, NX, NZ, PLANTS
    args = argparse.ArgumentParser()
    args.add_argument("osm")
    args.add_argument("red")
    args.add_argument("nir")
    args.add_argument("--walls", required=True)
    args.add_argument("--doors", required=True)
    # Another precinct: its outline's way, its planting, and only its
    # landings written.
    args.add_argument("--precinct", type=int, default=osm.PRECINCT)
    args.add_argument("--plants", default=PLANTS)
    args.add_argument("--landings-only", action="store_true")
    args = args.parse_args()
    els = json.load(open(args.osm))["elements"]
    nodes = {e["id"]: osm.local(e["lat"], e["lon"]) for e in els if e["type"] == "node"}
    ways = [e for e in els if e["type"] == "way"]
    precinct = [nodes[n] for n in next(w for w in ways if w["id"] == args.precinct)["nodes"]]
    PLANTS = args.plants
    if args.precinct != osm.PRECINCT:
        # The raster round the precinct, 20 m beyond it.
        X0, Z0 = (math.floor(min(p[k] for p in precinct) / 10) * 10 - 20 for k in (0, 1))
        X1, Z1 = (math.ceil(max(p[k] for p in precinct) / 10) * 10 + 20 for k in (0, 1))
        NX, NZ = int((X1 - X0) / R), int((Z1 - Z0) / R)
    index = greenness(args.red, args.nir)
    green = index > GREEN

    grounds, mapped, buildings, crowns, lawns, plazas, ways_through, hard = (canvas() for _ in range(8))
    g, m, b, c, ln, pz, cw, hd = (ImageDraw.Draw(i) for i in
                                  (grounds, mapped, buildings, crowns, lawns, plazas, ways_through, hard))
    fill(g, precinct)
    # The walls drawn, not OpenStreetMap's outlines, which miss them by meters.
    walls = [o for outlines in json.load(open(args.walls)).values() for o in outlines]
    for o in walls:
        fill(b, o)
    # What stops the car round a planter: the walls drawn, and the low
    # walls and steps, each a line and its half width.
    solids = [(o, True, 0.0) for o in walls]
    for e in ways:
        tags, pts = e.get("tags", {}), [nodes[n] for n in e["nodes"] if n in nodes]
        if tags.get("building") or tags.get("building:part"):
            continue
        if e["nodes"][0] == e["nodes"][-1] and osm.area_kind(tags):
            fill(m, pts)
            if osm.area_kind(tags) in ("Lawn", "Bed", "Field", "Turf"):
                fill(ln, pts)
            elif osm.area_kind(tags) in ("Concrete", "Pavers", "Brick"):
                fill(pz, pts)
        kind = osm.line_kind(tags)
        if kind in ("Path", "Steps"):
            width = osm.width(tags, osm.WIDTHS.get(tags.get("highway"), 2.0))
            stroke(m, pts, width + 2 * CLEAR)
            # The car's way along a walk; a flight of steps is solid.
            if kind == "Path":
                stroke(cw, pts, max(width, CAR_WAY) + 0.5)
            else:
                solids.append((pts, False, width / 2))
        elif kind == "Wall":
            stroke(m, pts, 0.3 + 2 * CLEAR)
            solids.append((pts, False, 0.15))
    # The paving the ground draws: the paths and paved areas of the plan
    # osm.py wrote for this precinct, beside this file.
    drawn = open("osm.rs" if args.precinct == osm.PRECINCT else "south.rs").read()
    grass = canvas()
    for row in drawn.splitlines():
        m_ = re.search(r"(Line|Area) \{ (?:stroke: Stroke::(\w+), )?cover: Cover::(\w+)(?:, width: ([\d.]+))?", row)
        if not m_:
            continue
        shape = [(float(a), float(b)) for a, b in re.findall(r"\[(-?[\d.]+), (-?[\d.]+)\]", row.split("//")[0])]
        if m_.group(1) == "Line" and m_.group(2) == "Path":
            stroke(hd, shape, float(m_.group(4)))
        elif m_.group(1) == "Area" and m_.group(3) in PAVED:
            fill(hd, shape)
        elif m_.group(1) == "Area" and m_.group(3) in GRASS:
            fill(ImageDraw.Draw(grass), shape)
    # The pictures are placed right if their green falls on the mapped grass.
    placed = np.corrcoef(index.ravel(), mask(grass).ravel())[0, 1]
    print(f"greenness against the mapped grass: {placed:.3f}, at least {PLACED[args.precinct]:.2f}",
          file=sys.stderr)
    if placed < PLACED[args.precinct]:
        sys.exit("the pictures do not lie where the map does: check their saved extents")
    # Through each mouth onto the grounds, from 2 m out in the street.
    for at, along, width in mouths():
        inward = (math.sin(math.radians(along - 90)), -math.cos(math.radians(along - 90)))
        middle = (at[0] + inward[0] * 5.0, at[1] + inward[1] * 5.0)
        fill(cw, corners(middle, (14.0, max(width, CAR_WAY) + 0.5), along - 90))
    # A landing before each entrance the buildings draw, and before each
    # mapped entrance on a wall drawn that is not one of those; a concrete
    # apron before each service door.
    landings, aprons = [], []
    for x, z, facing, width, *service in json.load(open(args.doors)):
        depth = APRON if service and service[0] else LANDING
        out = (math.sin(math.radians(facing)), -math.cos(math.radians(facing)))
        middle = (x + out[0] * depth / 2, z + out[1] * depth / 2)
        (aprons if depth == APRON else landings).append(
            (middle, (width + 1.0, depth), (facing + 90) % 360, out))
    drawn, mapped_doors = len(landings) + len(aprons), 0
    for e in els:
        tags = e.get("tags", {})
        if e["type"] == "node" and tags.get("barrier") == "gate":
            disk(m, nodes[e["id"]], GATE)
            disk(cw, nodes[e["id"]], GATE)
        elif e["type"] == "node" and "entrance" in tags:
            disk(m, nodes[e["id"]], DOOR)
            if tags.get("indoor") == "door":
                continue
            found = landing((nodes[e["id"]], tags["entrance"]), walls)
            if found and not any(math.dist(found[0], other[0]) < SAME_DOOR for other in landings + aprons):
                landings.append(found)
                mapped_doors += 1
    landings, aprons = ([d for d in pieces if all(osm.inside(p, precinct) for p in corners(*d[:3]))]
                        for pieces in (landings, aprons))
    for middle, (length, depth), bearing, _ in landings + aprons:
        fill(m, corners(middle, (length + 2 * CLEAR, depth + 2 * CLEAR), bearing))
    print(f"{drawn} doors drawn and {mapped_doors} more mapped: {len(landings)} landings and "
          f"{len(aprons)} aprons before service doors on the grounds", file=sys.stderr)
    for p, crown in trees():
        disk(c, p, crown / 2)
    grounds, mapped, buildings, crowns, lawns, plazas, ways_through, hard = map(
        mask, (grounds, mapped, buildings, crowns, lawns, plazas, ways_through, hard))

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
    # The grounds' slabs are laid along the precinct's longest side from its
    # first corner (campus/ground.rs).
    longest = max(range(len(precinct)), key=lambda k: math.dist(precinct[k], precinct[k - 1]))
    (ax, az), (bx, bz) = precinct[longest - 1], precinct[longest]
    planted = square(planted, allowed, none, (math.degrees(math.atan2(bx - ax, az - bz)) % 90, precinct[0]))
    # Within reach of a walk or wall a mapped lawn's edge runs flush with
    # it too; never back into ground left bare whole.
    near = (metres(~lawns) <= REACH) & (metres(allowed | lawns) <= REACH)
    planted = (planted | near) & allowed & ~none
    # Where planting meets a mapped lawn it runs half a meter under it, so
    # no seam opens between them when their edges are simplified.
    planted |= lawns & (metres(lawns) <= 0.5) & (metres(~planted) <= 0.6)
    beds = planted & (metres(~buildings) <= WALL) & ~lawned
    beds = opening(beds, NARROWEST / 2)
    before, n = ndimage.label(traced)
    kept = np.unique(before[planted & traced])
    snapped = np.unique(before[ndimage.binary_dilation(planted & ~traced) & traced])
    print(f"{n} pieces traced, {n - len(kept[kept > 0])} dropped, "
          f"{len(snapped[snapped > 0])} squared to an edge", file=sys.stderr)

    # Under the benches, tables, racks and bins the map places the ground
    # is paving, never planting.
    under = canvas()
    for e in els:
        tags = e.get("tags", {})
        thing = next((t for (k, v), t in osm.POINTS.items() if tags.get(k) == v), None)
        if e["type"] == "node" and thing in UNDER:
            # A pad squared to the campus's grid.
            fill(ImageDraw.Draw(under), corners(nodes[e["id"]], (2 * UNDER[thing],) * 2, 56.7))
    planted &= ~mask(under)
    # A piece of planting standing free in open paving is, seen from the
    # air, more often a crown or a shrub over the paving than a rug of
    # grass: it is paving, its trees in wells. A lawn a garden's size stays.
    pieces, n = ndimage.label(planted)
    idx = np.arange(1, n + 1)
    rim = planted & ndimage.binary_dilation(~planted)
    free = ndimage.sum(rim & ndimage.binary_dilation(allowed & ~planted), pieces, idx) \
        >= FREE * np.maximum(ndimage.sum(rim, pieces, idx), 1)
    free &= ndimage.sum(planted, pieces, idx) * R * R < GARDEN
    planted &= ~np.concatenate([[False], free])[pieces]
    beds &= planted
    print(f"{int(free.sum())} pieces standing free in paving paved over", file=sys.stderr)

    # Before a landing with planting before it, a walk of its pavers as
    # wide as its doors runs to the nearest paving, if near: straight out,
    # or out and then once along the wall, whichever is shorter, beside a
    # tree on its line rather than into its well.
    paved = grounds & ~buildings & ~planted & ~lawns
    farthest = WALK
    if args.landings_only:
        # The map's own ground cover stands here: whatever is not mapped
        # paving is planting, as the imagery may read dry grass as bare.
        paved, farthest = hard & ~buildings, MAPPED_WALK
    walks, far, treed, trunks = [], [], [], trees()
    # A service door's apron is walked straight out, in concrete as wide as
    # itself, to the first mapped paving or drive within MAPPED_WALK m,
    # wherever planted ground lies between.
    service_walks, unreached, corridors = [], [], []
    for (middle, (length, depth), bearing, out), service in \
            [(d, False) for d in landings] + [(d, True) for d in aprons]:
        along = (math.sin(math.radians(bearing)), -math.cos(math.radians(bearing)))
        width = length if service else length - 1.0
        edge = (middle[0] + out[0] * depth / 2, middle[1] + out[1] * depth / 2)

        def at(p, way, s):
            return (p[0] + way[0] * s, p[1] + way[1] * s)

        def across(p, way, of=None):
            """How much of the doors' width at `p`, square to `way`, is
            paving (or `of`), and whether a wall stands there."""
            of = paved if of is None else of
            cells = [cell((p[0] - way[1] * t, p[1] + way[0] * t)) for t in np.linspace(-width / 2, width / 2, 5)]
            cells = [(int(cz), int(cx)) for cx, cz in cells if 0 <= cx < NX and 0 <= cz < NZ]
            return (np.mean([of[i] for i in cells]) if cells else 0.0), any(buildings[i] for i in cells)

        if service:
            crossed, reach = False, None
            for s in np.arange(0.25, MAPPED_WALK, 0.25):
                share, wall = across(at(edge, out, s), out)
                if wall:
                    break
                crossed |= share < 0.99
                if across(at(edge, out, s), out, hard)[0] >= 0.99:
                    reach = s
                    break
            if reach is not None:
                # Kept clear of the planters and beds laid round shrubs.
                corridors.append((at(edge, out, reach / 2), (reach, width),
                                  math.degrees(math.atan2(out[0], -out[1])) % 360))
            if crossed and reach is None:
                unreached.append(middle)
            elif crossed:
                walk = (at(edge, out, reach / 2), (reach, width), math.degrees(math.atan2(out[0], -out[1])) % 360)
                service_walks.append(walk)
                cleared = canvas()
                fill(ImageDraw.Draw(cleared), corners(walk[0], (reach, width + 2 * CLEAR), walk[2]))
                planted &= ~mask(cleared)
                beds &= ~mask(cleared)
            continue

        def run(p, way, past):
            """How far from `p` along `way`, beyond `past`, paving lies
            across the doors' width, before any wall and within `farthest` m."""
            for s in np.arange(0.25, farthest, 0.25):
                share, wall = across(at(p, way, s), way)
                if wall:
                    return None
                if s > past and share >= 0.75:
                    return s
            return None

        def leg(start, way, long, shift=0.0):
            """A piece of walk `long` m from `start` along `way`, `shift` m
            to its side, if no trunk's well would lie on it."""
            side = (-way[1], way[0])
            mid = at(at(start, way, long / 2), side, shift)
            for (x, z), _ in trunks:
                u = (x - mid[0]) * way[0] + (z - mid[1]) * way[1]
                v = (x - mid[0]) * side[0] + (z - mid[1]) * side[1]
                if abs(u) < long / 2 + WELL_HALF and abs(v) < width / 2 + WELL_HALF:
                    return None
            return mid, (long, width), math.degrees(math.atan2(way[0], -way[1])) % 360

        # A landing whose edge meets paving, past the margin cleared round
        # it, is reached by it; else planting within a few meters straight
        # out, before any wall.
        if across(at(edge, out, CLEAR + 0.25), out)[0] >= 0.75:
            continue
        start = next((s for s in np.arange(0.25, 3.0, 0.25)
                      if across(at(edge, out, s), out)[1] or across(at(edge, out, s), out)[0] < 0.25), None)
        if start is None or across(at(edge, out, start), out)[1]:
            continue
        found, ways = False, []
        reach = run(edge, out, start)
        if reach is not None:
            found = True
            piece = leg(edge, out, reach + 0.3) or leg(edge, out, reach + 0.3, width) \
                or leg(edge, out, reach + 0.3, -width)
            if piece:
                ways.append((reach, [piece]))
        # Out a little, clear of the landing, then along the wall.
        for turn in np.arange(width, TURN + 0.01, 0.5):
            if any(across(at(edge, out, s), out)[1] for s in np.arange(0.25, turn + 0.01, 0.25)):
                break
            corner = at(edge, out, turn - width / 2)
            for way in (along, (-along[0], -along[1])):
                reach = run(corner, way, width / 2)
                if reach is None:
                    continue
                found = True
                first = leg(edge, out, turn)
                second = leg(at(corner, way, -width / 2), way, reach + 0.3 + width / 2)
                if first and second:
                    ways.append((turn + reach, [first, second]))
        if not ways:
            (treed if found else far).append(middle)
            continue
        for walk in min(ways, key=lambda w: w[0])[1]:
            walks.append(walk)
            cleared = canvas()
            fill(ImageDraw.Draw(cleared), corners(walk[0], (walk[1][0], width + 2 * CLEAR), walk[2]))
            planted &= ~mask(cleared)
            beds &= ~mask(cleared)
    planters, others, clear = raised_planters(planted, allowed, plazas, hard & ~lawns, solids, ways_through, landings + aprons,
                                              walks + service_walks + corridors)
    shrubbery, bare = shrub_beds(others, green, allowed, clear)
    beds |= shrubbery
    print(f"{len(walks)} pieces of walk laid out to landings; no way to paving within {farthest:.0f} m of "
          + ", ".join(f"{x:.0f},{z:.0f}" for x, z in far) + "; trees in the way of "
          + ", ".join(f"{x:.0f},{z:.0f}" for x, z in treed), file=sys.stderr)
    print(f"{len(service_walks)} service doors walked out through planting; none to paving within "
          f"{MAPPED_WALK:.0f} m of " + ", ".join(f"{x:.0f},{z:.0f}" for x, z in unreached), file=sys.stderr)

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
    rects = lambda pieces: ", ".join(f"([{x:.1f}, {z:.1f}], [{l:.1f}, {d:.1f}], {b:.1f})"
                                     for (x, z), (l, d), b in pieces)
    pieces = [d[:3] for d in landings]
    concrete = ("/// The aprons of plain concrete before the service doors, as the\n"
                "/// landings, each its length along its wall.\n"
                f"pub const APRONS: &[([f32; 2], [f32; 2], f32)] = &[{rects([d[:3] for d in aprons])}];\n\n"
                "/// The walks of plain concrete straight out from service doors'\n"
                "/// aprons" + (", and from doors,\n/// " if args.landings_only else "\n/// ")
                + "to the paving, as the landings, each its length along the walk.\n"
                f"pub const WALKS: &[([f32; 2], [f32; 2], f32)] = &["
                f"{rects(service_walks + (walks if args.landings_only else []))}];\n")
    if args.landings_only:
        out.write(
            f"//! The landings before the doors of the buildings on the grounds within\n"
            f"//! way {args.precinct}, squared to their walls, and the walks out to\n"
            "//! the paving OpenStreetMap maps (© OpenStreetMap contributors, ODbL)\n"
            "//! from those that face ground it does not pave. Generated by\n"
            "//! `planted.py --landings-only`; do not edit by hand. Its header says\n"
            "//! how to regenerate it.\n\n"
            "/// Each landing's middle, its length and width, and the bearing of\n"
            "/// its length, m and degrees clockwise from north.\n"
            f"pub const LANDINGS: &[([f32; 2], [f32; 2], f32)] = &[{rects(pieces)}];\n\n"
            + concrete)
        return
    landed = f"pub const LANDINGS: &[([f32; 2], [f32; 2], f32)] = &[{rects(pieces + walks)}];\n"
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
        + landed + "\n"
        + concrete + "\n"
        "/// Raised planters round the shrubs that stand free in the paving:\n"
        "/// each one's middle, its length and width, and the bearing of its\n"
        "/// length.\n"
        "pub const PLANTERS: &[([f32; 2], [f32; 2], f32)] = &["
        + ", ".join(f"([{x:.1f}, {z:.1f}], [{l:.1f}, {w:.1f}], {b:.1f})" for (x, z), (l, w), b in planters)
        + "];\n\n"
        "/// The shrubs the lidar found standing on paving where the imagery\n"
        "/// shows no planting, or where no bed fits: not planted.\n"
        "pub const BARE_SHRUBS: &[[f32; 2]] = &["
        + ", ".join(f"[{x:.1f}, {z:.1f}]" for x, z in bare)
        + "];\n"
    )
    for name, areas in layers.items():
        out.write(f"\nconst {name}: &[Area] = &[\n")
        for cover, r in areas:
            out.write(f"    Area {{ cover: Cover::{cover}, name: \"\", outline: {osm.rust(r)} }},\n")
        out.write("];\n")


if __name__ == "__main__":
    main()
