#!/usr/bin/env python3
"""
Zero-dependency offline OSM tile baker for RITESH.CITY (Jamshedpur).

Supports:
  - Raw OpenStreetMap XML (`.osm`) exported from Overpass API / Overpass Turbo
  - Overpass API JSON (`.json`)
  - GeoJSON FeatureCollection (`.geojson`) exported from Overpass Turbo

Produces:
  - `www/tiles/<tx>_<tz>.bin`   Compact 512m x 512m binary spatial tiles (magic `JSRT` v1)
  - `www/tiles/manifest.json`   Origin, bounds, neighborhood anchors, tile index, stats
  - `www/tiles/radar.json`      Lightweight city-wide vector roads/rivers/parks for full GPS map

Usage:
  python3 tools/bake_osm.py data/jamshedpur.osm
  python3 tools/bake_osm.py data/jamshedpur.geojson --out www/tiles
"""

from __future__ import annotations

import argparse
import gzip
import hashlib
import json
import math
import os
import struct
import sys
import xml.etree.ElementTree as ET
from collections import defaultdict
from pathlib import Path
from typing import Dict, Iterable, List, Tuple

# Origin centered at Sakchi Golchakkar, Jamshedpur
ORIGIN_LAT = 22.8046
ORIGIN_LON = 86.2029
METERS_PER_DEG_LAT = 111_320.0
METERS_PER_DEG_LON = METERS_PER_DEG_LAT * math.cos(math.radians(ORIGIN_LAT))

TILE_SIZE = 512.0  # meters per tile edge

# Key Jamshedpur neighborhoods to report coverage & anchor GPS fast-travel
NEIGHBORHOODS: List[Tuple[str, float, float]] = [
    ("Sakchi", 22.8046, 86.2029),
    ("Bistupur", 22.7925, 86.1842),
    ("Mango", 22.8285, 86.2125),
    ("Dimna", 22.8435, 86.2315),
    ("Dimna Lake", 22.8595, 86.2455),
    ("Telco", 22.7735, 86.2495),
    ("Adityapur", 22.7850, 86.1535),
    ("Jubilee Park", 22.8095, 86.1910),
    ("Kadma", 22.7890, 86.1665),
    ("Sonari", 22.8130, 86.1685),
    ("Marine Drive", 22.8195, 86.1705),
    ("Mango Bridge", 22.8170, 86.2095),
    ("Adityapur Toll Bridge", 22.7970, 86.1595),
]

HIGHWAY_SPEC = {
    "motorway": (0, 7.0),
    "motorway_link": (0, 4.5),
    "trunk": (0, 6.8),
    "trunk_link": (0, 4.2),
    "primary": (1, 5.8),
    "primary_link": (1, 4.0),
    "secondary": (2, 4.6),
    "secondary_link": (2, 3.6),
    "tertiary": (3, 3.8),
    "tertiary_link": (3, 3.2),
    "residential": (4, 3.0),
    "unclassified": (4, 3.0),
    "living_street": (4, 2.6),
    "service": (5, 2.2),
    "road": (4, 3.0),
    "track": (5, 2.2),
    "pedestrian": (6, 2.0),
}

WATERWAY_WIDTH = {
    "river": 42.0,
    "canal": 10.0,
    "stream": 5.5,
    "drain": 3.0,
}


def latlon_to_xz(lat: float, lon: float) -> Tuple[float, float]:
    """Project lat/lon to local meters (+X = East, -Z = North matching Rust WebGL2 car forward)."""
    x = (lon - ORIGIN_LON) * METERS_PER_DEG_LON
    z = -(lat - ORIGIN_LAT) * METERS_PER_DEG_LAT
    return x, z


def clamp_i16(v: float) -> int:
    return max(-32767, min(32767, int(round(v))))


def simplify_rdp(pts: List[Tuple[float, float]], eps: float) -> List[Tuple[float, float]]:
    if len(pts) <= 2:
        return pts
    ax, az = pts[0]
    bx, bz = pts[-1]
    dx, dz = bx - ax, bz - az
    denom = math.hypot(dx, dz)
    best_i, best_d = 0, -1.0
    for i in range(1, len(pts) - 1):
        px, pz = pts[i]
        if denom < 1e-6:
            d = math.hypot(px - ax, pz - az)
        else:
            d = abs(dz * px - dx * pz + bx * az - bz * ax) / denom
        if d > best_d:
            best_d = d
            best_i = i
    if best_d > eps:
        left = simplify_rdp(pts[: best_i + 1], eps)
        right = simplify_rdp(pts[best_i:], eps)
        return left[:-1] + right
    return [pts[0], pts[-1]]


def is_closed(pts: List[Tuple[float, float]]) -> bool:
    return len(pts) >= 4 and math.hypot(pts[0][0] - pts[-1][0], pts[0][1] - pts[-1][1]) < 0.5


def polygon_area(pts: List[Tuple[float, float]]) -> float:
    a = 0.0
    n = len(pts)
    for i in range(n):
        x1, z1 = pts[i]
        x2, z2 = pts[(i + 1) % n]
        a += x1 * z2 - x2 * z1
    return abs(a) * 0.5


def parse_building_height(tags: Dict[str, str], area: float, seed_id: str) -> float:
    h_raw = tags.get("height", "")
    if h_raw:
        token = h_raw.strip().lower().replace("m", "").split()[0]
        try:
            return max(3.5, min(65.0, float(token)))
        except ValueError:
            pass
    lvl = tags.get("building:levels", "")
    if lvl:
        try:
            return max(3.5, min(60.0, float(lvl) * 3.2))
        except ValueError:
            pass
    btype = tags.get("building", "yes")
    h_hash = int(hashlib.md5(seed_id.encode("utf-8")).hexdigest()[:4], 16) / 65535.0
    if btype in ("industrial", "warehouse", "manufacture"):
        return 7.0 + h_hash * 8.0
    if btype in ("commercial", "retail", "office", "hotel", "hospital", "mall"):
        return 10.0 + h_hash * 18.0
    if area > 1200.0:
        return 9.0 + h_hash * 14.0
    if area > 350.0:
        return 6.5 + h_hash * 8.5
    return 4.5 + h_hash * 5.5


def parse_building_style(tags: Dict[str, str]) -> int:
    b = tags.get("building", "yes")
    if b in ("commercial", "retail", "office", "hotel", "mall"):
        return 1
    if b in ("industrial", "warehouse", "manufacture"):
        return 2
    if b in ("hospital", "school", "university", "college", "civic", "public", "stadium"):
        return 3
    return 0


def parse_osm_xml(source):
    """Streaming XML parser for raw .osm files or gzip streams."""
    nodes: Dict[str, Tuple[float, float]] = {}
    roads = []
    waters = []
    parks = []
    buildings = []
    water_ways_by_id: Dict[str, List[Tuple[float, float]]] = {}

    context = ET.iterparse(source, events=("end",))
    for _, elem in context:
        tag = elem.tag
        if tag == "node":
            nid = elem.attrib.get("id")
            if nid:
                nodes[nid] = (float(elem.attrib["lat"]), float(elem.attrib["lon"]))
            elem.clear()
        elif tag == "way":
            wid = elem.attrib.get("id", "0")
            tags = {}
            pts: List[Tuple[float, float]] = []
            for child in elem:
                if child.tag == "nd":
                    ref = child.attrib.get("ref")
                    if ref in nodes:
                        pts.append(latlon_to_xz(*nodes[ref]))
                elif child.tag == "tag":
                    k = child.attrib.get("k")
                    v = child.attrib.get("v")
                    if k and v is not None:
                        tags[k] = v
            if len(pts) >= 2:
                classify_feature(wid, pts, tags, roads, waters, parks, buildings, water_ways_by_id)
            elem.clear()
        elif tag == "relation":
            tags = {}
            members = []
            for child in elem:
                if child.tag == "member" and child.attrib.get("type") == "way":
                    if child.attrib.get("role", "outer") in ("outer", ""):
                        members.append(child.attrib.get("ref"))
                elif child.tag == "tag":
                    tags[child.attrib.get("k", "")] = child.attrib.get("v", "")
            if tags.get("natural") == "water" or tags.get("waterway") == "riverbank":
                for ref in members:
                    if ref in water_ways_by_id and len(water_ways_by_id[ref]) >= 3:
                        waters.append({"kind": 1, "pts": water_ways_by_id[ref], "name": tags.get("name", "")})
            elem.clear()

    return roads, waters, parks, buildings


def parse_overpass_json(data: dict):
    elements = data.get("elements", [])
    nodes: Dict[int, Tuple[float, float]] = {}
    for el in elements:
        if el.get("type") == "node":
            nodes[el["id"]] = (el["lat"], el["lon"])

    roads, waters, parks, buildings = [], [], [], []
    water_ways_by_id: Dict[str, List[Tuple[float, float]]] = {}
    for el in elements:
        if el.get("type") != "way":
            continue
        wid = str(el["id"])
        tags = el.get("tags") or {}
        if "geometry" in el:
            pts = [latlon_to_xz(g["lat"], g["lon"]) for g in el["geometry"]]
        else:
            pts = [latlon_to_xz(*nodes[nid]) for nid in el.get("nodes", []) if nid in nodes]
        if len(pts) >= 2:
            classify_feature(wid, pts, tags, roads, waters, parks, buildings, water_ways_by_id)
    return roads, waters, parks, buildings


def parse_geojson(data: dict):
    roads, waters, parks, buildings = [], [], [], []
    water_ways_by_id: Dict[str, List[Tuple[float, float]]] = {}
    for idx, feat in enumerate(data.get("features", [])):
        geom = feat.get("geometry") or {}
        tags = {k: str(v) for k, v in (feat.get("properties") or {}).items() if v is not None}
        gtype = geom.get("type")
        coords = geom.get("coordinates")
        if not coords:
            continue
        fid = str(feat.get("id", idx))
        if gtype == "LineString":
            pts = [latlon_to_xz(c[1], c[0]) for c in coords]
            if len(pts) >= 2:
                classify_feature(fid, pts, tags, roads, waters, parks, buildings, water_ways_by_id)
        elif gtype == "Polygon":
            pts = [latlon_to_xz(c[1], c[0]) for c in coords[0]]
            if len(pts) >= 3:
                classify_feature(fid, pts, tags, roads, waters, parks, buildings, water_ways_by_id)
        elif gtype == "MultiPolygon":
            for pi, poly in enumerate(coords):
                pts = [latlon_to_xz(c[1], c[0]) for c in poly[0]]
                if len(pts) >= 3:
                    classify_feature(f"{fid}_{pi}", pts, tags, roads, waters, parks, buildings, water_ways_by_id)
    return roads, waters, parks, buildings


def classify_feature(
    fid: str,
    pts: List[Tuple[float, float]],
    tags: Dict[str, str],
    roads: list,
    waters: list,
    parks: list,
    buildings: list,
    water_ways_by_id: Dict[str, List[Tuple[float, float]]],
):
    hw = tags.get("highway")
    if hw in HIGHWAY_SPEC:
        cls, half_w = HIGHWAY_SPEC[hw]
        if "lanes" in tags:
            try:
                lanes = max(1, min(6, int(tags["lanes"])))
                half_w = max(half_w, lanes * 1.75)
            except ValueError:
                pass
        flags = 0
        if tags.get("bridge") in ("yes", "viaduct", "true") or tags.get("layer", "0") not in ("0", "-1", "-2"):
            flags |= 1
        if tags.get("oneway") in ("yes", "1", "true"):
            flags |= 2
        if tags.get("tunnel") in ("yes", "true"):
            flags |= 4
        if tags.get("junction") == "roundabout":
            flags |= 8
        roads.append({
            "cls": cls,
            "flags": flags,
            "half_w": half_w,
            "pts": simplify_rdp(pts, 0.8),
            "name": tags.get("name", ""),
        })
        return

    if tags.get("natural") == "water" or tags.get("waterway") == "riverbank":
        if is_closed(pts) or len(pts) >= 3:
            s_pts = simplify_rdp(pts[:-1] if is_closed(pts) else pts, 1.8)
            if len(s_pts) >= 3:
                water_ways_by_id[fid] = s_pts
                waters.append({"kind": 1, "pts": s_pts, "name": tags.get("name", "")})
        return

    ww = tags.get("waterway")
    if ww in WATERWAY_WIDTH:
        water_ways_by_id[fid] = simplify_rdp(pts, 2.5)
        waters.append({"kind": 0, "half_w": WATERWAY_WIDTH[ww], "pts": simplify_rdp(pts, 2.5), "name": tags.get("name", "")})
        return

    if tags.get("leisure") in ("park", "garden", "nature_reserve", "pitch", "playground") or tags.get("landuse") in ("forest", "grass", "recreation_ground"):
        if len(pts) >= 3:
            s_pts = simplify_rdp(pts[:-1] if is_closed(pts) else pts, 2.0)
            if len(s_pts) >= 3:
                parks.append({"kind": 0, "pts": s_pts, "name": tags.get("name", "")})
        return

    if "building" in tags and len(pts) >= 3:
        ring = pts[:-1] if is_closed(pts) else pts
        ring = simplify_rdp(ring, 0.6)
        if 3 <= len(ring) <= 32:
            area = polygon_area(ring)
            if area >= 10.0:
                buildings.append({
                    "h": parse_building_height(tags, area, fid),
                    "style": parse_building_style(tags),
                    "pts": ring,
                })


def tile_for_pts(pts: Iterable[Tuple[float, float]]) -> Tuple[int, int]:
    sx, sz, n = 0.0, 0.0, 0
    for x, z in pts:
        sx += x
        sz += z
        n += 1
    cx = sx / max(n, 1)
    cz = sz / max(n, 1)
    return math.floor(cx / TILE_SIZE), math.floor(cz / TILE_SIZE)


def tiles_overlapping_pts(pts: List[Tuple[float, float]]) -> List[Tuple[int, int]]:
    xs = [p[0] for p in pts]
    zs = [p[1] for p in pts]
    tx0, tx1 = math.floor(min(xs) / TILE_SIZE), math.floor(max(xs) / TILE_SIZE)
    tz0, tz1 = math.floor(min(zs) / TILE_SIZE), math.floor(max(zs) / TILE_SIZE)
    out = []
    # Cap massive river bank spans safely while covering every touched tile
    if (tx1 - tx0 + 1) * (tz1 - tz0 + 1) > 64:
        return [tile_for_pts(pts)]
    for tx in range(tx0, tx1 + 1):
        for tz in range(tz0, tz1 + 1):
            out.append((tx, tz))
    return out


def write_tile(path: Path, tx: int, tz: int, bucket: dict):
    ox = (tx + 0.5) * TILE_SIZE
    oz = (tz + 0.5) * TILE_SIZE

    buf = bytearray()
    roads = bucket["roads"][:65535]
    waters = bucket["waters"][:65535]
    parks = bucket["parks"][:65535]
    buildings = bucket["buildings"][:65535]

    buf += struct.pack(
        "<4sHHHHHHhh",
        b"JSRT",
        1,
        len(roads),
        len(waters),
        len(parks),
        len(buildings),
        0,
        clamp_i16(tx),
        clamp_i16(tz),
    )

    for r in roads:
        pts = r["pts"][:65535]
        buf += struct.pack("<BBHH", r["cls"], r["flags"], int(round(r["half_w"] * 10)), len(pts))
        for x, z in pts:
            buf += struct.pack("<hh", clamp_i16((x - ox) * 10), clamp_i16((z - oz) * 10))

    for w in waters:
        pts = w["pts"][:65535]
        hw = int(round(w.get("half_w", 0.0) * 10))
        buf += struct.pack("<BBHH", w["kind"], 0, hw, len(pts))
        for x, z in pts:
            buf += struct.pack("<hh", clamp_i16((x - ox) * 10), clamp_i16((z - oz) * 10))

    for p in parks:
        pts = p["pts"][:65535]
        buf += struct.pack("<BBHH", p["kind"], 0, 0, len(pts))
        for x, z in pts:
            buf += struct.pack("<hh", clamp_i16((x - ox) * 10), clamp_i16((z - oz) * 10))

    for b in buildings:
        pts = b["pts"][:32]
        buf += struct.pack("<HBB", int(round(b["h"] * 10)), b["style"], len(pts))
        for x, z in pts:
            buf += struct.pack("<hh", clamp_i16((x - ox) * 10), clamp_i16((z - oz) * 10))

    path.write_bytes(buf)
    return len(buf)


def build_radar_json(roads: list, waters: list, parks: list):
    """Lightweight city-wide vector map for the interactive full-screen Jamshedpur GPS."""
    r_out = []
    for r in roads:
        if r["cls"] <= 3:  # trunk, primary, secondary, tertiary
            sp = simplify_rdp(r["pts"], 8.0)
            if len(sp) >= 2:
                r_out.append([
                    r["cls"],
                    r["flags"],
                    [[round(x, 1), round(z, 1)] for x, z in sp],
                ])
    w_out = []
    for w in waters:
        sp = simplify_rdp(w["pts"], 14.0)
        if len(sp) >= 2:
            w_out.append([w["kind"], round(w.get("half_w", 0.0), 1), [[round(x, 1), round(z, 1)] for x, z in sp]])
    p_out = []
    for p in parks:
        if polygon_area(p["pts"]) > 4000.0:
            sp = simplify_rdp(p["pts"], 12.0)
            if len(sp) >= 3:
                p_out.append([[round(x, 1), round(z, 1)] for x, z in sp])
    return {"roads": r_out, "waters": w_out, "parks": p_out}


def main():
    ap = argparse.ArgumentParser(description="Bake Jamshedpur OSM data into 512m binary WebGL2 tiles")
    ap.add_argument("input", help="Path to .osm, Overpass .json, or .geojson file")
    ap.add_argument("--out", default="www/tiles", help="Output directory (default: www/tiles)")
    args = ap.parse_args()

    src = Path(args.input)
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)

    ext = "".join(src.suffixes[-2:]).lower() if src.suffix.lower() == ".gz" else src.suffix.lower()
    open_fn = (lambda p: gzip.open(p, "rt", encoding="utf-8")) if src.suffix.lower() == ".gz" else (lambda p: open(p, "r", encoding="utf-8"))
    if ext in (".osm", ".xml", ".osm.gz", ".xml.gz"):
        with open_fn(src) as fh:
            roads, waters, parks, buildings = parse_osm_xml(fh)
    elif ext in (".geojson", ".geojson.gz"):
        with open_fn(src) as fh:
            roads, waters, parks, buildings = parse_geojson(json.load(fh))
    elif ext in (".json", ".json.gz"):
        with open_fn(src) as fh:
            text = fh.read()
        data = json.loads(text)
        if data.get("type") == "FeatureCollection":
            roads, waters, parks, buildings = parse_geojson(data)
        else:
            roads, waters, parks, buildings = parse_overpass_json(data)
    else:
        sys.exit(f"Unsupported file format: {ext} (use .osm, .osm.gz, .json, or .geojson)")

    buckets = defaultdict(lambda: {"roads": [], "waters": [], "parks": [], "buildings": []})
    for r in roads:
        for t in tiles_overlapping_pts(r["pts"]):
            buckets[t]["roads"].append(r)
    for w in waters:
        for t in tiles_overlapping_pts(w["pts"]):
            buckets[t]["waters"].append(w)
    for p in parks:
        for t in tiles_overlapping_pts(p["pts"]):
            buckets[t]["parks"].append(p)
    for b in buildings:
        buckets[tile_for_pts(b["pts"])]["buildings"].append(b)

    total_bytes = 0
    tile_index = []
    min_x = min_z = float("inf")
    max_x = max_z = float("-inf")

    for (tx, tz), bucket in sorted(buckets.items()):
        t_path = out_dir / f"{tx}_{tz}.bin"
        sz = write_tile(t_path, tx, tz, bucket)
        total_bytes += sz
        tile_index.append({"tx": tx, "tz": tz, "bytes": sz, "roads": len(bucket["roads"]), "buildings": len(bucket["buildings"])})
        min_x = min(min_x, tx * TILE_SIZE)
        max_x = max(max_x, (tx + 1) * TILE_SIZE)
        min_z = min(min_z, tz * TILE_SIZE)
        max_z = max(max_z, (tz + 1) * TILE_SIZE)

    anchors = []
    for name, lat, lon in NEIGHBORHOODS:
        x, z = latlon_to_xz(lat, lon)
        tx, tz = math.floor(x / TILE_SIZE), math.floor(z / TILE_SIZE)
        anchors.append({
            "name": name,
            "lat": lat,
            "lon": lon,
            "x": round(x, 1),
            "z": round(z, 1),
            "has_tile": (tx, tz) in buckets,
        })

    radar = build_radar_json(roads, waters, parks)
    (out_dir / "radar.json").write_text(json.dumps(radar, separators=(",", ":")), encoding="utf-8")

    manifest = {
        "origin": {"name": "Sakchi Golchakkar, Jamshedpur", "lat": ORIGIN_LAT, "lon": ORIGIN_LON},
        "tile_size": TILE_SIZE,
        "bounds": {
            "min_x": round(min_x, 1) if tile_index else 0,
            "max_x": round(max_x, 1) if tile_index else 0,
            "min_z": round(min_z, 1) if tile_index else 0,
            "max_z": round(max_z, 1) if tile_index else 0,
        },
        "counts": {
            "roads": len(roads),
            "waters": len(waters),
            "parks": len(parks),
            "buildings": len(buildings),
            "tiles": len(tile_index),
            "total_tile_bytes": total_bytes,
            "radar_bytes": (out_dir / "radar.json").stat().st_size,
        },
        "anchors": anchors,
        "tiles": tile_index,
        "attribution": "© OpenStreetMap contributors (ODbL)",
    }
    (out_dir / "manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")

    print(f"Baked {len(tile_index)} tiles ({total_bytes/1024:.1f} KiB) into {out_dir}")
    print(f"Features: {len(roads)} roads | {len(waters)} waters | {len(parks)} parks | {len(buildings)} buildings")
    covered = [a["name"] for a in anchors if a["has_tile"]]
    print(f"Neighborhood coverage ({len(covered)}/{len(anchors)}): {', '.join(covered)}")


if __name__ == "__main__":
    main()
