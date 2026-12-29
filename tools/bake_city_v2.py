#!/usr/bin/env python3
"""
RITESH.CITY v2 Baker — Real Max-Detail Jamshedpur 3D Clone
Merges:
  - data_raw/dem_z12.npz          (AWS Terrarium 30m DEM -> real Dalma Hills + river valleys)
  - data_raw/buildings.parquet    (217,233 real Overture 2026-12-16.0 footprints!)
  - data_raw/land_use.parquet     (Tata Steel industrial, parks, golf, schools, hospitals, rail)
  - data_raw/land_cover.parquet   (forest, shrub, crop, grass, urban, barren)
  - data_raw/water.parquet        (additional waterbodies)
  - data_raw/infrastructure.parquet (water towers, power towers, airport taxiways)
  - data_raw/places.parquet       (9,590 real Jamshedpur POIs: schools, hospitals, malls, stations, stadiums)
  - export.osm                    (12,261 real OSM roads, roundabouts, bridges, Dimna Dam walls, Subarnarekha/Kharkai)

Outputs:
  - www/terrain.bin               (JTRN v1: 193x193 height + landcover grid over 20km x 23.5km)
  - www/chunks/t_<tx>_<tz>.bin    (JPK2 v2: 512m x 512m quantized i16 streamed tiles)
  - www/skyline.bin               (JSKY v1: far-field skyline silhouettes across Jamshedpur)
  - www/radar.json                (city vector map + categorized real Jamshedpur POIs)
"""

from __future__ import annotations

import json
import math
import shutil
import struct
import time
import xml.etree.ElementTree as ET
from collections import defaultdict
from pathlib import Path
from typing import List, Tuple

import duckdb
import numpy as np

ROOT = Path(__file__).resolve().parent.parent
RAW = ROOT / "data_raw"
WWW = ROOT / "www"
CHUNKS_DIR = WWW / "chunks"

ORIGIN_LAT = 22.8046
ORIGIN_LON = 86.2029
MLAT = 111_320.0
MLON = MLAT * math.cos(math.radians(ORIGIN_LAT))

TILE_SIZE = 512.0
CITY_MIN_X, CITY_MAX_X = -6400.0, 6600.0
CITY_MIN_Z, CITY_MAX_Z = -7000.0, 6000.0

# Wider terrain grid so real Dalma Hills massif rises north of Dimna Lake
TERR_N = 193
TERR_MIN_X, TERR_MAX_X = -10000.0, 10000.0
TERR_MIN_Z, TERR_MAX_Z = -13500.0, 10000.0
SAKCHI_ELEV_M = 149.0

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
    "river": 34.0,
    "canal": 7.5,
    "stream": 4.5,
    "drain": 2.4,
}

NEIGHBORHOODS = [
    ("Sakchi", 22.8046, 86.2029),
    ("Bistupur", 22.7925, 86.1842),
    ("Mango", 22.8285, 86.2125),
    ("Dimna", 22.8435, 86.2315),
    ("Dimna Lake", 22.8595, 86.2455),
    ("Dimna Dam", 22.8489, 86.2495),
    ("Telco", 22.7735, 86.2495),
    ("Adityapur", 22.7850, 86.1535),
    ("Jubilee Park", 22.8095, 86.1910),
    ("Kadma", 22.7890, 86.1665),
    ("Sonari", 22.8130, 86.1685),
    ("Marine Drive", 22.8195, 86.1695),
    ("Mango Bridge", 22.8170, 86.2095),
    ("Adityapur Toll Bridge", 22.7970, 86.1595),
    ("Tata Steel Works", 22.7875, 86.2010),
    ("Tatanagar Jn", 22.7684, 86.2009),
    ("JRD Sports Complex", 22.8230, 86.1714),
    ("XLRI", 22.8139, 86.1910),
    ("RVS Academy", 22.84379, 86.23213),
    ("DAV Bistupur", 22.79721, 86.17662),
    ("DAV Patel Nagar", 22.80722, 86.21726),
    ("RVS Courtyard", 22.84423, 86.23255),
    ("DAV Heritage", 22.79722, 86.17701),
]


def ll_to_xz(lat: float, lon: float) -> Tuple[float, float]:
    return (lon - ORIGIN_LON) * MLON, -(lat - ORIGIN_LAT) * MLAT


def simplify_rdp(pts: List[Tuple[float, float]], eps: float) -> List[Tuple[float, float]]:
    if len(pts) <= 2:
        return pts
    keep = [False] * len(pts)
    keep[0] = keep[-1] = True
    stack = [(0, len(pts) - 1)]
    eps2 = eps * eps
    while stack:
        i0, i1 = stack.pop()
        if i1 <= i0 + 1:
            continue
        ax, az = pts[i0]
        bx, bz = pts[i1]
        dx, dz = bx - ax, bz - az
        l2 = dx * dx + dz * dz
        best_i = -1
        best_d2 = eps2
        for i in range(i0 + 1, i1):
            px, pz = pts[i]
            if l2 < 1e-6:
                d2 = (px - ax) ** 2 + (pz - az) ** 2
            else:
                t = max(0.0, min(1.0, ((px - ax) * dx + (pz - az) * dz) / l2))
                qx, qz = ax + dx * t, az + dz * t
                d2 = (px - qx) ** 2 + (pz - qz) ** 2
            if d2 > best_d2:
                best_d2 = d2
                best_i = i
        if best_i >= 0:
            keep[best_i] = True
            stack.append((i0, best_i))
            stack.append((best_i, i1))
    return [pts[i] for i in range(len(pts)) if keep[i]]


def simplify_closed(pts: List[Tuple[float, float]], eps: float, max_pts: int) -> List[Tuple[float, float]]:
    if len(pts) >= 2 and abs(pts[0][0] - pts[-1][0]) < 0.05 and abs(pts[0][1] - pts[-1][1]) < 0.05:
        pts = pts[:-1]
    if len(pts) <= 3:
        return pts
    out = simplify_rdp(pts + [pts[0]], eps)
    if len(out) >= 2:
        out = out[:-1]
    # Enforce max vertex count by taking evenly spaced vertices if needed
    if len(out) > max_pts:
        step = len(out) / max_pts
        out = [out[int(i * step)] for i in range(max_pts)]
    return out


def parse_wkb_geoms(buf: bytes) -> List[Tuple[str, List[Tuple[float, float]]]]:
    """Minimal fast pure-Python WKB reader returning list of (kind, [(lon, lat), ...])."""
    if not buf:
        return []
    out: List[Tuple[str, List[Tuple[float, float]]]] = []

    def read_geom(pos: int) -> int:
        bo = buf[pos]
        end = "<" if bo == 1 else ">"
        gtype = struct.unpack_from(end + "I", buf, pos + 1)[0]
        pos += 5
        has_srid = bool(gtype & 0x20000000)
        if has_srid:
            pos += 4
        btype = gtype & 0xFF
        if btype == 2:  # LineString
            n = struct.unpack_from(end + "I", buf, pos)[0]
            pos += 4
            vals = struct.unpack_from(end + f"{n * 2}d", buf, pos)
            pos += n * 16
            out.append(("line", [(vals[i], vals[i + 1]) for i in range(0, len(vals), 2)]))
        elif btype == 3:  # Polygon (outer ring + skip holes)
            nrings = struct.unpack_from(end + "I", buf, pos)[0]
            pos += 4
            for r_i in range(nrings):
                n = struct.unpack_from(end + "I", buf, pos)[0]
                pos += 4
                if r_i == 0:
                    vals = struct.unpack_from(end + f"{n * 2}d", buf, pos)
                    out.append(("poly", [(vals[i], vals[i + 1]) for i in range(0, len(vals), 2)]))
                pos += n * 16
        elif btype in (4, 5, 6, 7):  # Multi* / Collection
            cnt = struct.unpack_from(end + "I", buf, pos)[0]
            pos += 4
            for _ in range(cnt):
                pos = read_geom(pos)
        return pos

    try:
        read_geom(0)
    except Exception:
        return []
    return out


def poly_area(pts: List[Tuple[float, float]]) -> float:
    s = 0.0
    n = len(pts)
    for i in range(n):
        x1, z1 = pts[i]
        x2, z2 = pts[(i + 1) % n]
        s += x1 * z2 - x2 * z1
    return abs(s) * 0.5


def point_in_poly_xz(x: float, z: float, poly: List[Tuple[float, float]]) -> bool:
    inside = False
    n = len(poly)
    j = n - 1
    for i in range(n):
        xi, zi = poly[i]
        xj, zj = poly[j]
        if ((zi > z) != (zj > z)) and (x < (xj - xi) * (z - zi) / (zj - zi + 1e-12) + xi):
            inside = not inside
        j = i
    return inside


def build_terrain(con: duckdb.DuckDBPyConnection) -> np.ndarray:
    print("[1/5] Building real Jamshedpur + Dalma Hills terrain.bin ...", flush=True)
    d = np.load(RAW / "dem_z12.npz")
    elev_dem = d["elev"]
    z = int(d["z"])
    x0_t = int(d["x0"])
    y0_t = int(d["y0"])
    n_tiles = 1 << z
    h_px, w_px = elev_dem.shape

    # Sample raw elevations onto TERR_N x TERR_N grid
    xs = np.linspace(TERR_MIN_X, TERR_MAX_X, TERR_N)
    zs = np.linspace(TERR_MIN_Z, TERR_MAX_Z, TERR_N)
    elev = np.zeros((TERR_N, TERR_N), dtype=np.float32)
    for iz, wz in enumerate(zs):
        lat = ORIGIN_LAT - wz / MLAT
        r = math.radians(lat)
        fy = (1.0 - math.log(math.tan(r) + 1.0 / math.cos(r)) / math.pi) / 2.0 * n_tiles
        py = max(0, min(h_px - 1, int((fy - y0_t) * 256.0)))
        for ix, wx in enumerate(xs):
            lon = ORIGIN_LON + wx / MLON
            fx = (lon + 180.0) / 360.0 * n_tiles
            px = max(0, min(w_px - 1, int((fx - x0_t) * 256.0)))
            v = float(elev_dem[py, px])
            # Clamp rare SRTM glitch spikes
            elev[iz, ix] = max(125.0, min(820.0, v))

    # Smooth gently (3x3 box pass twice) so urban driving feels silk-smooth while keeping Dalma bold
    for _ in range(2):
        padded = np.pad(elev, 1, mode="edge")
        elev = (
            padded[0:-2, 0:-2] + padded[0:-2, 1:-1] + padded[0:-2, 2:]
            + padded[1:-1, 0:-2] + padded[1:-1, 1:-1] * 2.0 + padded[1:-1, 2:]
            + padded[2:, 0:-2] + padded[2:, 1:-1] + padded[2:, 2:]
        ) / 10.0

    # Convert to engine local Y meters: keep urban plain gently rolling around 0..16m
    # while Dalma Hills (> 185m raw) climb boldly into dramatic 3D mountain peaks!
    rel = elev - SAKCHI_ELEV_M
    h_out = np.where(rel <= 34.0, rel * 0.28, 34.0 * 0.28 + (rel - 34.0) * 0.65).astype(np.float32)

    # Gently level city driving basin near rivers so bridges/water sit naturally below roads
    cell_x = (TERR_MAX_X - TERR_MIN_X) / (TERR_N - 1)
    cell_z = (TERR_MAX_Z - TERR_MIN_Z) / (TERR_N - 1)
    for iz, wz in enumerate(zs):
        for ix, wx in enumerate(xs):
            # Inside main city basin, clamp floor above -2.8m and keep Sakchi near 0.0m
            if CITY_MIN_X <= wx <= CITY_MAX_X and CITY_MIN_Z <= wz <= CITY_MAX_Z:
                d_sak = math.hypot(wx, wz)
                sak_blend = max(0.0, 1.0 - d_sak / 650.0)
                h_out[iz, ix] = h_out[iz, ix] * (1.0 - sak_blend * 0.85)
                h_out[iz, ix] = max(-3.2, min(26.0, h_out[iz, ix]))

    # Build landcover/landuse ID grid (0=soil/plain, 1=forest, 2=grass/park, 3=urban, 4=industrial, 5=crop, 6=water)
    lc = np.zeros((TERR_N, TERR_N), dtype=np.uint8)

    def paint_polys(rows, code_fn):
        for val, wkb in rows:
            code = code_fn(val)
            if code is None:
                continue
            for kind, ll_pts in parse_wkb_geoms(wkb):
                if kind != "poly" or len(ll_pts) < 3:
                    continue
                pts = [ll_to_xz(la, lo) for lo, la in ll_pts]
                bx0 = max(TERR_MIN_X, min(p[0] for p in pts))
                bx1 = min(TERR_MAX_X, max(p[0] for p in pts))
                bz0 = max(TERR_MIN_Z, min(p[1] for p in pts))
                bz1 = min(TERR_MAX_Z, max(p[1] for p in pts))
                if bx1 < bx0 or bz1 < bz0:
                    continue
                ix0 = max(0, int((bx0 - TERR_MIN_X) / cell_x))
                ix1 = min(TERR_N - 1, int((bx1 - TERR_MIN_X) / cell_x) + 1)
                iz0 = max(0, int((bz0 - TERR_MIN_Z) / cell_z))
                iz1 = min(TERR_N - 1, int((bz1 - TERR_MIN_Z) / cell_z) + 1)
                for iz in range(iz0, iz1 + 1):
                    wz = TERR_MIN_Z + iz * cell_z
                    for ix in range(ix0, ix1 + 1):
                        wx = TERR_MIN_X + ix * cell_x
                        if point_in_poly_xz(wx, wz, pts):
                            lc[iz, ix] = code

    lc_rows = con.execute("SELECT subtype, geom_wkb FROM read_parquet('data_raw/land_cover.parquet')").fetchall()
    paint_polys(lc_rows, lambda s: {
        "forest": 1, "shrub": 1, "grass": 2, "crop": 5, "urban": 3, "barren": 0,
    }.get(s))

    lu_rows = con.execute("SELECT class, geom_wkb FROM read_parquet('data_raw/land_use.parquet')").fetchall()
    paint_polys(lu_rows, lambda c: {
        "industrial": 4, "quarry": 4, "railway": 4,
        "residential": 3, "commercial": 3, "school": 2, "college": 2, "hospital": 3,
        "park": 2, "pitch": 2, "recreation_ground": 2, "playground": 2, "golf_course": 2, "grass": 2,
    }.get(c))

    # Paint hills north of Dimna as lush Dalma forest
    for iz in range(TERR_N):
        for ix in range(TERR_N):
            if h_out[iz, ix] > 28.0:
                lc[iz, ix] = 1

    # Write JTRN v1 binary: magic(4) ver(u16) n(u16) bounds(4xf32) + heights(n*n*i16 in 0.05m) + lc(n*n*u8)
    hq = np.clip(np.round(h_out * 20.0), -32767, 32767).astype("<i2")
    out = bytearray()
    out += struct.pack("<4sHH4f", b"JTRN", 1, TERR_N, TERR_MIN_X, TERR_MAX_X, TERR_MIN_Z, TERR_MAX_Z)
    out += hq.tobytes()
    out += lc.tobytes()
    (WWW / "terrain.bin").write_bytes(out)
    print(
        f"    terrain.bin: {len(out)/1024:.1f} KiB  h_range=[{h_out.min():.1f}m, {h_out.max():.1f}m]",
        flush=True,
    )
    return h_out


def sample_h(h_out: np.ndarray, wx: float, wz: float) -> float:
    fx = (wx - TERR_MIN_X) / (TERR_MAX_X - TERR_MIN_X) * (TERR_N - 1)
    fz = (wz - TERR_MIN_Z) / (TERR_MAX_Z - TERR_MIN_Z) * (TERR_N - 1)
    fx = max(0.0, min(TERR_N - 1.001, fx))
    fz = max(0.0, min(TERR_N - 1.001, fz))
    ix, iz = int(fx), int(fz)
    tx, tz = fx - ix, fz - iz
    h00 = h_out[iz, ix]
    h10 = h_out[iz, ix + 1]
    h01 = h_out[iz + 1, ix]
    h11 = h_out[iz + 1, ix + 1]
    return float((h00 * (1 - tx) + h10 * tx) * (1 - tz) + (h01 * (1 - tx) + h11 * tx) * tz)


def parse_osm():
    print("[2/5] Parsing export.osm (roads, bridges, rivers, Dimna Dam, parks) ...", flush=True)
    tree = ET.parse(ROOT / "export.osm")
    root = tree.getroot()
    nodes = {}
    way_nodes = {}
    roads = []
    waters = []
    dams = []
    parks = []
    for el in root:
        tag = el.tag
        if tag == "node":
            nodes[el.attrib["id"]] = ll_to_xz(float(el.attrib["lat"]), float(el.attrib["lon"]))
        elif tag == "way":
            wid = el.attrib["id"]
            nds = [c.attrib["ref"] for c in el if c.tag == "nd"]
            way_nodes[wid] = nds
            tags = {c.attrib["k"]: c.attrib["v"] for c in el if c.tag == "tag"}
            pts = [nodes[nid] for nid in nds if nid in nodes]
            if len(pts) < 2:
                continue
            hw = tags.get("highway")
            if hw in HIGHWAY_SPEC:
                cls, hw_m = HIGHWAY_SPEC[hw]
                flags = 0
                if tags.get("bridge") in ("yes", "viaduct", "1"):
                    flags |= 1
                if tags.get("oneway") in ("yes", "1", "true"):
                    flags |= 2
                if tags.get("junction") == "roundabout":
                    flags |= 4
                roads.append((cls, flags, hw_m, simplify_rdp(pts, 1.4)))
                continue
            ww = tags.get("waterway")
            if ww in ("dam", "weir") and len(pts) >= 3:
                dams.append((1 if ww == "dam" else 0, simplify_closed(pts, 1.0, 28)))
                continue
            if ww in WATERWAY_HALF_W:
                waters.append((0, WATERWAY_HALF_W[ww], simplify_rdp(pts, 3.0)))
                continue
            if tags.get("natural") == "water" and len(pts) >= 3:
                waters.append((1, 0.0, simplify_closed(pts, 2.5, 64)))
                continue
            if tags.get("leisure") in ("park", "garden", "pitch") and len(pts) >= 3:
                parks.append(simplify_closed(pts, 2.0, 48))

    # Stitch water relations (Subarnarekha / Dimna Lake multipolygons)
    for el in root:
        if el.tag != "relation":
            continue
        tags = {c.attrib["k"]: c.attrib["v"] for c in el if c.tag == "tag"}
        if tags.get("natural") != "water":
            continue
        outers = [c.attrib["ref"] for c in el if c.tag == "member" and c.attrib.get("type") == "way" and c.attrib.get("role") in ("outer", "")]
        segs = [way_nodes[w] for w in outers if w in way_nodes and len(way_nodes[w]) >= 2]
        while segs:
            chain = list(segs.pop(0))
            changed = True
            while changed and chain[0] != chain[-1]:
                changed = False
                for i, s in enumerate(segs):
                    if s[0] == chain[-1]:
                        chain.extend(s[1:])
                        segs.pop(i)
                        changed = True
                        break
                    elif s[-1] == chain[-1]:
                        chain.extend(reversed(s[:-1]))
                        segs.pop(i)
                        changed = True
                        break
            pts = [nodes[nid] for nid in chain if nid in nodes]
            if len(pts) >= 3:
                waters.append((1, 0.0, simplify_closed(pts, 3.5, 96)))

    print(
        f"    OSM: {len(roads):,} roads, {len(waters):,} waters, {len(dams)} dams/weirs, {len(parks)} parks",
        flush=True,
    )
    return roads, waters, dams, parks


def classify_bldg(subtype: str | None, bclass: str | None, area: float, dist_cbd: float, h_raw: float | None, floors: int | None) -> tuple[float, int, int]:
    """Return (height_m, style_byte, roof_shape)."""
    style = 0
    roof = 0
    if bclass in ("industrial", "warehouse", "factory", "hangar") or subtype == "industrial":
        style = 2
        roof = 2
    elif bclass in ("school", "university", "college") or subtype == "education":
        style = 3
        roof = 1
    elif bclass in ("hospital", "clinic") or subtype == "medical":
        style = 4
        roof = 0
    elif bclass in ("temple", "church", "mosque", "gurudwara", "chapel") or subtype == "religious":
        style = 5
        roof = 2
    elif bclass in ("stadium",) or subtype == "entertainment":
        style = 7
        roof = 0
    elif bclass in ("apartments", "dormitory"):
        style = 6
        roof = 0
    elif bclass in ("commercial", "retail", "hotel", "office") or subtype == "commercial":
        style = 1
        roof = 0
    else:
        # Infer realistic Jamshedpur mix: Bistupur/Sakchi CBD taller commercial, colonies 1-3 floor homes
        if dist_cbd < 900.0 and area > 220.0:
            style = 1
        elif area > 380.0 and dist_cbd < 2800.0:
            style = 6
        elif area > 900.0:
            style = 2
            roof = 2
        else:
            style = 0
            roof = 1 if (area < 95.0) else 0

    if h_raw is not None and h_raw >= 2.5:
        h = float(h_raw)
    elif floors is not None and floors >= 1:
        h = float(floors) * 3.4 + 1.2
    else:
        # Deterministic realistic height variation
        if style == 2:
            h = 9.0 + min(14.0, math.sqrt(area) * 0.28)
        elif style == 3:
            h = 10.5 if area > 400 else 7.8
        elif style == 4:
            h = 14.0 if area > 500 else 9.5
        elif style == 5:
            h = 11.5
        elif style == 6:
            h = 14.0 + (hash(int(area * 10)) % 5) * 3.2
        elif style == 7:
            h = 15.0
        elif style == 1:
            cbd_boost = max(0.0, 1.0 - dist_cbd / 1400.0) * 14.0
            h = 8.5 + cbd_boost + min(14.0, math.sqrt(area) * 0.35)
        else:
            h = 4.2 + (int(area * 7) % 4) * 2.2
    return max(3.5, min(68.0, h)), style, roof


def main() -> None:
    t0 = time.time()
    con = duckdb.connect()
    h_out = build_terrain(con)
    roads, waters, dams, parks = parse_osm()

    # Merge additional Overture land_use parks/pitches/railways/golf courses
    print("[3/5] Merging Overture land_use, water, infrastructure & 217k real buildings ...", flush=True)
    lu_extra = con.execute("SELECT class, geom_wkb FROM read_parquet('data_raw/land_use.parquet')").fetchall()
    for cls, wkb in lu_extra:
        if cls in ("park", "golf_course", "recreation_ground", "pitch", "playground"):
            for kind, ll_pts in parse_wkb_geoms(wkb):
                if kind == "poly" and len(ll_pts) >= 3:
                    pts = [ll_to_xz(la, lo) for lo, la in ll_pts]
                    parks.append(simplify_closed(pts, 3.0, 36))

    # Towers (water towers + power towers) for real Jamshedpur skyline authenticity
    towers = []
    inf_rows = con.execute("SELECT class, geom_wkb FROM read_parquet('data_raw/infrastructure.parquet') WHERE class IN ('water_tower','power_tower')").fetchall()
    for cls, wkb in inf_rows:
        # Point WKB: byte_order(1) type(4) x(8) y(8)
        if not wkb or len(wkb) < 21:
            continue
        bo = "<" if wkb[0] == 1 else ">"
        gtype = struct.unpack_from(bo + "I", wkb, 1)[0]
        if (gtype & 0xFF) == 1:
            lon, lat = struct.unpack_from(bo + "2d", wkb, 5)
            wx, wz = ll_to_xz(lat, lon)
            if CITY_MIN_X <= wx <= CITY_MAX_X and CITY_MIN_Z <= wz <= CITY_MAX_Z:
                towers.append((wx, wz, 1 if cls == "water_tower" else 0))

    # Buckets keyed by (tx, tz) tile index
    tile_roads = defaultdict(list)
    tile_waters = defaultdict(list)
    tile_dams = defaultdict(list)
    tile_parks = defaultdict(list)
    tile_bldgs = defaultdict(list)
    tile_towers = defaultdict(list)
    skyline = []

    def tiles_for_pts(pts):
        xs = [p[0] for p in pts]
        zs = [p[1] for p in pts]
        tx0 = math.floor(max(CITY_MIN_X, min(xs)) / TILE_SIZE)
        tx1 = math.floor(min(CITY_MAX_X, max(xs)) / TILE_SIZE)
        tz0 = math.floor(max(CITY_MIN_Z, min(zs)) / TILE_SIZE)
        tz1 = math.floor(min(CITY_MAX_Z, max(zs)) / TILE_SIZE)
        for tx in range(tx0, tx1 + 1):
            for tz in range(tz0, tz1 + 1):
                yield (tx, tz)

    for r in roads:
        pts = r[3]
        if max(p[0] for p in pts) < CITY_MIN_X or min(p[0] for p in pts) > CITY_MAX_X:
            continue
        if max(p[1] for p in pts) < CITY_MIN_Z or min(p[1] for p in pts) > CITY_MAX_Z:
            continue
        for key in tiles_for_pts(pts):
            tile_roads[key].append(r)

    for w in waters:
        pts = w[2]
        if max(p[0] for p in pts) < CITY_MIN_X or min(p[0] for p in pts) > CITY_MAX_X:
            continue
        if max(p[1] for p in pts) < CITY_MIN_Z or min(p[1] for p in pts) > CITY_MAX_Z:
            continue
        for key in tiles_for_pts(pts):
            tile_waters[key].append(w)

    for dm in dams:
        for key in tiles_for_pts(dm[1]):
            tile_dams[key].append(dm)

    for pk in parks:
        if max(p[0] for p in pk) < CITY_MIN_X or min(p[0] for p in pk) > CITY_MAX_X:
            continue
        if max(p[1] for p in pk) < CITY_MIN_Z or min(p[1] for p in pk) > CITY_MAX_Z:
            continue
        for key in tiles_for_pts(pk):
            tile_parks[key].append(pk)

    for wx, wz, tkind in towers:
        tile_towers[(math.floor(wx / TILE_SIZE), math.floor(wz / TILE_SIZE))].append((wx, wz, tkind))

    # Stream all 217k real Overture buildings from Parquet cleanly
    b_rows = con.execute("""
        SELECT subtype, class, height, num_floors, geom_wkb
        FROM read_parquet('data_raw/buildings.parquet')
    """).fetchall()
    bldg_kept = 0
    for subtype, bclass, h_raw, floors, wkb in b_rows:
        geoms = parse_wkb_geoms(wkb)
        if not geoms:
            continue
        kind, ll_pts = geoms[0]
        if kind != "poly" or len(ll_pts) < 3:
            continue
        pts = [ll_to_xz(la, lo) for lo, la in ll_pts]
        pts = simplify_closed(pts, 0.75, 10)
        if len(pts) < 3:
            continue
        cx = sum(p[0] for p in pts) / len(pts)
        cz = sum(p[1] for p in pts) / len(pts)
        if not (CITY_MIN_X <= cx <= CITY_MAX_X and CITY_MIN_Z <= cz <= CITY_MAX_Z):
            continue
        area = poly_area(pts)
        if area < 9.0:
            continue
        dist_bist = min(math.hypot(cx - 0.0, cz - 0.0), math.hypot(cx + 1919.0, cz - 1347.0))
        h_m, style, roof = classify_bldg(subtype, bclass, area, dist_bist, h_raw, floors)
        key = (math.floor(cx / TILE_SIZE), math.floor(cz / TILE_SIZE))
        tile_bldgs[key].append((h_m, style, roof, pts))
        bldg_kept += 1

        # Add prominent/tall buildings to far-field city skyline (JSKY)
        if h_m >= 12.0 or area >= 280.0:
            xs = [p[0] for p in pts]
            zs = [p[1] for p in pts]
            sx = max(4.0, min(140.0, max(xs) - min(xs)))
            sz = max(4.0, min(140.0, max(zs) - min(zs)))
            sy = sample_h(h_out, cx, cz)
            skyline.append((cx, sy, cz, sx, h_m, sz, style))

    # Cap skyline to keep file super compact (~180 KB)
    skyline.sort(key=lambda b: -(b[3] * b[5] * b[4]))
    skyline = skyline[:9000]
    sky_buf = bytearray(struct.pack("<4sHI", b"JSKY", 1, len(skyline)))
    for cx, sy, cz, sx, h_m, sz, style in skyline:
        sky_buf += struct.pack("<hhhHHBB", int(cx), int(sy * 4), int(cz), int(sx * 2), int(sz * 2), int(h_m * 2), style)
    (WWW / "skyline.bin").write_bytes(sky_buf)
    print(f"    skyline.bin: {len(skyline):,} far silhouettes ({len(sky_buf)/1024:.1f} KiB)", flush=True)

    # Write JPK2 v2 per-tile chunks into www/chunks/
    print(f"[4/5] Writing quantized JPK2 v2 chunks for {bldg_kept:,} real buildings ...", flush=True)
    if CHUNKS_DIR.exists():
        shutil.rmtree(CHUNKS_DIR)
    CHUNKS_DIR.mkdir(parents=True, exist_ok=True)

    all_keys = sorted(set(tile_roads) | set(tile_waters) | set(tile_dams) | set(tile_parks) | set(tile_bldgs) | set(tile_towers))
    total_bytes = 0
    manifest_tiles = []

    def q16(val: float, origin: float) -> int:
        return max(-32760, min(32760, int(round((val - origin) * 50.0))))

    def clip_pt(x: float, z: float, ox: float, oz: float) -> Tuple[int, int]:
        return q16(x, ox), q16(z, oz)

    for tx, tz in all_keys:
        ox = (tx + 0.5) * TILE_SIZE
        oz = (tz + 0.5) * TILE_SIZE
        rs = tile_roads.get((tx, tz), [])
        ws = tile_waters.get((tx, tz), [])
        ds = tile_dams.get((tx, tz), [])
        ps = tile_parks.get((tx, tz), [])
        bs = tile_bldgs.get((tx, tz), [])
        tw = tile_towers.get((tx, tz), [])

        # Cap single-tile extremes while preserving all key roads & buildings
        if len(bs) > 2600:
            bs = bs[:2600]

        buf = bytearray(struct.pack("<4sHHHHHHH", b"JPK2", 2, len(rs), len(ws), len(ds), len(ps), len(bs), len(tw)))
        for cls, flags, hw_m, pts in rs:
            # Clamp polyline coords comfortably inside i16 range (clip far vertices to +/-620m)
            clipped = [(max(ox - 620.0, min(ox + 620.0, x)), max(oz - 620.0, min(oz + 620.0, z))) for x, z in pts]
            buf += struct.pack("<BBBBH", cls, flags, min(255, int(round(hw_m * 10))), 0, len(clipped))
            for x, z in clipped:
                qx, qz = clip_pt(x, z, ox, oz)
                buf += struct.pack("<hh", qx, qz)
        for kind, hw_m, pts in ws:
            clipped = [(max(ox - 640.0, min(ox + 640.0, x)), max(oz - 640.0, min(oz + 640.0, z))) for x, z in pts]
            buf += struct.pack("<BBHH", kind, 0, min(65535, int(round(hw_m * 10))), len(clipped))
            for x, z in clipped:
                qx, qz = clip_pt(x, z, ox, oz)
                buf += struct.pack("<hh", qx, qz)
        for kind, pts in ds:
            buf += struct.pack("<BB", kind, len(pts))
            for x, z in pts:
                qx, qz = clip_pt(x, z, ox, oz)
                buf += struct.pack("<hh", qx, qz)
        for pts in ps:
            clipped = [(max(ox - 640.0, min(ox + 640.0, x)), max(oz - 640.0, min(oz + 640.0, z))) for x, z in pts]
            buf += struct.pack("<H", len(clipped))
            for x, z in clipped:
                qx, qz = clip_pt(x, z, ox, oz)
                buf += struct.pack("<hh", qx, qz)
        for h_m, style, roof, pts in bs:
            h_q = max(4, min(255, int(round(h_m * 2.0))))
            buf += struct.pack("<BBBB", h_q, style, roof, len(pts))
            for x, z in pts:
                qx, qz = clip_pt(x, z, ox, oz)
                buf += struct.pack("<hh", qx, qz)
        for wx, wz, tkind in tw:
            qx, qz = clip_pt(wx, wz, ox, oz)
            buf += struct.pack("<hhB", qx, qz, tkind)

        fp = CHUNKS_DIR / f"t_{tx}_{tz}.bin"
        fp.write_bytes(buf)
        total_bytes += len(buf)
        manifest_tiles.append([tx, tz])

    print(
        f"    chunks/: {len(all_keys)} JPK2 tiles, {total_bytes/(1024*1024):.2f} MB raw "
        f"(avg {total_bytes/max(1,len(all_keys))/1024:.1f} KiB/tile)",
        flush=True,
    )

    # Write upgraded www/radar.json with categorized real Jamshedpur POIs
    print("[5/5] Writing upgraded www/radar.json with schools, hospitals, malls & stadiums ...", flush=True)
    main_roads = []
    local_roads = []
    for cls, flags, _hw, pts in roads:
        if cls <= 3:
            main_roads.append([cls, flags, [[int(x), int(z)] for x, z in simplify_rdp(pts, 12.0)]])
        else:
            local_roads.append([[int(x), int(z)] for x, z in simplify_rdp(pts, 20.0)])

    r_waters = []
    for kind, hw_m, pts in waters:
        r_waters.append([kind, int(hw_m), [[int(x), int(z)] for x, z in (simplify_rdp(pts, 16.0) if kind == 0 else simplify_closed(pts, 16.0, 48))]])
    r_parks = [[[int(x), int(z)] for x, z in simplify_closed(pk, 16.0, 28)] for pk in parks[:45]]
    r_dams = [[[int(x), int(z)] for x, z in dm[1]] for dm in dams]

    # Pick top clean POIs from Overture places.parquet
    poi_rows = con.execute("""
        SELECT name, cat, lat, lon, COALESCE(confidence, 0) AS conf
        FROM read_parquet('data_raw/places.parquet')
        WHERE name IS NOT NULL AND LENGTH(name) BETWEEN 3 AND 44
          AND cat IN (
            'high_school', 'middle_school', 'college_or_university', 'university', 'school',
            'hospital', 'shopping_mall', 'stadium_arena', 'train_station', 'marketplace'
          )
        ORDER BY conf DESC
        LIMIT 260
    """).fetchall()
    seen = set()
    pois = []
    cat_group = {
        "high_school": "school", "middle_school": "school", "school": "school",
        "college_or_university": "college", "university": "college",
        "hospital": "hospital", "shopping_mall": "mall",
        "stadium_arena": "stadium", "train_station": "station", "marketplace": "market",
    }
    for name, cat, lat, lon, _conf in poi_rows:
        wx, wz = ll_to_xz(lat, lon)
        if not (CITY_MIN_X <= wx <= CITY_MAX_X and CITY_MIN_Z <= wz <= CITY_MAX_Z):
            continue
        norm = name.lower().strip()
        if norm in seen:
            continue
        seen.add(norm)
        pois.append({"name": name, "cat": cat_group.get(cat, "other"), "x": round(wx, 1), "z": round(wz, 1)})
    pois = pois[:80]

    anchors = [{"name": n, "x": round(ll_to_xz(la, lo)[0], 1), "z": round(ll_to_xz(la, lo)[1], 1)} for n, la, lo in NEIGHBORHOODS]
    radar = {
        "bounds": [int(CITY_MIN_X), int(CITY_MAX_X), int(CITY_MIN_Z), int(CITY_MAX_Z)],
        "tiles": manifest_tiles,
        "anchors": anchors,
        "pois": pois,
        "roads": main_roads,
        "local": local_roads,
        "waters": r_waters,
        "dams": r_dams,
        "parks": r_parks,
        "attribution": "© OpenStreetMap contributors (ODbL) · © Overture Maps Foundation · Terrain: AWS Open Data",
    }
    radar_bytes = json.dumps(radar, separators=(",", ":")).encode("utf-8")
    (WWW / "radar.json").write_bytes(radar_bytes)
    print(f"    radar.json: {len(radar_bytes)/1024:.1f} KiB ({len(pois)} real POIs, {len(anchors)} anchors)", flush=True)
    print(f"DONE in {time.time() - t0:.1f}s!", flush=True)


if __name__ == "__main__":
    main()
