"""Makes the hills on the horizon, horizon.bin (their shape) and
horizon.surface.jpg (their relief and woods), from USGS data.

    python3 assets/horizon/build.py <folder to keep the downloads in>

Needs numpy, scipy and Pillow. Both sources are public domain: bare-earth
elevation from the 3D Elevation Program's ImageServer, and land cover from
the National Land Cover Database of 2019, the last before the fire of 2020
burned the woods round Mount Hamilton.

The shape is a square of SIDE cells of CELL m, split in half along its
diagonal, and each half into two again wherever the land strays from it by
more than can be seen from the streets. horizon.bin holds, little-endian: a
u32 count of the vertices; a u16 height for each, in units of STEP m above
BASE; then a bit for each triangle, 1 where it is split, the lowest bit of a
byte first. The triangles come depth first, a triangle before its halves, and
a vertex where it is first met, after the square's corners. `horizon.rs` reads
it back.

In the picture red and green are the slope east and south, 128 being level
and GRADE the steepest, and blue is the share of the ground under trees and
brush.
"""

import io, math, sys, time, urllib.parse, urllib.request
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

# Local meters from degrees, as `pitstop_core::geo` has them.
LAT, LON = 37.335, -121.89
M = 6371008.8 * math.pi / 180
K = math.cos(math.radians(LAT))
# The square: its cells, their size and its north-west corner.
SIDE, CELL = 2048, 45.0
X0, Z0 = -48780.0, -46080.0
BASE, STEP = -400.0, 0.05
TRIANGLES = 38_000
PIXELS, GRADE = 1024, 1.0
# Where streets are or may come: west, south, east, north in degrees.
STREETS = (-122.125, 37.19, -121.72, 37.485)
# How far below the ground the land lies there, so no street sinks into it.
UNDER = 3.0
# An outline is land with none to be seen for this far behind it; how much
# less than one other land matters, and land that never shows.
BEHIND, SHOWN, HIDDEN = 800.0, 0.2, 0.02
# The land is drawn to the meter where `horizon.rs` puts something on it, and
# on the peaks one knows the ranges by: Copernicus Peak, Loma Prieta, Mission
# Peak and Black Mountain.
SUMMITS = ((37.3414, -121.6428), (37.3431, -121.6372), (37.16048, -121.89755),
           (37.3469, -121.6300), (37.1107, -121.8443), (37.5125, -121.8808), (37.3174, -122.1475))
# The earth falls away from the eye, less what the air bends the light back.
# Level under the middle of the map, where the streets are drawn level.
LEVEL, EARTH = 8000.0, 6371008.8 / (1 - 0.13)

# What is downloaded: the box in degrees, its pixels, and pixels a request.
WEST, SOUTH, EAST, NORTH, D, PIECE = -122.46, 36.90, -121.38, 37.77, 0.0003, 1800
DEM = "https://elevation.nationalmap.gov/arcgis/rest/services/3DEPElevation/ImageServer/exportImage"
NLCD = "https://www.mrlc.gov/geoserver/mrlc_display/wms"
# The share of trees and brush in each class, by the color it is drawn in.
WOODS = {
    0x1C6330: 1.0,  # evergreen forest
    0x68AA63: 1.0,  # deciduous forest
    0xB5C98E: 0.85,  # mixed forest
    0xCCBA7C: 0.6,  # shrub
    0xBAD8EA: 0.8,  # woody wetland
}
WATER = (0x476BA0, 0xFFFFFF)


def mosaic(folder, name, url, query):
    """The box's pixels, north row first, from pieces fetched once."""
    nx, ny = round((EAST - WEST) / D), round((NORTH - SOUTH) / D)
    rows = []
    for r in range(0, ny, PIECE):
        row = []
        for c in range(0, nx, PIECE):
            w, h = min(PIECE, nx - c), min(PIECE, ny - r)
            file = folder / f"{name}_{r}_{c}"
            if not file.exists():
                box = (WEST + c * D, NORTH - (r + h) * D, WEST + (c + w) * D, NORTH - r * D)
                ask = urllib.parse.urlencode(query(",".join(f"{v:.6f}" for v in box), w, h))
                request = urllib.request.Request(f"{url}?{ask}", headers={"User-Agent": "horizon/1.0"})
                file.write_bytes(urllib.request.urlopen(request, timeout=170).read())
                time.sleep(2)
            image = Image.open(file)
            row.append(np.array(image.convert("RGB") if image.mode == "P" else image))
        rows.append(np.hstack(row))
    return np.vstack(rows)


def elevation(box, w, h):
    return dict(bbox=box, bboxSR=4326, imageSR=4326, size=f"{w},{h}", format="tiff",
                pixelType="F32", interpolation="RSP_BilinearInterpolation", f="image")


def cover(box, w, h):
    return dict(service="WMS", version="1.1.1", request="GetMap", layers="NLCD_2019_Land_Cover_L48",
                styles="", srs="EPSG:4326", bbox=box, width=w, height=h, format="image/png")


def classes(picture):
    """Each pixel's color as one number, 0xRRGGBB."""
    out = np.zeros(picture.shape[:2], np.int32)
    for k in range(3):
        out = out << 8 | picture[..., k]
    return out


def at(picture, x, z):
    """A downloaded picture at local positions."""
    col = (x / (M * K) + LON - WEST) / D - 0.5
    row = (NORTH - LAT + z / M) / D - 0.5
    return ndimage.map_coordinates(picture, [row, col], np.float32, 1, "nearest")


def seen(land, x, z):
    """How much each cell matters to what shows from the streets, and from
    150 m over downtown: 1 on an outline, where the sky or land much further
    off starts behind it, less on other land that shows, little on the rest."""
    shown, outline = np.zeros(land.shape, bool), np.zeros(land.shape, bool)
    west, south, east, north = STREETS
    eyes = [((lon - LON) * M * K, (LAT - lat) * M, 8.0)
            for lon in np.linspace(west, east, 14) for lat in np.linspace(south, north, 12)]
    turn = np.radians(np.arange(0, 360, 0.1))[:, None]
    reach = np.arange(600.0, 66000.0, 40.0)[None]
    for ex, ez, up in eyes + [(0.0, 0.0, 150.0)]:
        i, j = (ex - X0) / CELL, (ez - Z0) / CELL
        ground = land[round(j), round(i)]
        if ground > 150:
            continue
        col, row = i + np.sin(turn) * reach / CELL, j - np.cos(turn) * reach / CELL
        inside = (col >= 0) & (col <= SIDE) & (row >= 0) & (row <= SIDE)
        col, row = col.clip(0, SIDE).round().astype(int), row.clip(0, SIDE).round().astype(int)
        rise = (land[row, col] - ground - up) / reach
        shows = inside & (rise >= np.maximum.accumulate(rise, axis=1) - 0.0005)
        after = np.where(shows, reach, np.inf)
        after = np.minimum.accumulate(after[:, ::-1], axis=1)[:, ::-1]
        edge = shows[:, :-1] & (after[:, 1:] - reach[:, :-1] > BEHIND)
        shown[row[shows], col[shows]] = True
        outline[row[:, :-1][edge], col[:, :-1][edge]] = True
    grow = lambda a, n: ndimage.binary_dilation(a, iterations=n)
    return np.select([grow(outline, 2), grow(shown, 3)], [1.0, SHOWN], HIDDEN)


def strays(land, weight):
    """For each vertex, how far the land strays from a triangle that is not
    split there, or from any inside it, times `weight`."""
    out = np.zeros_like(land)
    s = 2
    while s <= SIDE:
        h = s // 2
        q = h // 2
        # The middles of the sides `s` long, then of the diagonals between.
        for down in (True, False):
            if down:
                mean = (land[0:SIDE:s, ::s] + land[s::s, ::s]) / 2
                here = np.s_[h::s, ::s]
            else:
                mean = (land[::s, 0:SIDE:s] + land[::s, s::s]) / 2
                here = np.s_[::s, h::s]
            off = np.abs(land[here] - mean) * weight[here]
            if q:
                rows = np.arange(0, SIDE + 1)[here[0]][:, None]
                cols = np.arange(0, SIDE + 1)[here[1]][None]
                for dr in (-q, q):
                    for dc in (-q, q):
                        r, c = rows + dr, cols + dc
                        ok = (r >= 0) & (r <= SIDE) & (c >= 0) & (c <= SIDE)
                        off = np.maximum(off, np.where(ok, out[r.clip(0, SIDE), c.clip(0, SIDE)], 0))
            out[here] = off
        nw, ne = land[0:SIDE:s, 0:SIDE:s], land[0:SIDE:s, s::s]
        sw, se = land[s::s, 0:SIDE:s], land[s::s, s::s]
        k = np.add.outer(np.arange(SIDE // s), np.arange(SIDE // s)) % 2 == 0
        mean = np.where(k, nw + se, ne + sw) / 2
        off = np.abs(land[h::s, h::s] - mean) * weight[h::s, h::s]
        for side in (out[0:SIDE:s, h::s], out[s::s, h::s], out[h::s, 0:SIDE:s], out[h::s, s::s]):
            off = np.maximum(off, side)
        out[h::s, h::s] = off
        s *= 2
    return out


def split(stray, most):
    """The vertices, in the order met, the triangles and their bits."""
    n = SIDE
    ids = {p: i for i, p in enumerate([(0, 0), (n, 0), (0, n), (n, n)])}
    bits, triangles = [], []

    def visit(a, b, c):
        # Its longest side runs from a to b; c is the corner across.
        if abs(a[0] - c[0]) + abs(a[1] - c[1]) > 1:
            m = ((a[0] + b[0]) // 2, (a[1] + b[1]) // 2)
            bits.append(bool(stray[m[1], m[0]] > most))
            if bits[-1]:
                ids.setdefault(m, len(ids))
                visit(c, a, m)
                visit(b, c, m)
                return
        triangles.append((ids[a], ids[b], ids[c]))

    visit((0, 0), (n, n), (n, 0))
    visit((n, n), (0, 0), (0, n))
    return np.array(list(ids)), np.array(triangles), bits


def settle(land, floor, vertices, triangles):
    """The vertices' heights, lowered until no triangle rises over `floor`."""
    y = land[vertices[:, 1], vertices[:, 0]].copy()
    under = []
    for t in triangles:
        p = vertices[t]
        lo, hi = p.min(0), p.max(0)
        if np.isfinite(floor[lo[1]:hi[1] + 1, lo[0]:hi[0] + 1]).any():
            c, r = np.meshgrid(np.arange(lo[0], hi[0] + 1), np.arange(lo[1], hi[1] + 1))
            (x1, y1), (x2, y2), (x3, y3) = p.astype(float)
            d = (y2 - y3) * (x1 - x3) + (x3 - x2) * (y1 - y3)
            u = ((y2 - y3) * (c - x3) + (x3 - x2) * (r - y3)) / d
            v = ((y3 - y1) * (c - x3) + (x1 - x3) * (r - y3)) / d
            ok = (u >= -1e-9) & (v >= -1e-9) & (u + v <= 1 + 1e-9)
            under.append((t, np.stack([u[ok], v[ok], 1 - u[ok] - v[ok]], 1), floor[r[ok], c[ok]]))
    for _ in range(8):
        down = np.zeros_like(y)
        for t, share, most in under:
            over = (share @ y[t] - most).max()
            if over > 0:
                down[t] = np.maximum(down[t], over)
        y -= down
    return y


def main(folder):
    folder.mkdir(parents=True, exist_ok=True)
    raw = mosaic(folder, "land", DEM, elevation)
    drawn = classes(mosaic(folder, "cover", NLCD, cover))
    # The service gives noise where the sea and the bay have no elevation.
    noise = ndimage.binary_dilation(~(np.abs(raw) < 2000), iterations=60)
    raw = np.where(noise & np.isin(drawn, WATER) | ~(np.abs(raw) < 2000), 0.0, raw)
    wood = np.zeros(drawn.shape, np.float32)
    for color, share in WOODS.items():
        wood[drawn == color] = share
    del drawn, noise
    side = np.arange(SIDE + 1, dtype=np.float32) * CELL
    x, z = np.meshgrid(X0 + side, Z0 + side)
    # The lowest ground within a cell either way, under the cuts roads run in.
    low = at(ndimage.minimum_filter(raw, 5), x, z) - UNDER
    land = at(raw, x, z)
    west, south, east, north = STREETS
    x1, x2 = (west - LON) * M * K, (east - LON) * M * K
    z1, z2 = (LAT - north) * M, (LAT - south) * M
    away = np.hypot(np.maximum(np.maximum(x1 - x, x - x2), 0), np.maximum(np.maximum(z1 - z, z - z2), 0))
    drop = np.maximum(np.hypot(x, z) - LEVEL, 0) ** 2 / (2 * EARTH)
    streets = away == 0
    show = seen(land, x, z)
    # Finest where it is seen, by how far off it is seen from.
    weight = show / np.maximum(away, 3000)
    for lat, lon in SUMMITS:
        weight[np.hypot(x - (lon - LON) * M * K, z - (LAT - lat) * M) < 150] = 1.0
    shape = np.where(streets, low, land) - drop
    stray = strays(shape, weight)
    few, many = 0.0, 1.0
    for _ in range(24):
        most = (few + many) / 2
        vertices, triangles, bits = split(stray, most)
        few, many = (most, many) if len(triangles) > TRIANGLES else (few, most)
    vertices, triangles, bits = split(stray, many)
    y = settle(shape, np.where(streets, low - drop, np.inf), vertices, triangles)
    heights = np.round((y - BASE) / STEP).astype("<u2")
    out = Path(__file__).parent
    (out / "horizon.bin").write_bytes(
        np.uint32(len(heights)).astype("<u4").tobytes() + heights.tobytes()
        + np.packbits(bits, bitorder="little").tobytes())
    # Each pixel the mean of what it covers, a band of rows at a time.
    fine, rows = 4, 64
    step = SIDE * CELL / PIXELS / fine
    planes = np.empty((3, PIXELS, PIXELS), np.float32)
    for top in range(0, PIXELS, rows):
        px, pz = np.meshgrid(X0 + (np.arange(PIXELS * fine) + 0.5) * step,
                             Z0 + (np.arange(top * fine - 1, (top + rows) * fine + 1) + 0.5) * step)
        down, right = np.gradient(at(raw, px, pz), step)
        for plane, a in zip(planes, (right, down, at(wood, px, pz))):
            plane[top:top + rows] = a[1:-1].reshape(rows, fine, PIXELS, fine).mean((1, 3))
    hidden = ndimage.zoom((show[:SIDE, :SIDE] == HIDDEN).astype(float), PIXELS / SIDE, order=1) > 0.95
    planes = [128 + 127 * (g / GRADE).clip(-1, 1) for g in planes[:2]] + [255 * planes[2]]
    planes = [np.where(hidden, ndimage.gaussian_filter(p, 12), p) for p in planes]
    Image.fromarray(np.stack(planes, 2).round().astype(np.uint8)).save(
        out / "horizon.surface.jpg", quality=80, subsampling=0, optimize=True)
    print(f"{len(vertices)} vertices, {len(triangles)} triangles, strays by {many * 1000:.2f} m a km")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
