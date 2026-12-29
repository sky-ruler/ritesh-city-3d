#!/usr/bin/env python3
"""
Packs real Jamshedpur OpenStreetMap data (`export.osm`) into ONE compact binary atlas
(`www/jamshedpur.bin`, format `JPK1` v1) + lightweight city-wide vector map (`www/radar.json`).

Uses exact Sakchi Golchakkar origin (22.8046, 86.2029), +X = East, -Z = North,
matching the Rust + WebGL2 + WebAssembly driving engine coordinate system.
"""

from __future__ import annotations

import hashlib
import json
import math
import struct
import xml.etree.ElementTree as ET
from collections import defaultdict
from pathlib import Path
from typing import Dict, List, Tuple

ORIGIN_LAT = 22.8046
ORIGIN_LON = 86.2029
MLAT = 111_320.0
MLON = MLAT * math.cos(math.radians(ORIGIN_LAT))

TILE_SIZE = 512.0
# Tight Jamshedpur bounding window (meters relative to Sakchi Golchakkar): 14.4 km x 14.4 km
MIN_X, MAX_X = -6400.0, 6600.0
MIN_Z, MAX_Z = -7000.0, 6000.0

HIGHWAY_SPEC = {
    "motorway": (0, 6.8),
    "motorway_link": (0, 4.4),
    "trunk": (0, 6.6),
    "trunk_link": (0, 4.2),
    "primary": (1, 5.6),
    "primary_link": (1, 4.0),
    "secondary": (2, 4.6),
    "secondary_link": (2, 3.6),
    "tertiary": (3, 3.8),
    "tertiary_link": (3, 3.2),
    "residential": (4, 3.0),
    "unclassified": (4, 3.0),
    "living_street": (4, 2.5),
    "service": (5, 2.1),
    "road": (4, 3.0),
    "track": (5, 2.0),
    "pedestrian": (6, 2.0),
}

WATERWAY_HALF_W = {
    "river": 32.0,
    "canal": 7.5,
    "stream": 4.2,
    "drain": 2.4,
    "dam": 8.0,
    "weir": 8.0,
}

NEIGHBORHOODS = [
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


def proj(lat: float, lon: float) -> Tuple[float, float]:
    return (lon - ORIGIN_LON) * MLON, -(lat - ORIGIN_LAT) * MLAT


def in_bounds(x: float, z: float, margin: float = 250.0) -> bool:
    return (MIN_X - margin) <= x <= (MAX_X + margin) and (MIN_Z - margin) <= z <= (MAX_Z + margin)


def rdp(pts: List[Tuple[float, float]], eps: float) -> List[Tuple[float, float]]:
    if len(pts) <= 2:
        return pts
    ax, az = pts[0]
    bx, bz = pts[-1]
    dx, dz = bx - ax, bz - az
    den = math.hypot(dx, dz)
    bi, bd = 0, -1.0
    for i in range(1, len(pts) - 1):
        px, pz = pts[i]
        d = math.hypot(px - ax, pz - az) if den < 1e-6 else abs(dz * px - dx * pz + bx * az - bz * ax) / den
        if d > bd:
            bd = d
            bi = i
    if bd > eps:
        return rdp(pts[: bi + 1], eps)[:-1] + rdp(pts[bi:], eps)
    return [pts[0], pts[-1]]


def poly_area(pts: List[Tuple[float, float]]) -> float:
    s = 0.0
    n = len(pts)
    for i in range(n):
        x1, z1 = pts[i]
        x2, z2 = pts[(i + 1) % n]
        s += x1 * z2 - x2 * z1
    return abs(s) * 0.5


def is_closed(pts: List[Tuple[float, float]]) -> bool:
    return len(pts) >= 4 and math.hypot(pts[0][0] - pts[-1][0], pts[0][1] - pts[-1][1]) < 0.8


def stitch_ways(way_lists: List[List[Tuple[float, float]]]) -> List[List[Tuple[float, float]]]:
    """Stitches unordered OSM multipolygon outer way fragments into closed rings."""
    pool = [list(w) for w in way_lists if len(w) >= 2]
    rings = []
    while pool:
        cur = pool.pop(0)
        changed = True
        while changed:
            changed = False
            if is_closed(cur):
                break
            for i, w in enumerate(pool):
                if math.hypot(cur[-1][0] - w[0][0], cur[-1][1] - w[0][1]) < 2.0:
                    cur.extend(w[1:])
                    pool.pop(i)
                    changed = True
                    break
                if math.hypot(cur[-1][0] - w[-1][0], cur[-1][1] - w[-1][1]) < 2.0:
                    cur.extend(reversed(w[:-1]))
                    pool.pop(i)
                    changed = True
                    break
                if math.hypot(cur[0][0] - w[-1][0], cur[0][1] - w[-1][1]) < 2.0:
                    cur = w[:-1] + cur
                    pool.pop(i)
                    changed = True
                    break
                if math.hypot(cur[0][0] - w[0][0], cur[0][1] - w[0][1]) < 2.0:
                    cur = list(reversed(w[1:])) + cur
                    pool.pop(i)
                    changed = True
                    break
        if len(cur) >= 3:
            rings.append(cur[:-1] if is_closed(cur) else cur)
    return rings


def bldg_height(tags: Dict[str, str], area: float, wid: str) -> float:
    h_raw = tags.get("height", "")
    if h_raw:
        tok = h_raw.strip().lower().replace("m", "").split()[0]
        try:
            return max(4.0, min(60.0, float(tok)))
        except ValueError:
            pass
    lvl = tags.get("building:levels", "")
    if lvl:
        try:
            return max(4.0, min(56.0, float(lvl) * 3.4))
        except ValueError:
            pass
    b = tags.get("building", "yes")
    hv = int(hashlib.md5(wid.encode()).hexdigest()[:4], 16) / 65535.0
    if b in ("industrial", "warehouse", "manufacture"):
        return 7.5 + hv * 9.0
    if b in ("commercial", "retail", "office", "hotel", "mall", "hospital"):
        return 11.0 + hv * 18.0
    if b in ("apartments", "dormitory"):
        return 12.0 + hv * 14.0
    if area > 1200:
        return 9.5 + hv * 13.0
    if area > 350:
        return 6.5 + hv * 8.5
    return 4.5 + hv * 5.5


def bldg_style(tags: Dict[str, str]) -> int:
    b = tags.get("building", "yes")
    if b in ("commercial", "retail", "office", "hotel", "mall"):
        return 1
    if b in ("industrial", "warehouse", "manufacture"):
        return 2
    if b in ("hospital", "school", "university", "college", "civic", "public", "stadium", "temple"):
        return 3
    if b in ("apartments", "dormitory"):
        return 4
    return 0


def clip_polyline_to_tile(pts: List[Tuple[float, float]], tx: int, tz: int, margin: float = 36.0) -> List[List[Tuple[float, float]]]:
    """Splits a polyline into contiguous runs whose segment bboxes touch this tile."""
    x0, x1 = tx * TILE_SIZE - margin, (tx + 1) * TILE_SIZE + margin
    z0, z1 = tz * TILE_SIZE - margin, (tz + 1) * TILE_SIZE + margin
    runs: List[List[Tuple[float, float]]] = []
    cur: List[Tuple[float, float]] = []
    for i in range(len(pts) - 1):
        ax, az = pts[i]
        bx, bz = pts[i + 1]
        if max(ax, bx) >= x0 and min(ax, bx) <= x1 and max(az, bz) >= z0 and min(az, bz) <= z1:
            if not cur:
                cur.append((ax, az))
            cur.append((bx, bz))
        else:
            if len(cur) >= 2:
                runs.append(cur)
            cur = []
    if len(cur) >= 2:
        runs.append(cur)
    return runs


def main():
    src = Path("export.osm")
    nodes: Dict[str, Tuple[float, float]] = {}
    all_ways_pts: Dict[str, List[Tuple[float, float]]] = {}
    roads = []
    waters = []
    parks = []
    buildings = []
    radar_named_roads = []

    for _, elem in ET.iterparse(str(src), events=("end",)):
        tag = elem.tag
        if tag == "node":
            nodes[elem.attrib["id"]] = proj(float(elem.attrib["lat"]), float(elem.attrib["lon"]))
            elem.clear()
        elif tag == "way":
            wid = elem.attrib["id"]
            tags = {}
            pts = []
            for c in elem:
                if c.tag == "nd":
                    p = nodes.get(c.attrib["ref"])
                    if p:
                        pts.append(p)
                elif c.tag == "tag":
                    tags[c.attrib["k"]] = c.attrib["v"]
            if len(pts) >= 2:
                # Keep reference for water relations
                if tags.get("natural") == "water" or tags.get("waterway"):
                    all_ways_pts[wid] = pts

                any_in = any(in_bounds(x, z, 300.0) for x, z in pts)
                hw = tags.get("highway")
                if hw in HIGHWAY_SPEC and any_in:
                    cls, hw_half = HIGHWAY_SPEC[hw]
                    if "lanes" in tags:
                        try:
                            hw_half = max(hw_half, max(1, min(6, int(tags["lanes"]))) * 1.7)
                        except ValueError:
                            pass
                    flags = 0
                    if tags.get("bridge") in ("yes", "viaduct", "true"):
                        flags |= 1
                    if tags.get("oneway") in ("yes", "1", "true"):
                        flags |= 2
                    if tags.get("junction") == "roundabout":
                        flags |= 4
                    s_pts = rdp(pts, 0.9 if cls >= 4 else 0.7)
                    if len(s_pts) >= 2:
                        roads.append((cls, flags, hw_half, s_pts))
                        if tags.get("name") and cls <= 3:
                            radar_named_roads.append((tags["name"], s_pts[len(s_pts) // 2]))
                elif (tags.get("natural") == "water" or tags.get("waterway") == "riverbank") and any_in:
                    if is_closed(pts) and len(pts) >= 4:
                        ring = rdp(pts[:-1], 2.5)
                        if len(ring) >= 3 and poly_area(ring) >= 120.0:
                            waters.append((1, 0.0, ring))
                elif tags.get("waterway") in WATERWAY_HALF_W and any_in:
                    ww = tags["waterway"]
                    waters.append((0, WATERWAY_HALF_W[ww], rdp(pts, 3.0)))
                elif (tags.get("leisure") in ("park", "garden", "nature_reserve", "playground", "pitch")
                      or tags.get("landuse") in ("forest", "grass", "recreation_ground")) and any_in:
                    if len(pts) >= 4:
                        ring = rdp(pts[:-1] if is_closed(pts) else pts, 2.5)
                        if len(ring) >= 3 and poly_area(ring) >= 200.0:
                            parks.append(ring)
                elif "building" in tags and any_in and len(pts) >= 4:
                    ring = rdp(pts[:-1] if is_closed(pts) else pts, 0.8)
                    if 3 <= len(ring) <= 24:
                        area = poly_area(ring)
                        if area >= 12.0:
                            buildings.append((bldg_height(tags, area, wid), bldg_style(tags), ring))
            elem.clear()
        elif tag == "relation":
            tags = {}
            outer_refs = []
            for c in elem:
                if c.tag == "member" and c.attrib.get("type") == "way":
                    if c.attrib.get("role", "outer") in ("outer", ""):
                        outer_refs.append(c.attrib.get("ref"))
                elif c.tag == "tag":
                    tags[c.attrib["k"]] = c.attrib["v"]
            if tags.get("natural") == "water" or tags.get("waterway") == "riverbank":
                frags = [all_ways_pts[r] for r in outer_refs if r in all_ways_pts]
                for ring in stitch_ways(frags):
                    if any(in_bounds(x, z, 600.0) for x, z in ring):
                        waters.append((1, 0.0, rdp(ring, 3.5)))
            elem.clear()

    # Assign features to 512m x 512m spatial tiles
    tx_min = math.floor(MIN_X / TILE_SIZE)
    tx_max = math.floor(MAX_X / TILE_SIZE)
    tz_min = math.floor(MIN_Z / TILE_SIZE)
    tz_max = math.floor(MAX_Z / TILE_SIZE)

    tiles = defaultdict(lambda: {"roads": [], "waters": [], "parks": [], "buildings": []})

    for cls, flags, hw_half, pts in roads:
        xs = [p[0] for p in pts]; zs = [p[1] for p in pts]
        a0 = max(tx_min, math.floor((min(xs) - 20) / TILE_SIZE))
        a1 = min(tx_max, math.floor((max(xs) + 20) / TILE_SIZE))
        b0 = max(tz_min, math.floor((min(zs) - 20) / TILE_SIZE))
        b1 = min(tz_max, math.floor((max(zs) + 20) / TILE_SIZE))
        for tx in range(a0, a1 + 1):
            for tz in range(b0, b1 + 1):
                for run in clip_polyline_to_tile(pts, tx, tz, margin=24.0):
                    tiles[(tx, tz)]["roads"].append((cls, flags, hw_half, run))

    for kind, hw_half, pts in waters:
        xs = [p[0] for p in pts]; zs = [p[1] for p in pts]
        a0 = max(tx_min, math.floor((min(xs) - hw_half) / TILE_SIZE))
        a1 = min(tx_max, math.floor((max(xs) + hw_half) / TILE_SIZE))
        b0 = max(tz_min, math.floor((min(zs) - hw_half) / TILE_SIZE))
        b1 = min(tz_max, math.floor((max(zs) + hw_half) / TILE_SIZE))
        if kind == 0:
            for tx in range(a0, a1 + 1):
                for tz in range(b0, b1 + 1):
                    for run in clip_polyline_to_tile(pts, tx, tz, margin=hw_half + 30.0):
                        tiles[(tx, tz)]["waters"].append((0, hw_half, run))
        else:
            # Closed water polygon: store in each overlapped tile (if reasonable count)
            span = (a1 - a0 + 1) * (b1 - b0 + 1)
            if span <= 48:
                for tx in range(a0, a1 + 1):
                    for tz in range(b0, b1 + 1):
                        tiles[(tx, tz)]["waters"].append((1, 0.0, pts))

    for ring in parks:
        xs = [p[0] for p in ring]; zs = [p[1] for p in ring]
        a0 = max(tx_min, math.floor(min(xs) / TILE_SIZE))
        a1 = min(tx_max, math.floor(max(xs) / TILE_SIZE))
        b0 = max(tz_min, math.floor(min(zs) / TILE_SIZE))
        b1 = min(tz_max, math.floor(max(zs) / TILE_SIZE))
        if (a1 - a0 + 1) * (b1 - b0 + 1) <= 25:
            for tx in range(a0, a1 + 1):
                for tz in range(b0, b1 + 1):
                    tiles[(tx, tz)]["parks"].append(ring)

    for h, style, ring in buildings:
        cx = sum(p[0] for p in ring) / len(ring)
        cz = sum(p[1] for p in ring) / len(ring)
        tx = math.floor(cx / TILE_SIZE)
        tz = math.floor(cz / TILE_SIZE)
        if tx_min <= tx <= tx_max and tz_min <= tz <= tz_max:
            tiles[(tx, tz)]["buildings"].append((h, style, ring))

    # Write single packed binary atlas `www/jamshedpur.bin` (`JPK1` v1)
    sorted_keys = sorted(tiles.keys())
    chunks = []
    for tx, tz in sorted_keys:
        b = tiles[(tx, tz)]
        cb = bytearray()
        cb += struct.pack(
            "<HHHH",
            min(len(b["roads"]), 65535),
            min(len(b["waters"]), 65535),
            min(len(b["parks"]), 65535),
            min(len(b["buildings"]), 65535),
        )
        # Coordinates are exact i32 decimeters (world-relative, zero clamping spikes!)
        for cls, flags, hw_half, run in b["roads"][:65535]:
            cb += struct.pack("<BBHH", cls, flags, int(round(hw_half * 10)), len(run))
            for x, z in run:
                cb += struct.pack("<ii", int(round(x * 10)), int(round(z * 10)))
        for kind, hw_half, pts in b["waters"][:65535]:
            cb += struct.pack("<BBHH", kind, 0, int(round(hw_half * 10)), len(pts))
            for x, z in pts:
                cb += struct.pack("<ii", int(round(x * 10)), int(round(z * 10)))
        for ring in b["parks"][:65535]:
            cb += struct.pack("<H", len(ring))
            for x, z in ring:
                cb += struct.pack("<ii", int(round(x * 10)), int(round(z * 10)))
        for h, style, ring in b["buildings"][:65535]:
            cb += struct.pack("<HBB", int(round(h * 10)), style, len(ring))
            for x, z in ring:
                cb += struct.pack("<ii", int(round(x * 10)), int(round(z * 10)))
        chunks.append((tx, tz, bytes(cb)))

    # Directory table: magic(4) + ver(u16) + tile_size(u16) + tile_count(u32) + entries[tx:i16, tz:i16, offset:u32, length:u32]
    header_size = 12 + len(chunks) * 12
    out = bytearray()
    out += struct.pack("<4sHHI", b"JPK1", 1, int(TILE_SIZE), len(chunks))
    offset = header_size
    for tx, tz, data in chunks:
        out += struct.pack("<hhII", tx, tz, offset, len(data))
        offset += len(data)
    for _, _, data in chunks:
        out += data

    Path("www/jamshedpur.bin").write_bytes(out)

    # Compact full-city vector map (`www/radar.json`) for GTA GPS map
    r_roads = []
    for cls, flags, _, pts in roads:
        if cls <= 3:
            sp = rdp(pts, 10.0)
            if len(sp) >= 2:
                r_roads.append([cls, flags, [[round(x), round(z)] for x, z in sp]])
    # Also sample every residential street subtly for rich true Jamshedpur detail on radar!
    r_local = []
    for cls, flags, _, pts in roads:
        if cls == 4:
            sp = rdp(pts, 16.0)
            if len(sp) >= 2:
                r_local.append([[round(x), round(z)] for x, z in sp])

    r_waters = []
    for kind, hw_half, pts in waters:
        sp = rdp(pts, 18.0)
        if len(sp) >= 2:
            r_waters.append([kind, round(hw_half), [[round(x), round(z)] for x, z in sp]])

    r_parks = []
    for ring in parks:
        if poly_area(ring) >= 5000.0:
            sp = rdp(ring, 14.0)
            if len(sp) >= 3:
                r_parks.append([[round(x), round(z)] for x, z in sp])

    anchors = []
    for name, lat, lon in NEIGHBORHOODS:
        x, z = proj(lat, lon)
        anchors.append({"name": name, "x": round(x, 1), "z": round(z, 1)})

    radar = {
        "bounds": [int(MIN_X), int(MAX_X), int(MIN_Z), int(MAX_Z)],
        "anchors": anchors,
        "roads": r_roads,
        "local": r_local,
        "waters": r_waters,
        "parks": r_parks,
        "attribution": "© OpenStreetMap contributors (ODbL)",
    }
    Path("www/radar.json").write_text(json.dumps(radar, separators=(",", ":")), encoding="utf-8")

    print(f"Packed www/jamshedpur.bin: {len(chunks)} tiles, {len(out)/1024:.1f} KiB raw")
    print(f"Wrote www/radar.json: {Path('www/radar.json').stat().st_size/1024:.1f} KiB raw")
    print(f"Totals: {len(roads)} roads | {len(waters)} waters | {len(parks)} parks | {len(buildings)} buildings")
    print(f"Local radar lanes: {len(r_local)} | Main radar roads: {len(r_roads)}")


if __name__ == "__main__":
    main()
