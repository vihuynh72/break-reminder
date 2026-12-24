#!/usr/bin/env python3
"""Writes a ground plan of the university's grounds from OpenStreetMap.

    python3 osm.py [saved.json] > osm.rs
    python3 osm.py --precinct 301341390 --box 37.3140,-121.8745,37.3260,-121.8600 > south.rs
    python3 osm.py --precinct 25774716 --box 37.3300,-121.8915,37.3335,-121.8875 > plaza/data.rs

The first is the main campus, the second the South Campus, the third Plaza
de San José. Fetches the box from an Overpass server, or reads a saved
answer to the same query, and keeps what lies on the precinct's grounds: paved and planted areas,
paths, steps, walls, fences and hedges, water, courts and fields, gates,
and the trees, lamps, benches and other things mapped as points, but not
what lies in a stadium or what a landmark draws itself. Points are world meters
(x east, z south) through the game's projection
(pitstop_core::geo::to_local), simplified to a decimeter.
"""

import argparse
import json
import math
import re
import sys
import urllib.parse
import urllib.request

# The main campus's outline in OpenStreetMap, and a box round it.
PRECINCT = 25775883
BOX = "37.3315,-121.8875,37.3410,-121.8750"
# Ways drawn otherwise: the football stadium's fence by a landmark
# (stadium_ends.rs), and the paved north point of Plaza de San José by the
# plaza's own paving, which lies under the street that crosses it.
ELSEWHERE = {1351008469, 315567466}
# Fountains whose jets stand in dark paving, with no basin.
JETS = {59683476}
SERVERS = [
    "https://overpass-api.de/api/interpreter",
    "https://maps.mail.ru/osm/tools/overpass/api/interpreter",
]
QUERY = "[out:json][timeout:120];(way({s},{w},{n},{e});node({s},{w},{n},{e}););(._;>;);out body;"

# pitstop_core::geo
ORIGIN = (37.3350, -121.8900)
PER_DEGREE = 6_371_008.8 * math.pi / 180.0
COS = math.cos(math.radians(ORIGIN[0]))

# Widths of ways without a width tag, m.
WIDTHS = {
    "footway": 2.4,
    "path": 2.0,
    "cycleway": 3.0,
    "pedestrian": 6.0,
    "service": 5.0,
    "steps": 3.0,
}
SURFACES = {
    "concrete": "Concrete",
    "concrete:plates": "Concrete",
    "paved": "Concrete",
    "paving_stones": "Pavers",
    "asphalt": "Asphalt",
    "bricks": "Brick",
    "brick": "Brick",
}
POINTS = {
    ("natural", "tree"): "Tree",
    ("highway", "street_lamp"): "Lamp",
    ("amenity", "bench"): "Bench",
    ("amenity", "bicycle_parking"): "BikeRack",
    ("amenity", "waste_basket"): "Bin",
    ("amenity", "table"): "Table",
    ("leisure", "picnic_table"): "Table",
    ("amenity", "fountain"): "Fountain",
    ("barrier", "bollard"): "Bollard",
    ("barrier", "gate"): "Gate",
    ("man_made", "flagpole"): "Flagpole",
    ("tourism", "artwork"): "Artwork",
    ("historic", "memorial"): "Artwork",
}


def local(lat, lon):
    return ((lon - ORIGIN[1]) * PER_DEGREE * COS, -(lat - ORIGIN[0]) * PER_DEGREE)


def fetch(box):
    s, w, n, e = box
    data = urllib.parse.urlencode({"data": QUERY.format(s=s, w=w, n=n, e=e)}).encode()
    for url in SERVERS:
        try:
            request = urllib.request.Request(url, data, {"User-Agent": "map-data-client/1.0"})
            with urllib.request.urlopen(request, timeout=180) as answer:
                return json.load(answer)
        except Exception as err:  # a busy server: try the next
            print(f"{url}: {err}", file=sys.stderr)
    sys.exit("no Overpass server answered")


def inside(p, ring):
    odd = False
    for i in range(len(ring)):
        a, b = ring[i], ring[(i + 1) % len(ring)]
        if (a[1] > p[1]) != (b[1] > p[1]) and p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]):
            odd = not odd
    return odd


def near(p, ring, by):
    for i in range(len(ring)):
        a, b = ring[i], ring[(i + 1) % len(ring)]
        dx, dz = b[0] - a[0], b[1] - a[1]
        length = dx * dx + dz * dz
        t = 0.0 if length < 1e-9 else max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / length))
        if math.hypot(p[0] - a[0] - dx * t, p[1] - a[1] - dz * t) < by:
            return True
    return False


def simplify(points, tolerance=0.15):
    """Douglas-Peucker, keeping the ends."""
    if len(points) < 3:
        return points
    a, b = points[0], points[-1]
    dx, dz = b[0] - a[0], b[1] - a[1]
    length = math.hypot(dx, dz)
    worst, k = -1.0, 0
    for i in range(1, len(points) - 1):
        p = points[i]
        if length < 1e-9:
            d = math.hypot(p[0] - a[0], p[1] - a[1])
        else:
            d = abs(dx * (a[1] - p[1]) - dz * (a[0] - p[0])) / length
        if d > worst:
            worst, k = d, i
    if worst <= tolerance:
        return [a, b]
    return simplify(points[: k + 1], tolerance)[:-1] + simplify(points[k:], tolerance)


def width(tags, default):
    """A width tag in meters, or feet and inches as 10'0"."""
    text = tags.get("width", "")
    feet = re.fullmatch(r"\s*(\d+(?:\.\d+)?)'\s*(?:(\d+(?:\.\d+)?)\")?\s*", text)
    if feet:
        return round((float(feet.group(1)) + float(feet.group(2) or 0) / 12) * 0.3048, 1)
    try:
        return float(text.removesuffix("m").strip())
    except ValueError:
        return default


def indoors(tags):
    """Inside a building, or on one of its floors."""
    return bool(tags.get("indoor")) or tags.get("level", "0") not in ("0", "")


def area_kind(tags):
    if indoors(tags) or tags.get("building") or tags.get("building:part"):
        return None
    if tags.get("leisure") == "swimming_pool":
        return "Pool"
    if tags.get("amenity") == "fountain":
        return "Fountain"
    # The grounds of a sports complex, under its courts and pitches.
    if tags.get("leisure") == "golf_course":
        return "Turf"
    if tags.get("leisure") == "sports_centre":
        grounds = {"tennis": "Surround", "beachvolleyball": "Beach", "american_football": "Turf"}
        return grounds.get(tags.get("sport"))
    if tags.get("golf") == "bunker" or tags.get("natural") == "sand":
        return "Sand"
    if tags.get("leisure") == "pitch":
        if tags.get("surface") == "sand":
            return "Sand"
        marked = {
            "tennis": "Tennis",
            "basketball": "Basketball",
            "soccer": "Soccer",
            "american_football": "Football",
            "baseball": "Baseball",
            "softball": "Softball",
        }
        if tags.get("sport") in marked:
            return marked[tags["sport"]]
        hard = tags.get("surface") in ("asphalt", "concrete", "acrylic", "paved")
        return "Court" if hard else "Field"
    if tags.get("leisure") == "garden":
        return "Bed"
    if tags.get("landuse") == "grass" or tags.get("leisure") == "park":
        return "Lawn"
    if tags.get("man_made") == "gatepost":
        return "Gatepost"
    paved = tags.get("highway") == "pedestrian" and tags.get("area") == "yes"
    if paved or tags.get("leisure") == "outdoor_seating" or tags.get("historic") == "monument":
        return SURFACES.get(tags.get("surface", ""), "Concrete")
    # Lots on the ground; garages are buildings, and parking at a street's
    # side is the street's own lane, which the street draws and parks.
    if tags.get("amenity") == "parking" and tags.get("parking", "surface") == "surface":
        return "Lot"
    return None


def line_kind(tags):
    if indoors(tags) or tags.get("tunnel"):
        return None
    if tags.get("layer", "0") != "0" or tags.get("covered") == "yes":
        return None
    # Aisles lie in lots, drawn whole, or on garages' floors.
    if tags.get("service") == "parking_aisle":
        return None
    barrier = tags.get("barrier")
    if barrier in ("wall", "retaining_wall"):
        return "Wall"
    if barrier == "hedge":
        return "Hedge"
    if barrier == "fence":
        return "Fence"
    highway = tags.get("highway")
    if highway == "steps":
        return "Steps"
    if highway in WIDTHS and tags.get("area") != "yes" and tags.get("footway") not in ("sidewalk", "crossing"):
        return "Path"
    return None


def rust(points):
    return "&[" + ", ".join(f"[{x:.1f}, {z:.1f}]" for x, z in points) + "]"


def text(s):
    return json.dumps(s or "", ensure_ascii=False)


def main():
    args = argparse.ArgumentParser()
    args.add_argument("saved", nargs="?")
    args.add_argument("--precinct", type=int, default=PRECINCT)
    args.add_argument("--box", default=BOX)
    args = args.parse_args()
    box = tuple(float(v) for v in args.box.split(","))
    data = json.load(open(args.saved)) if args.saved else fetch(box)
    els = data["elements"]
    nodes = {e["id"]: local(e["lat"], e["lon"]) for e in els if e["type"] == "node"}
    ways = {e["id"]: e for e in els if e["type"] == "way"}
    ring = [nodes[n] for n in ways[args.precinct]["nodes"][:-1]]
    stadiums = [
        [nodes[n] for n in e["nodes"] if n in nodes]
        for e in ways.values()
        if e.get("tags", {}).get("leisure") == "stadium"
    ]
    on_grounds = lambda p: (inside(p, ring) or near(p, ring, 8.0)) and not any(inside(p, s) for s in stadiums)

    areas, lines, points = [], [], []
    for e in sorted(ways.values(), key=lambda e: e["id"]):
        if e["id"] in ELSEWHERE | {args.precinct} or e.get("tags", {}).get("leisure") == "stadium":
            continue
        tags = e.get("tags", {})
        pts = [nodes[n] for n in e["nodes"] if n in nodes]
        if len(pts) < 2:
            continue
        closed = e["nodes"][0] == e["nodes"][-1]
        middle = (sum(p[0] for p in pts) / len(pts), sum(p[1] for p in pts) / len(pts))
        kind = "Asphalt" if e["id"] in JETS else area_kind(tags) if closed else None
        if kind and on_grounds(middle) and len(pts) >= 4:
            areas.append((kind, tags.get("name"), simplify(pts[:-1] + [pts[0]])[:-1], e["id"]))
            continue
        kind = line_kind(tags)
        if kind and sum(on_grounds(p) for p in pts) * 2 >= len(pts):
            w = width(tags, WIDTHS.get(tags.get("highway"), 0.0))
            usual = "Asphalt" if tags.get("highway") == "service" else "Concrete"
            surface = SURFACES.get(tags.get("surface", ""), usual)
            lines.append((kind, tags.get("name"), w, surface, simplify(pts), e["id"]))
    for e in els:
        if e["type"] != "node" or "tags" not in e:
            continue
        tags = e["tags"]
        kind = next((k for (key, value), k in POINTS.items() if tags.get(key) == value), None)
        p = nodes[e["id"]]
        if kind and on_grounds(p) and not indoors(tags):
            points.append((kind, tags.get("name"), p, e["id"]))
    points.sort(key=lambda t: (t[0], t[3]))

    out = sys.stdout
    command = "python3 osm.py" if args.precinct == PRECINCT else f"python3 osm.py --precinct {args.precinct} --box {args.box}"
    out.write(
        "//! A ground plan from OpenStreetMap, © OpenStreetMap contributors,\n"
        "//! available under the Open Database License (ODbL):\n"
        "//! https://www.openstreetmap.org/copyright. Generated by `osm.py`; do\n"
        "//! not edit by hand. To regenerate, from this folder:\n"
        f"//! `{command}`, into this file.\n\n"
        "use super::plan::{Area, Cover, Line, Point, Stroke, Thing};\n\n"
    )
    tags = ways[args.precinct]["tags"]
    whose = tags["name"] if tags.get("leisure") == "park" else "The university's grounds"
    out.write(f"/// {whose}, way {args.precinct}.\n")
    out.write(f"pub const PRECINCT: &[[f32; 2]] = {rust(simplify(ring + [ring[0]])[:-1])};\n\n")
    out.write("pub const AREAS: &[Area] = &[\n")
    for kind, name, pts, osm in areas:
        cover = f"Cover::{kind}"
        out.write(f"    Area {{ cover: {cover}, name: {text(name)}, outline: {rust(pts)} }}, // way {osm}\n")
    out.write("];\n\npub const LINES: &[Line] = &[\n")
    for kind, name, w, surface, pts, osm in lines:
        out.write(
            f"    Line {{ stroke: Stroke::{kind}, cover: Cover::{surface}, width: {w:.1f}, "
            f"name: {text(name)}, path: {rust(pts)} }}, // way {osm}\n"
        )
    out.write("];\n\npub const POINTS: &[Point] = &[\n")
    for kind, name, (x, z), osm in points:
        out.write(f"    Point {{ thing: Thing::{kind}, name: {text(name)}, at: [{x:.1f}, {z:.1f}] }}, // node {osm}\n")
    out.write("];\n")


if __name__ == "__main__":
    main()
