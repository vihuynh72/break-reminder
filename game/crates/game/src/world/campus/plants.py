#!/usr/bin/env python3
"""Writes plants/data.rs, every tree on the campus, from lidar and aerial imagery.

    python3 plants.py <cache folder> [saved osm.json] > plants/data.rs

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
- OpenStreetMap (ODbL): the university's outline and today's buildings;
  trees under a building put up since are left out.
- City of San José street tree inventory: trees it records are drawn by the
  map already and are left out here.

How: the returns give the ground and the top of the vegetation every half
meter. Tree tops are the highest points within a reach that grows with
height; each crown is the ground the top's watershed covers. A tree's kind
comes from where its returns lie: a palm holds them all in a short head on
a bare trunk, a clumping fan palm the same under 7.5 m, an Italian cypress
in a narrow column, a conifer in a cone. Where photographs settle a kind the
returns cannot, KNOWN says so.
"""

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
# crown at least this wide are of that kind.
KNOWN = [
    # Two rows of Mexican fan palms along Campus Village's north-west face
    # ("Avenue of Green (2535821980).jpg").
    ([(999.4, -44.8), (1086.6, -82.8), (1078.6, -101.2), (991.4, -63.2)], ("DatePalm",), 0.0, "FanPalm"),
    # Canary Island date palms round the fountain on Paseo de San Carlos
    # ("Fountain (San José State University) - DSC03933.JPG").
    ([(806, 37), (826, 37), (826, 56), (806, 56)], ("Broadleaf",), 6.0, "DatePalm"),
]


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


def ndvi(cache, box, shape):
    """The 2022 imagery's vegetation index on the raster's cells."""
    lo = mercator(*unlocal(box[0], box[3]))
    hi = mercator(*unlocal(box[2], box[1]))
    size = (int((box[2] - box[0]) / 0.5), int((box[3] - box[1]) / 0.5))
    query = urllib.parse.urlencode({
        "bbox": f"{lo[0]},{lo[1]},{hi[0]},{hi[1]}", "bboxSR": 3857, "imageSR": 3857,
        "size": f"{size[0]},{size[1]}", "format": "tiff", "pixelType": "U8",
        "bandIds": "0,1,2,3", "interpolation": "RSP_BilinearInterpolation", "f": "image",
    })
    img = np.array(Image.open(cached(cache, "naip.tif", lambda: get(f"{NAIP}?{query}")))).astype(float)
    nz, nx = shape
    xs = box[0] + (np.arange(nx) + 0.5) * CELL
    zs = box[1] + (np.arange(nz) + 0.5) * CELL
    mx, _ = mercator(0.0, unlocal(xs, 0.0)[1])
    _, my = mercator(unlocal(0.0, zs)[0], 0.0)
    i = np.clip(((mx - lo[0]) / (hi[0] - lo[0]) * img.shape[1]).astype(int), 0, img.shape[1] - 1)
    j = np.clip(((hi[1] - my) / (hi[1] - lo[1]) * img.shape[0]).astype(int), 0, img.shape[0] - 1)
    px = img[j[:, None], i[None, :]]
    return (px[..., 3] - px[..., 0]) / (px[..., 3] + px[..., 0] + 1e-6)


def city_trees(cache, box):
    (s, w), (n, e) = unlocal(box[0], box[3]), unlocal(box[2], box[1])
    query = urllib.parse.urlencode({
        "where": "1=1", "geometry": f"{w},{s},{e},{n}", "geometryType": "esriGeometryEnvelope",
        "inSR": 4326, "outSR": 4326, "outFields": "NAMESCIENTIFIC,VACANTSITE", "f": "json",
    })
    data = json.load(open(cached(cache, "city-trees.json", lambda: get(f"{CITY}?{query}"))))
    keep = []
    for f in data["features"]:
        a, g = f["attributes"], f.get("geometry")
        name = a.get("NAMESCIENTIFIC") or ""
        if g and (a.get("VACANTSITE") or "").lower() != "yes" and not name.startswith(("Stump", "Vacant")):
            keep.append(osm.local(g["y"], g["x"]))
    return np.array(keep)


def rasterize(polygons, box, shape):
    img = Image.new("L", (shape[1], shape[0]), 0)
    draw = ImageDraw.Draw(img)
    for poly in polygons:
        draw.polygon([((x - box[0]) / CELL, (z - box[1]) / CELL) for x, z in poly], fill=255)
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
    return ground, canopy, veg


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
    for k in range(n):
        tj, ti = middles[k]
        top = (box[0] + (ti + 0.5) * CELL, box[1] + (tj + 0.5) * CELL)
        span = slice(starts[k + 1], starts[k + 2])
        yield {
            "top": top,
            "middle": (box[0] + (cx[k] + 0.5) * CELL, box[1] + (cz[k] + 0.5) * CELL),
            "height": float(peak[int(round(tj)), int(round(ti))]),
            "crown": 2 * math.sqrt(areas[k] / math.pi),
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
    # A column leafy most of the way down and narrow all the way up.
    if h >= 8 and d <= 3.2 and d < 0.3 * h and share[0] + share[1] >= 0.2 and max(wide) < 2.0:
        return "Cypress"
    cone = wide[0] >= 1.3 * max(wide[2], 0.5) and wide[0] >= wide[1] >= 0.95 * wide[2]
    if h >= 10 and d < 0.9 * h and share[1] >= 0.12 and share[3] < 0.4 and cone:
        return "Conifer"
    return "Broadleaf"


def main():
    cache = sys.argv[1]
    os.makedirs(cache, exist_ok=True)
    data = json.load(open(sys.argv[2])) if len(sys.argv) > 2 else json.load(
        open(cached(cache, "osm.json", lambda: json.dumps(osm.fetch()).encode())))
    nodes = {e["id"]: osm.local(e["lat"], e["lon"]) for e in data["elements"] if e["type"] == "node"}
    ways = {e["id"]: e for e in data["elements"] if e["type"] == "way"}
    ring = [nodes[n] for n in ways[osm.PRECINCT]["nodes"][:-1]]
    buildings = [[nodes[n] for n in w["nodes"] if n in nodes] for w in ways.values()
                 if "building" in w.get("tags", {}) and w["tags"]["building"] != "roof"]
    xs, zs = [p[0] for p in ring], [p[1] for p in ring]
    box = (min(xs) - 20, min(zs) - 20, max(xs) + 20, max(zs) + 20)
    shape = (int((box[3] - box[1]) / CELL), int((box[2] - box[0]) / CELL))

    x, z, h, cls = lidar(cache, box)
    ground, canopy, veg = ground_and_canopy(x, z, h, cls, box, shape)
    green = ndvi(cache, box, shape)
    built = rasterize([b for b in buildings if len(b) > 2], box, shape)
    recorded = city_trees(cache, box)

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
        # The returns miss the thin tips of a palm's fronds.
        if k == "DatePalm":
            crown = max(crown * 1.25, 7.0)
        elif k == "FanPalm":
            crown = min(max(crown, 3.0), 4.5)
        found.append((k, at, t["height"], crown))

    out = sys.stdout
    out.write(
        "//! Every tree on the campus, from `plants.py` beside `plants.rs`; do not\n"
        "//! edit by hand. Positions and sizes from USGS 3DEP lidar\n"
        "//! (CA_SantaClaraCounty_2020) and USDA NAIP imagery of 2022, both public\n"
        "//! domain; the campus outline and buildings © OpenStreetMap contributors\n"
        "//! (ODbL). To regenerate, from `campus/`:\n"
        "//! `python3 plants.py <cache folder> > plants/data.rs`.\n\n"
        "use super::Kind::*;\n"
        "use super::Plant;\n\n"
        "/// Kind, trunk [x, z], height and crown width in meters.\n"
        "pub const TREES: &[Plant] = &[\n"
    )
    for k, (px, pz), height, crown in sorted(found, key=lambda f: (f[1][0], f[1][1])):
        out.write(f"    Plant({k}, [{px:.1f}, {pz:.1f}], {height:.1f}, {crown:.1f}),\n")
    out.write("];\n")
    counts = {}
    for f in found:
        counts[f[0]] = counts.get(f[0], 0) + 1
    print(f"{len(found)} trees: {counts}", file=sys.stderr)


if __name__ == "__main__":
    main()
