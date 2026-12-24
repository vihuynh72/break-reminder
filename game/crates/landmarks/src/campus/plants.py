#!/usr/bin/env python3
"""Writes the plants of one precinct of the university's grounds, every tree
on it, from lidar and aerial imagery: the main campus into plants/data.rs,
the South Campus into plants/south.rs, Plaza de San José into
plaza/trees.rs.

    python3 plants.py <cache folder> [saved osm.json] --walls walls.json > plants/data.rs
    python3 plants.py <cache folder> --walls walls.json --precinct 301341390 \
        --box 37.3140,-121.8745,37.3260,-121.8600 > plants/south.rs
    python3 plants.py <cache folder> --walls walls.json --precinct 25774716 \
        --box 37.3300,-121.8915,37.3335,-121.8875 > plaza/trees.rs

walls.json is what the game tests trees against, written from the map by
`PITSTOP_PACK=<pack> PITSTOP_WALLS=walls.json cargo test -p pitstop-landmarks
write_the_walls -- --ignored`.

Needs numpy, scipy, Pillow and laspy with LAZ support (pip install numpy
scipy pillow "laspy[lazrs]"). The downloads, about 200 MB, are kept in the
cache folder, so a second run reads them from there.

Sources:
- USGS 3D Elevation Program lidar, project CA_SantaClaraCounty_2020 (public
  domain), from its Entwine point tiles on AWS: where each tree stands, its
  height and its crown.
- USDA NAIP imagery of May 2022 through the USGS National Map (public
  domain): its near-infrared band tells leaves from paving, so trees taken
  out since the lidar was flown are left out.
- OpenStreetMap (ODbL): the precinct's outline and today's buildings;
  trees under a building put up since, and on a field, court or stadium,
  are left out.
- City of San José street tree inventory: trees it records are drawn by the
  map already and are left out here.
- The walls the game draws: a map building's outline, or a landmark's own
  walls where it stands in for one. A tree inside one, or within reach of
  its wall, the game leaves out (`world::trees::plants`), so it is left out
  here too.

How: the returns give the ground and the top of the vegetation every half
meter. Tree tops are the highest points within a reach that grows with
height; each crown is the ground the top's watershed covers. A tree's kind
comes from where its returns lie: a palm holds them all in a short head on
a bare trunk, a clumping fan palm the same under 7.5 m, an Italian cypress
in a narrow column, a conifer in a cone. Where photographs settle a kind the
returns cannot, KNOWN says so.
"""

import argparse
import json
import math
import os
import sys
import urllib.parse
import urllib.request

import laspy
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode = True  # no cache folder beside the sources
import osm  # noqa: E402  the plan's projection, outline and Overpass query

UA = {"User-Agent": "map-data-client/1.0"}
EPT = "https://s3-us-west-2.amazonaws.com/usgs-lidar-public/CA_SantaClaraCounty_2020/"
NAIP = "https://imagery.nationalmap.gov/arcgis/rest/services/USGSNAIPPlus/ImageServer/exportImage"
CITY = "https://geo.sanjoseca.gov/server/rest/services/OPN/OPN_OpenDataService/MapServer/510/query"
R = 6378137.0  # the web Mercator sphere the lidar and imagery come in
CELL = 0.5

# Kinds the returns cannot tell apart, settled by photographs on Wikimedia
# Commons: within a polygon in world meters, trees of these kinds with a
# crown at least this wide are of that kind, or no tree at all.
KNOWN = [
    # Two rows of Mexican fan palms along Campus Village's north-west face
    # ("Avenue of Green (2535821980).jpg").
    ([(999.4, -44.8), (1086.6, -82.8), (1078.6, -101.2), (991.4, -63.2)], ("DatePalm",), 0.0, "FanPalm"),
    # Canary Island date palms round the fountain on Paseo de San Carlos
    # ("Fountain (San José State University) - DSC03933.JPG").
    ([(806, 37), (826, 37), (826, 56), (806, 56)], ("Broadleaf",), 6.0, "DatePalm"),
    # The two tall date palms either side of the brick walk to Tower Hall's
    # Morris Dailey door ("San José State University 1 2017-08-28.jpg").
    ([(543, -9), (551, -9), (551, 0), (543, 0)], ("Broadleaf",), 6.0, "DatePalm"),
    ([(550, 3), (559, 3), (559, 12), (550, 12)], ("Broadleaf",), 6.0, "DatePalm"),
    # The big layered cedar on the lawn north-west of Tower Hall
    # ("USA-San Jose State University-Tower Hall-1.jpg").
    ([(557, -57), (567, -57), (567, -47), (557, -47)], ("Broadleaf",), 10.0, "Conifer"),
    # Weeping California pepper trees: over the Student Union's terrace by
    # the César Chávez arch ("Arch (50017847777).jpg"), before Washington
    # Square Hall's door ("Washington Square Hall 1 2016-08-30.jpg"), and
    # along the lawn across from Campus Village's fan palms ("Avenue of
    # Green (2535821980).jpg", "San José State University - DSC03954.JPG").
    ([(750, -109), (775, -109), (775, -95), (750, -95)], ("Broadleaf",), 2.5, "Pepper"),
    ([(480, 101), (493, 101), (493, 113), (480, 113)], ("Broadleaf",), 6.0, "Pepper"),
    ([(992.2, -61.3), (1079.3, -99.3), (1074.5, -110.3), (987.4, -72.3)], ("Broadleaf",), 2.5, "Pepper"),
    # The Italian cypress against Tower Hall's south wall stands clear, with
    # no broad crown before it ("Tower Hall and MDA.jpeg"): the second top
    # the returns give it is no tree.
    ([(607.5, -3.2), (610, -3.2), (610, -1.2), (607.5, -1.2)], ("Broadleaf",), 0.0, None),
]
ANY = ("Broadleaf", "Conifer", "FanPalm", "DatePalm")


def spot(x, z):
    """A square round the one tree found at (x, z)."""
    return [(x - 0.6, z - 0.6), (x + 0.6, z - 0.6), (x + 0.6, z + 0.6), (x - 0.6, z + 0.6)]


# Plaza de San José. Its tall palms stand over the oaks: feather palms in
# the imagery and in photographs down its middle walk ("Plaza de Cesar
# Chavez Fountain", "San Jose - Plaza de Cesar Chavez" on Flickr), heads of
# returns with none under them down to the oaks.
KNOWN += [(spot(*at), ANY, 0.0, "DatePalm") for at in [
    (4.7, 274.4), (71.7, 388.1), (81.2, 382.1), (99.4, 387.5)]]
# There too: over 22 m tall, leafy all the way up and closing to 2.4 m or
# less from the trunk in the top 5 m, as the plaza's one found conifer.
KNOWN += [(spot(*at), ANY, 0.0, "Conifer") for at in [
    (-24.4, 236.7), (-4.8, 224.6), (117.9, 409.0), (121.2, 423.4)]]
# There too: the crown of a tree the map draws a few meters off; a second
# top of the tree beside it; and those standing where the map's streets run.
KNOWN += [(spot(*at), ANY, 0.0, None) for at in [
    (-34.4, 220.8), (-14.2, 207.3), (44.9, 380.0), (65.3, 326.5), (98.8, 374.1),
    (-18.4, 247.0), (-14.8, 281.6), (28.4, 256.3), (38.6, 351.8), (46.7, 326.7), (47.4, 375.6), (49.9, 389.7),
    (89.9, 413.2), (120.9, 433.7), (128.9, 439.2), (130.6, 440.2), (134.1, 439.6)]]
# The bed of white roses along Tower Hall's front to the lawn, from the
# tower to the auditorium's door ("USA-San Jose State University-Tower
# Hall-1.jpg"): shrubs in it are roses.
ROSES = [(566.4, -36.0), (597.0, -0.4), (592.4, 3.5), (561.8, -32.1)]


def get(url, data=None):
    with urllib.request.urlopen(urllib.request.Request(url, data, UA), timeout=300) as answer:
        return answer.read()


def cached(cache, name, fetch):
    path = os.path.join(cache, name)
    if not os.path.exists(path):
        data = fetch()
        with open(path + ".part", "wb") as f:
            f.write(data)
        os.rename(path + ".part", path)
    return path


def mercator(lat, lon):
    return np.radians(lon) * R, np.log(np.tan(np.pi / 4 + np.radians(lat) / 2)) * R


def unlocal(x, z):
    """World meters to latitude and longitude, as osm.local inverted."""
    return osm.ORIGIN[0] - z / osm.PER_DEGREE, osm.ORIGIN[1] + x / (osm.PER_DEGREE * osm.COS)


def lidar(cache, box):
    """Every return over the box: world x, z, height and class."""
    b = json.load(open(cached(cache, "ept.json", lambda: get(EPT + "ept.json"))))["bounds"]
    lo = mercator(*unlocal(box[0], box[3]))
    hi = mercator(*unlocal(box[2], box[1]))
    counts = {}

    def hierarchy(key):
        path = cached(cache, f"h-{key}.json", lambda: get(EPT + f"ept-hierarchy/{key}.json"))
        counts.update(json.load(open(path)))

    hierarchy("0-0-0-0")
    keys, todo = [], [(0, 0, 0, 0)]
    while todo:
        d, x, y, z = todo.pop()
        key = f"{d}-{x}-{y}-{z}"
        if key not in counts:
            continue
        if counts[key] == -1:
            hierarchy(key)
        size = (b[3] - b[0]) / 2**d
        x0, y0 = b[0] + x * size, b[1] + y * size
        if x0 > hi[0] or x0 + size < lo[0] or y0 > hi[1] or y0 + size < lo[1]:
            continue
        keys.append(key)
        todo += [(d + 1, 2 * x + i, 2 * y + j, 2 * z + k) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    cols = [[], [], [], []]
    for key in keys:
        las = laspy.read(cached(cache, f"{key}.laz", lambda: get(EPT + f"ept-data/{key}.laz")))
        lon = np.degrees(np.asarray(las.x) / R)
        lat = np.degrees(2 * np.arctan(np.exp(np.asarray(las.y) / R)) - np.pi / 2)
        x, z = osm.local(lat, lon)
        for c, v in zip(cols, (x, z, np.asarray(las.z), np.asarray(las.classification))):
            c.append(v)
    return [np.concatenate(c) for c in cols]


def ndvi(cache, box, shape, name):
    """The 2022 imagery's vegetation index on the raster's cells, and where
    it is green rather than blue: blue fabric, such as a café umbrella,
    shines in the near-infrared as leaves do."""
    lo = mercator(*unlocal(box[0], box[3]))
    hi = mercator(*unlocal(box[2], box[1]))
    size = (int((box[2] - box[0]) / 0.5), int((box[3] - box[1]) / 0.5))
    query = urllib.parse.urlencode({
        "bbox": f"{lo[0]},{lo[1]},{hi[0]},{hi[1]}", "bboxSR": 3857, "imageSR": 3857,
        "size": f"{size[0]},{size[1]}", "format": "tiff", "pixelType": "U8",
        "bandIds": "0,1,2,3", "interpolation": "RSP_BilinearInterpolation", "f": "image",
    })
    img = np.array(Image.open(cached(cache, f"naip{name}.tif", lambda: get(f"{NAIP}?{query}")))).astype(float)
    nz, nx = shape
    xs = box[0] + (np.arange(nx) + 0.5) * CELL
    zs = box[1] + (np.arange(nz) + 0.5) * CELL
    mx, _ = mercator(0.0, unlocal(xs, 0.0)[1])
    _, my = mercator(unlocal(0.0, zs)[0], 0.0)
    i = np.clip(((mx - lo[0]) / (hi[0] - lo[0]) * img.shape[1]).astype(int), 0, img.shape[1] - 1)
    j = np.clip(((hi[1] - my) / (hi[1] - lo[1]) * img.shape[0]).astype(int), 0, img.shape[0] - 1)
    px = img[j[:, None], i[None, :]]
    return (px[..., 3] - px[..., 0]) / (px[..., 3] + px[..., 0] + 1e-6), px[..., 2] < px[..., 1] + 12


def city_trees(cache, box, name):
    (s, w), (n, e) = unlocal(box[0], box[3]), unlocal(box[2], box[1])
    query = urllib.parse.urlencode({
        "where": "1=1", "geometry": f"{w},{s},{e},{n}", "geometryType": "esriGeometryEnvelope",
        "inSR": 4326, "outSR": 4326, "outFields": "NAMESCIENTIFIC,VACANTSITE", "f": "json",
    })
    data = json.load(open(cached(cache, f"city-trees{name}.json", lambda: get(f"{CITY}?{query}"))))
    keep = []
    for f in data["features"]:
        a, g = f["attributes"], f.get("geometry")
        name = a.get("NAMESCIENTIFIC") or ""
        if g and (a.get("VACANTSITE") or "").lower() != "yes" and not name.startswith(("Stump", "Vacant")):
            keep.append(osm.local(g["y"], g["x"]))
    return np.array(keep)


class Walls:
    """The walls the game tests each tile's trees against: it leaves out a
    tree inside one or within half a meter of its wall
    (`world::trees::plants`)."""

    CLEAR = 0.5
    TILE = 512.0

    def __init__(self, path):
        self.tiles = {}
        for key, outlines in json.load(open(path)).items():
            self.tiles[tuple(int(v) for v in key.split(","))] = [
                (o, min(p[0] for p in o), min(p[1] for p in o), max(p[0] for p in o), max(p[1] for p in o))
                for o in outlines]

    def need(self, p):
        """How far `p` must move to stand clear of its tile's walls by a
        little more than the game asks, and which way, from the nearest."""
        tile = (math.floor(p[0] / self.TILE), math.floor(p[1] / self.TILE))
        clear = self.CLEAR + 0.1
        worst, away = 0.0, (0.0, 0.0)
        for o, x0, z0, x1, z1 in self.tiles[tile]:
            if not (x0 - clear <= p[0] <= x1 + clear and z0 - clear <= p[1] <= z1 + clear):
                continue
            # The nearest point of this wall, and the way from it to `p`.
            d, (ox, oz) = min(
                (math.hypot(p[0] - ax - (bx - ax) * t, p[1] - az - (bz - az) * t),
                 (p[0] - ax - (bx - ax) * t, p[1] - az - (bz - az) * t))
                for (ax, az), (bx, bz) in zip(o, o[1:] + o[:1])
                for t in [max(0.0, min(1.0, ((p[0] - ax) * (bx - ax) + (p[1] - az) * (bz - az))
                                       / max((bx - ax) ** 2 + (bz - az) ** 2, 1e-9)))])
            inside = osm.inside(p, o)
            need = d + clear if inside else clear - d
            if need > worst and d > 1e-6:
                worst = need
                away = (-ox / d, -oz / d) if inside else (ox / d, oz / d)
        return worst, away

    def place(self, p, reach):
        """`p` moved within `reach` to stand clear of the walls by enough
        that it still does once the data rounds it to a tenth, or None."""
        q = p
        for _ in range(4):
            if self.need((round(q[0], 1), round(q[1], 1)))[0] <= 0.09:
                return q
            need, (ux, uz) = self.need(q)
            q = (q[0] + ux * need, q[1] + uz * need)
            if math.hypot(q[0] - p[0], q[1] - p[1]) > reach:
                return None
        return None


def rasterize(polygons, box, shape):
    img = Image.new("L", (shape[1], shape[0]), 0)
    draw = ImageDraw.Draw(img)
    for poly in polygons:
        draw.polygon([((x - box[0]) / CELL, (z - box[1]) / CELL) for x, z in poly], fill=255)
    return np.array(img) > 0


def rasterize_lines(lines, box, shape):
    img = Image.new("L", (shape[1], shape[0]), 0)
    draw = ImageDraw.Draw(img)
    for line in lines:
        draw.line([((x - box[0]) / CELL, (z - box[1]) / CELL) for x, z in line], fill=255)
    return np.array(img) > 0


def ground_and_canopy(x, z, h, cls, box, shape):
    """The ground's height on each cell, and the vegetation's over it."""
    nz, nx = shape
    i, j = ((x - box[0]) / CELL).astype(int), ((z - box[1]) / CELL).astype(int)
    ok = (i >= 0) & (i < nx) & (j >= 0) & (j < nz)
    # The ground from its returns, 2 m cells, strays and holes filled in.
    G = 4
    g = ok & (cls == 2)
    s, n = np.zeros((nz // G + 1, nx // G + 1)), np.zeros((nz // G + 1, nx // G + 1))
    np.add.at(s, (j[g] // G, i[g] // G), h[g])
    np.add.at(n, (j[g] // G, i[g] // G), 1)
    mean = np.where(n > 0, s / np.maximum(n, 1), np.nan)
    known = n > 0
    known &= np.abs(mean - ndimage.median_filter(np.where(known, mean, np.nanmedian(mean)), 9)) < 2.0
    filled, w = np.where(known, mean, 0.0), known.astype(float)
    while not w.all():
        fs, fw = ndimage.uniform_filter(filled * w, 3), ndimage.uniform_filter(w, 3)
        grow = (w == 0) & (fw > 0.05)
        filled[grow], w[grow] = fs[grow] / fw[grow], 1
    ground = ndimage.zoom(filled, G, order=1)[:nz, :nx]
    veg = ok & np.isin(cls, (3, 4, 5))
    top = np.full(shape, -np.inf)
    np.maximum.at(top, (j[veg], i[veg]), h[veg])
    canopy = np.clip(np.where(np.isfinite(top), top - ground, 0.0), 0, 60)
    # Shrubs are often left unclassified rather than marked vegetation.
    low = ok & np.isin(cls, (1, 3, 4, 5))
    top = np.full(shape, -np.inf)
    np.maximum.at(top, (j[low], i[low]), h[low])
    above = np.clip(np.where(np.isfinite(top), top - ground, 0.0), 0, 60)
    # Where returns come back from knee height too: leafy all the way
    # down, as a shrub is and a café umbrella over its pole is not.
    over = h[low] - ground[j[low], i[low]]
    knee = (over > 0.25) & (over < 1.2)
    leafy = np.zeros(shape, bool)
    leafy[j[low][knee], i[low][knee]] = True
    above[~ndimage.binary_dilation(leafy)] = 0.0
    return ground, canopy, above, veg


def shrubs(canopy, above, green, keep, box):
    """Mounds [x, z, radius, height] over the cells 0.4 to 3 m high that no
    tree stands over and that were green in 2022, one for each 1.5 m square
    that is mostly shrub."""
    height = ndimage.median_filter(above, 3)
    low = (height >= 0.4) & (height < 3.0) & (ndimage.gaussian_filter(canopy, 1.0) < 3.0)
    low = ndimage.binary_opening(low & (green > 0.18) & keep)
    mounds = []
    for j in range(0, low.shape[0] - 2, 3):
        for i in range(0, low.shape[1] - 2, 3):
            block = low[j:j + 3, i:i + 3]
            if block.sum() >= 4:
                bj, bi = np.nonzero(block)
                x = box[0] + (i + bi.mean() + 0.5) * CELL
                z = box[1] + (j + bj.mean() + 0.5) * CELL
                # The block's typical height rather than its tallest twig;
                # anything over 2 m there is a small tree's edge.
                tall = float(np.percentile(height[j:j + 3, i:i + 3][block], 75))
                mounds.append((x, z, 0.5 + 0.06 * block.sum(), min(max(tall, 0.4), 2.0)))
    return mounds


def trees(canopy, ground, x, z, h, veg, box):
    """Each tree's top, crown middle, height, crown width and the heights of
    its returns over the ground."""
    sm = ndimage.gaussian_filter(canopy, 1.0)
    tops = np.zeros(sm.shape, bool)
    reach = np.clip(np.round((1.0 + 0.1 * sm) / CELL), 2, 8).astype(int)
    for r in range(2, 9):
        disc = np.hypot(*np.mgrid[-r:r + 1, -r:r + 1]) <= r + 0.01
        tops |= (reach == r) & (sm >= ndimage.maximum_filter(sm, footprint=disc)) & (sm >= 3.0)
    lab, n = ndimage.label(tops)
    middles = ndimage.center_of_mass(tops, lab, range(1, n + 1))
    markers = np.zeros(sm.shape, np.int32)
    for k, (cj, ci) in enumerate(middles):
        markers[int(round(cj)), int(round(ci))] = k + 1
    markers[sm < 1.5] = -1
    crowns = ndimage.watershed_ift((65535 - np.clip(sm * 1000, 0, 65535)).astype(np.uint16), markers)
    crowns[sm < 1.5] = 0
    labels = np.arange(1, n + 1)
    areas = ndimage.sum(np.ones(sm.shape), crowns, labels) * CELL * CELL
    cz, cx = np.array(ndimage.center_of_mass(sm, crowns, labels)).T
    peak = ndimage.maximum_filter(canopy, 3)
    # Returns over 2 m, sorted by crown.
    i, j = ((x - box[0]) / CELL).astype(int), ((z - box[1]) / CELL).astype(int)
    over = h - ground[j.clip(0, sm.shape[0] - 1), i.clip(0, sm.shape[1] - 1)]
    pick = veg & (over > 2.0)
    which = crowns[j[pick], i[pick]]
    order = np.argsort(which)
    which, over = which[order], over[pick][order]
    px, pz = x[pick][order], z[pick][order]
    starts = np.searchsorted(which, np.arange(n + 2))
    # Each crown's cells, sorted by crown, for how far it spreads.
    cj, ci = np.nonzero(crowns > 0)
    order = np.argsort(crowns[cj, ci])
    cj, ci = cj[order], ci[order]
    cells = np.searchsorted(crowns[cj, ci], np.arange(n + 2))
    for k in range(n):
        tj, ti = middles[k]
        top = (box[0] + (ti + 0.5) * CELL, box[1] + (tj + 0.5) * CELL)
        span = slice(starts[k + 1], starts[k + 2])
        own = slice(cells[k + 1], cells[k + 2])
        out = np.hypot(cj[own] - cz[k], ci[own] - cx[k]) * CELL + CELL / 2
        yield {
            "top": top,
            "middle": (box[0] + (cx[k] + 0.5) * CELL, box[1] + (cz[k] + 0.5) * CELL),
            "height": float(peak[int(round(tj)), int(round(ti))]),
            "crown": 2 * math.sqrt(areas[k] / math.pi),
            # Across its widest, as crowns are measured: neighbors' crowns
            # interlock, so each reaches past a circle of its own area.
            "spread": 2 * float(np.percentile(out, 90)) if len(out) else 0.0,
            "returns": over[span],
            "reach": np.hypot(px[span] - top[0], pz[span] - top[1]),
            "label": k + 1,
        }


def kind(t):
    h, d, hs, rs = t["height"], t["crown"], t["returns"], t["reach"]
    if len(hs) < 10:
        return "Broadleaf"
    depth = (h - np.percentile(hs, 10)) / h
    # A head on a bare trunk, no wider than a palm's fronds reach.
    if h >= 4 and depth < 0.3 and d < 9.5:
        if h < 7.5:
            return "Clump"
        return "FanPalm" if h >= 20 or d < 4.5 else "DatePalm"
    u = hs / h
    share = [((u >= a) & (u < a + 0.25)).mean() for a in (0.0, 0.25, 0.5, 0.75)]
    wide = [np.percentile(rs[(u >= a) & (u < a + 0.25)], 90) if ((u >= a) & (u < a + 0.25)).sum() > 3 else 0.0
            for a in (0.25, 0.5, 0.75)]
    # A column leafy most of the way down and narrow all the way up, and
    # not top-heavy: a narrow piece of a London plane's crown holds well over
    # a third of its returns in its top quarter.
    if h >= 8 and d <= 3.2 and d < 0.3 * h and share[0] + share[1] >= 0.2 and share[3] < 0.4 and max(wide) < 2.0:
        return "Cypress"
    # A cone: widest low and closing to its tip, holding under a fifth of its
    # returns in its top quarter unless it is leafy nearly to the ground. A
    # row of London planes with interlocking crowns reads as cones otherwise;
    # the ones the city records hold more than that up there.
    cone = wide[0] >= 1.3 * max(wide[2], 0.5) and wide[0] >= wide[1] >= 0.95 * wide[2]
    tip = share[3] < 0.2 or depth >= 0.7
    if h >= 10 and d < 0.9 * h and share[1] >= 0.12 and share[3] < 0.4 and cone and tip:
        return "Conifer"
    return "Broadleaf"


class Ways:
    """The plan's paths, and the gates' passages, that no trunk may stand in."""

    # How far a trunk keeps from a path's edge, m; and a gate's passage:
    # half its width and how far it runs either side of the gate, or for a
    # gate mapped at one point, how near it none stands.
    MARGIN = 0.5
    PASSAGE = (3.0, 10.0)
    GATE = 7.0

    def __init__(self, data, nodes):
        self.segments = []
        for w in (e for e in data["elements"] if e["type"] == "way"):
            tags = w.get("tags", {})
            if osm.line_kind(tags) == "Path":
                half = osm.width(tags, osm.WIDTHS.get(tags.get("highway"), 0.0)) / 2
                pts = [nodes[n] for n in w["nodes"] if n in nodes]
                self.segments += [(a, b, half) for a, b in zip(pts, pts[1:])]
        # A gate's entrances in OpenStreetMap: at its middle, or at either
        # end of its line.
        named = {}
        for e in data["elements"]:
            tags = e.get("tags", {})
            if e["type"] == "node" and "entrance" in tags and "Gate" in tags.get("name", ""):
                named.setdefault(tags["name"], []).append(nodes[e["id"]])
        self.gates = list(named.values())

    def in_gate(self, p):
        for ends in self.gates:
            if len(ends) == 1:
                if math.hypot(p[0] - ends[0][0], p[1] - ends[0][1]) < self.GATE:
                    return True
                continue
            (ax, az), (bx, bz) = ends[:2]
            cx, cz, length = (ax + bx) / 2, (az + bz) / 2, math.hypot(bx - ax, bz - az)
            ux, uz = (bx - ax) / length, (bz - az) / length
            s = (p[0] - cx) * ux + (p[1] - cz) * uz
            t = -(p[0] - cx) * uz + (p[1] - cz) * ux
            if abs(s) < self.PASSAGE[0] and abs(t) < self.PASSAGE[1]:
                return True
        return False

    def clear(self, p):
        """How far `p` must move to stand clear of every path, and which way."""
        worst, away = 0.0, (0.0, 0.0)
        for (ax, az), (bx, bz), half in self.segments:
            dx, dz = bx - ax, bz - az
            length = dx * dx + dz * dz
            t = 0.0 if length < 1e-9 else max(0.0, min(1.0, ((p[0] - ax) * dx + (p[1] - az) * dz) / length))
            ox, oz = p[0] - ax - dx * t, p[1] - az - dz * t
            d = math.hypot(ox, oz)
            need = half + self.MARGIN - d
            if need > worst:
                worst = need
                away = (ox / d, oz / d) if d > 1e-6 else (-dz / math.sqrt(length), dx / math.sqrt(length))
        return worst, away

    def place(self, p, reach):
        """`p` moved off any path by no more than `reach`, or None, also in
        a gate's passage."""
        if self.in_gate(p):
            return None
        need, (ux, uz) = self.clear(p)
        if need <= 0:
            return p
        moved = (p[0] + ux * (need + 0.05), p[1] + uz * (need + 0.05))
        return moved if need <= reach and self.clear(moved)[0] <= 0 else None


def main():
    args = argparse.ArgumentParser()
    args.add_argument("cache")
    args.add_argument("saved", nargs="?")
    args.add_argument("--precinct", type=int, default=osm.PRECINCT)
    args.add_argument("--box", default=osm.BOX)
    args.add_argument("--walls", required=True)
    args = args.parse_args()
    cache = args.cache
    os.makedirs(cache, exist_ok=True)
    # The main campus's downloads keep their first names.
    name = "" if args.precinct == osm.PRECINCT else f"-{args.precinct}"
    bounds = tuple(float(v) for v in args.box.split(","))
    data = json.load(open(args.saved)) if args.saved else json.load(
        open(cached(cache, f"osm{name}.json", lambda: json.dumps(osm.fetch(bounds)).encode())))
    nodes = {e["id"]: osm.local(e["lat"], e["lon"]) for e in data["elements"] if e["type"] == "node"}
    ways = {e["id"]: e for e in data["elements"] if e["type"] == "way"}
    ring = [nodes[n] for n in ways[args.precinct]["nodes"][:-1]]
    buildings = [[nodes[n] for n in w["nodes"] if n in nodes] for w in ways.values()
                 if "building" in w.get("tags", {}) and w["tags"]["building"] != "roof"]
    # No trunk stands on a field, a court or in a stadium.
    played = [[nodes[n] for n in w["nodes"] if n in nodes] for w in ways.values()
              if w.get("tags", {}).get("leisure") in ("pitch", "stadium", "track")]
    xs, zs = [p[0] for p in ring], [p[1] for p in ring]
    box = (min(xs) - 20, min(zs) - 20, max(xs) + 20, max(zs) + 20)
    shape = (int((box[3] - box[1]) / CELL), int((box[2] - box[0]) / CELL))

    x, z, h, cls = lidar(cache, box)
    ground, canopy, above, veg = ground_and_canopy(x, z, h, cls, box, shape)
    green, leafy = ndvi(cache, box, shape, name)
    built = rasterize([b for b in buildings + played if len(b) > 2], box, shape)
    recorded = city_trees(cache, box, name)
    # OpenStreetMap's hedges are drawn from the plan; no mounds over them.
    hedges = [[nodes[n] for n in w["nodes"] if n in nodes] for w in ways.values()
              if w.get("tags", {}).get("barrier") == "hedge"]
    hedged = ndimage.binary_dilation(rasterize_lines(hedges, box, shape), iterations=3)
    keep = rasterize([ring], box, shape) & ~built & ~hedged
    paths = Ways(data, nodes)
    walls = Walls(args.walls)
    moved = dropped = walled = 0

    found = []
    for t in trees(canopy, ground, x, z, h, veg, box):
        k = kind(t)
        at = t["middle"] if k == "Broadleaf" else t["top"]
        cell = (int((t["top"][1] - box[1]) / CELL), int((t["top"][0] - box[0]) / CELL))
        if not osm.inside(at, ring) or built[cell]:
            continue
        crown = t["crown"]
        # Leaves still there in 2022, over the crown's middle.
        j, i = cell
        if green[max(j - 2, 0):j + 3, max(i - 2, 0):i + 3].mean() < 0.06:
            continue
        if len(recorded) and np.hypot(*(recorded - np.array(at)).T).min() < 3.0:
            continue
        for poly, kinds, wide, known in KNOWN:
            if k in kinds and crown >= wide and osm.inside(at, poly):
                k = known
        if k is None:
            continue
        # The returns miss the thin tips of a palm's fronds.
        if k == "DatePalm":
            crown = max(crown * 1.25, 7.0)
        elif k == "FanPalm":
            crown = min(max(crown, 3.0), 4.5)
        elif k in ("Broadleaf", "Conifer", "Pepper"):
            # A crown reaches past a circle of its own area, but not far: a
            # crown that runs on along a fence or a net is no wider for it.
            crown = max(crown, min(t["spread"], 1.5 * crown))
        # A trunk found from its crown's middle may stand anywhere under
        # the crown; one found at its top is within a meter.
        placed = paths.place(at, t["crown"] / 2 if k in ("Broadleaf", "Conifer", "Pepper") else 1.0)
        # Half a meter inside the outline, which the plan rounds.
        if placed is None or not osm.inside(placed, ring) or osm.near(placed, ring, 0.5):
            dropped += 1
            continue
        # Moved out from a wall it stands in or against, as off a path; one
        # squeezed between a wall and a walk may stand 0.3 m from the walk.
        cleared = walls.place(placed, t["crown"] / 2 if k in ("Broadleaf", "Conifer", "Pepper") else 1.0)
        squeezed = paths.MARGIN - 0.3 if cleared != placed else 0.0
        if (cleared is None or paths.clear(cleared)[0] > squeezed or not osm.inside(cleared, ring)
                or osm.near(cleared, ring, 0.5)):
            print(f"by a wall: {k} at ({placed[0]:.1f}, {placed[1]:.1f}), {t['height']:.1f} m", file=sys.stderr)
            walled += 1
            continue
        if cleared != placed:
            print(f"off a wall: {k} at ({placed[0]:.1f}, {placed[1]:.1f}), {t['height']:.1f} m", file=sys.stderr)
        placed = cleared
        moved += placed != at
        found.append((k, placed, t["height"], crown))

    out = sys.stdout
    out.write(
        f"//! Every tree on the grounds within way {args.precinct}, from `plants.py`; do not\n"
        "//! edit by hand. Positions and sizes from USGS 3DEP lidar\n"
        "//! (CA_SantaClaraCounty_2020) and USDA NAIP imagery of 2022, both public\n"
        "//! domain; the precinct's outline, buildings and fields © OpenStreetMap\n"
        "//! contributors (ODbL). To regenerate, from `campus/`, as the script's\n"
        "//! header says.\n\n"
        "use super::Kind::*;\n"
        "use super::Plant;\n\n"
        "/// Kind, trunk [x, z], height and crown width in meters.\n"
        "pub const TREES: &[Plant] = &[\n"
    )
    for k, (px, pz), height, crown in sorted(found, key=lambda f: (f[1][0], f[1][1])):
        out.write(f"    Plant({k}, [{px:.1f}, {pz:.1f}], {height:.1f}, {crown:.1f}),\n")
    out.write("];\n")
    # Shrubs on a path or in a gate are left out; roses keep to a bush's
    # height.
    low = [s for s in shrubs(canopy, above, green, keep & leafy, box) if paths.place(s[:2], 0.0) is not None]
    for name, what, keep_roses in (("SHRUBS", "Shrubs and hedges", False), ("ROSES", "Rose bushes", True)):
        out.write(f"\n/// {what} as mounds: [x, z], radius and height in meters.\n")
        out.write(f"pub const {name}: &[[f32; 4]] = &[\n")
        for sx, sz, radius, tall in low:
            if osm.inside((sx, sz), ROSES) == keep_roses:
                tall = min(tall, 1.5) if keep_roses else tall
                out.write(f"    [{sx:.1f}, {sz:.1f}, {radius:.1f}, {tall:.1f}],\n")
        out.write("];\n")
    counts = {}
    for f in found:
        counts[f[0]] = counts.get(f[0], 0) + 1
    print(f"{len(found)} trees: {counts}; {len(low)} shrubs", file=sys.stderr)
    print(f"trunks moved off a path or a wall: {moved}; left out on a path, in a gate or on the edge: {dropped}; "
          f"by a wall: {walled}", file=sys.stderr)


if __name__ == "__main__":
    main()
