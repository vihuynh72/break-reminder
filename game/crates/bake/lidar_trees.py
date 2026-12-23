#!/usr/bin/env python3
"""Finds the trees beside the roads where no city lists them, from lidar.

    python3 lidar_trees.py <cache folder of the area, such as data/cache/ring>

The bake writes usgs/tree_squares.txt there, the squares of SQUARE m beside
its roads it knows no trees for, and plants those by rule. This adds what the
survey shows on them to usgs/trees.json, and the next bake stands those trees
there instead: every square read, and each tree's place in world meters, its
height, its crown and its kind. It asks for one file at a time and keeps what
it has found every so often, so it can be stopped and started again.

Source: USGS 3D Elevation Program lidar, project CA_SantaClaraCounty_2020
(public domain), from its Entwine point tiles on AWS, read to a point every
1.5 m: about 30 MB a square kilometer, and nothing of it is kept. The trees are
found as `plants.py` finds the campus's; it says how, and what to install. Of
the trees of 5 m and more that every point shows, 75 to 93% are found, 85 to 89%
of them as the same kind.
"""

import io
import json
import os
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from functools import lru_cache

import laspy
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "../game/src/world/campus"))
sys.dont_write_bytecode = True
import osm  # noqa: E402
import plants  # noqa: E402

SOURCE = "USGS 3D Elevation Program lidar, CA_SantaClaraCounty_2020, public domain"
SQUARE = 40.0
# What is smaller than this is a shrub or a piece of a tree, m.
LOW, THIN = 4.0, 2.0
# One window is a point tile of this depth, 755 m wide, with all below it down
# to DEEP.
WINDOW, DEEP = 7, 9
# Seconds between two requests, and windows between two savings.
PAUSE, SAVE = 0.05, 15
KINDS = {"FanPalm": "Palm", "DatePalm": "Palm", "Clump": "ClumpPalm"}


def get(name):
    for attempt in range(6):
        time.sleep(PAUSE + 20 * attempt)
        try:
            return plants.get(plants.EPT + name)
        except OSError as e:
            error = e
    raise error


def local(x, y):
    """World x and z of a place in web Mercator."""
    return osm.local(np.degrees(2 * np.arctan(np.exp(y / plants.R)) - np.pi / 2), np.degrees(x / plants.R))


def points(key):
    """World x, z, height and class of a point tile's points."""
    las = laspy.read(io.BytesIO(get(f"ept-data/{key}.laz")))
    x, z = local(np.asarray(las.x), np.asarray(las.y))
    return np.stack([x, z, np.asarray(las.z), np.asarray(las.classification)]).astype(np.float32)


# The coarse tiles over many windows.
above = lru_cache(maxsize=64)(points)


def windows(squares):
    """Each window's corner and side, and the point tiles over it and in it."""
    bounds = json.loads(get("ept.json"))["bounds"]
    side = bounds[3] - bounds[0]
    want = {depth: set() for depth in range(DEEP + 1)}
    for x, z in squares:
        for cx, cz in ((x, z), (x + 1, z), (x, z + 1), (x + 1, z + 1)):
            mx, my = plants.mercator(*plants.unlocal(cx * SQUARE, cz * SQUARE))
            for depth, tiles in want.items():
                n = 2**depth / side
                tiles.add((int((mx - bounds[0]) * n), int((my - bounds[1]) * n)))
    found, todo = {}, ["0-0-0-0"]
    while todo:
        for key, count in json.loads(get(f"ept-hierarchy/{todo.pop()}.json")).items():
            depth, i, j, _ = map(int, key.split("-"))
            if depth > DEEP or (i, j) not in want[depth]:
                continue
            if count == -1:
                todo.append(key)
            elif count > 0:
                found.setdefault((depth, i, j), []).append(key)
    for i, j in sorted(want[WINDOW]):
        over = [k for d in range(WINDOW) for k in found.get((d, i >> WINDOW - d, j >> WINDOW - d), [])]
        own = [k for d in range(WINDOW, DEEP + 1) for a in range(2 ** (d - WINDOW)) for b in range(2 ** (d - WINDOW))
               for k in found.get((d, (i << d - WINDOW) + a, (j << d - WINDOW) + b), [])]
        n = side / 2**WINDOW
        x0, z1 = local(bounds[0] + i * n, bounds[1] + j * n)
        x1, z0 = local(bounds[0] + (i + 1) * n, bounds[1] + (j + 1) * n)
        yield (x0, z0, x1, z1), over, own


def load(box, over, own):
    """The points in one window."""
    x0, z0, x1, z1 = box
    all = np.concatenate([above(k) for k in over] + [points(k) for k in own], axis=1)
    x, z = all[:2]
    return all[:, (x >= x0) & (x < x1) & (z >= z0) & (z < z1)]


def found(box, x, z, h, cls):
    """The trees among a window's points: middle, height, crown and kind."""
    if not (cls == 2).any() or not np.isin(cls, (3, 4, 5)).any():
        return
    shape = tuple(int(side / plants.CELL) + 1 for side in (box[3] - box[1], box[2] - box[0]))
    ground, canopy, _, veg = plants.ground_and_canopy(x, z, h, cls, box, shape)
    # Leaves between the points.
    canopy = np.where(canopy > 0, canopy, plants.ndimage.grey_closing(canopy, 3))
    if plants.ndimage.gaussian_filter(canopy, 1.0).max() < 3.0:
        return
    # shortcut: a crown over a window's edge is cut there, one in a hundred;
    # read a margin round each window if halves ever show.
    for t in plants.trees(canopy, ground, x, z, h, veg, box):
        kind = plants.kind(t)
        yield t["middle"], t["height"], t["crown"], KINDS.get(kind, kind)


def main():
    folder = os.path.join(sys.argv[1], "usgs")
    out = os.path.join(folder, "trees.json")
    known = {"source": SOURCE, "read": time.strftime("%Y-%m-%d"), "squares": [], "trees": []}
    if os.path.exists(out):
        known = json.load(open(out))
    squares = {tuple(map(int, line.split())) for line in open(os.path.join(folder, "tree_squares.txt"))}
    squares -= {tuple(s) for s in known["squares"]}
    todo, start = list(windows(squares)) if squares else [], time.time()
    square = lambda x, z: (int(x // SQUARE), int(z // SQUARE))
    # The next window's points come while one's trees are found.
    with ThreadPoolExecutor(1) as pool:
        ahead = [pool.submit(load, *window) for window in todo[:1]]
        for n, (box, _, _) in enumerate(todo, 1):
            here = ahead.pop().result()
            ahead = [pool.submit(load, *window) for window in todo[n:n + 1]]
            x0, z0, x1, z1 = box
            for (x, z), height, crown, kind in found(box, *here):
                if height >= LOW and crown >= THIN and square(x, z) in squares:
                    known["trees"].append([*(round(float(v), 1) for v in (x, z, height, crown)), kind])
            # A square is the window's that its middle is in.
            known["squares"] += [s for s in squares if x0 <= (s[0] + 0.5) * SQUARE < x1 and z0 <= (s[1] + 0.5) * SQUARE < z1]
            if n % SAVE == 0 or n == len(todo):
                with open(out + ".part", "w") as f:
                    json.dump(known, f, separators=(",", ":"))
                os.rename(out + ".part", out)
                print(f"{n} of {len(todo)} windows, {len(known['trees'])} trees, {time.time() - start:.0f} s", flush=True)


if __name__ == "__main__":
    main()
