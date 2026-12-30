#!/usr/bin/env python3
"""
Full Lifelike Rebuilt Tile Baker for Zone 1: ALL of Mango + Dimna (Jamshedpur)
Covers Mango Bridge (Subarnarekha River), Mango Chowk, Old Purulia Rd, Azadnagar,
NH-33 Trunk Bridge, Dimna Rd, R.V.S. Academy, MGM Medical College & Hospital,
Siroman Nagar, Hill View Colony, Dimna Chowk, and Dimna Lake + Dimna Dam.

Grid: 9 cols x 10 rows = 90 tiles of 512 m x 512 m
World bounds: x in [400, 5008] (4,608 m), z in [-6320, -1200] (5,120 m)

Outputs:
  - www/terrain_mango.bin               (JTRN v1, 257 x 257 real AWS Terrarium DEM)
  - www/mango_tiles/manifest.json       (grid meta, tile list, 6 road-snapped spawns, stats)
  - www/mango_tiles/t_{tx}_{tz}.bin     (JFOC v2 tiles with classified buildings 0..9,
                                         real bridges, medians, utility poles, infra towers)
  - www/radar_mango.json                (minimap & zoomed map vector roads + building boxes)
"""

from __future__ import annotations

import json
import math
import os
import shutil
import struct
import time
import xml.etree.ElementTree as ET
import duckdb
import numpy as np

from bake_focus import (
    ROOT, OSM_PATH, DATA_RAW, WWW_DIR, LAT0, LON0, MLAT, MLON,
    to_world, to_ll, point_in_poly, subdivide_polyline, signed_area,
    simplify_ring, clip_segment_to_box, parse_geom_to_polys_xz,
    parse_planar_geojson_polys, poly_to_wkt, compute_obb,
)

# Full Mango + Dimna grid (exact multiples of 512 m)
TILE_SIZE = 512.0
NX, NZ = 9, 10
MIN_X = 400.0
MAX_X = MIN_X + NX * TILE_SIZE   # 5008.0
MIN_Z = -6320.0
MAX_Z = MIN_Z + NZ * TILE_SIZE   # -1200.0
TERR_N = 257                     # ~18 m x 20 m real DEM precision

OUT_TILES = os.path.join(WWW_DIR, "mango_tiles")

# Photo-matched R.V.S. Academy Campus Frame (matches src/landmarks.rs)
RVS_OX, RVS_OZ, RVS_YAW = 3025.0, -4382.0, -0.262
RVS_SY, RVS_CY = math.sin(RVS_YAW), math.cos(RVS_YAW)
RVS_POLY_LOCAL = [(-26.8, -61.0), (61.0, -61.0), (61.0, 44.0), (-26.8, 44.0)]


def rvs_local_to_world(lx: float, lz: float) -> tuple[float, float]:
    return RVS_OX + lx * RVS_CY + lz * RVS_SY, RVS_OZ - lx * RVS_SY + lz * RVS_CY


RVS_POLY_WORLD = [rvs_local_to_world(lx, lz) for lx, lz in RVS_POLY_LOCAL]


# Architectural styles (matched by src/arch.rs):
#   0 = Indian Residential House
#   1 = Shop / Market / Showroom / Restaurant
#   2 = Bank / ATM / Office / Commercial
#   3 = School / College / Academy
#   4 = Hospital / Clinic / Diagnostics
#   5 = Hindu Temple (Mandir)
#   6 = Apartment / Enclave / Hotel
#   7 = Mosque (Masjid)
#   8 = Church
#   9 = Gurudwara
STYLE_NAMES = {
    0: "house", 1: "shop", 2: "bank_office", 3: "school", 4: "hospital",
    5: "mandir", 6: "apartment_hotel", 7: "masjid", 8: "church", 9: "gurudwara",
}


def classify_place(cat: str, name: str) -> int:
    s = f"{cat or ''} {name or ''}".lower()
    # Check unambiguous names first (Overture occasionally mis-tags Indian temples!)
    if any(k in s for k in ("mandir", "temple", "shani dev", "kali mandir", "shiv mandir", "hanuman", "durga")):
        return 5
    if any(k in s for k in ("masjid", "mosque", "idgah", "dargah", "jamaat")):
        return 7
    if any(k in s for k in ("gurudwara", "gurdwara", "guru singh sabha", "sant kutia")):
        return 9
    if any(k in s for k in ("church", "chapel", "bible college")):
        return 8
    if "hindu_place_of_worship" in s:
        return 5
    if "muslim_place_of_worship" in s:
        return 7
    if "christian_place_of_worship" in s:
        return 8
    if any(k in s for k in ("hospital", "medical college", "clinic", "pathology", "diagnostics", "nursing home", "medicare", "pharmacy", "dental")):
        return 4
    if any(k in s for k in ("school", "academy", "college", "university", "kidzee", "preschool", "vidya mandir", "high_school")):
        return 3
    if any(k in s for k in ("hotel", "resort", "lodging", "oyo", "enclave", "residency", "apartment", "marriage hall", "banquet", "tower")):
        return 6
    if any(k in s for k in ("bank", "atm", "financial", "insurance", "credit union", "western union")):
        return 2
    if any(k in s for k in (
        "store", "shop", "mart", "market", "collection", "furniture", "hardware",
        "auto", "motor", "showroom", "electronics", "fashion", "jewel", "bakery",
        "sweet", "restaurant", "cafe", "eatery", "dhaba", "cater", "salon", "beauty",
        "optical", "mobile", "medical store", "service", "dealer", "enterprise", "traders",
    )):
        return 1
    return -1


def load_dem_sampler():
    d = np.load(os.path.join(DATA_RAW, "dem_z12.npz"))
    elev = d["elev"]
    z = int(d["z"])
    x0, y0 = int(d["x0"]), int(d["y0"])
    n = 1 << z

    def sample_raw(lat: float, lon: float) -> float:
        fx = (lon + 180.0) / 360.0 * n * 256.0 - x0 * 256.0
        r = math.radians(lat)
        fy = (1.0 - math.log(math.tan(r) + 1.0 / math.cos(r)) / math.pi) / 2.0 * n * 256.0 - y0 * 256.0
        ix = max(0, min(elev.shape[1] - 2, int(fx)))
        iy = max(0, min(elev.shape[0] - 2, int(fy)))
        tx, ty = fx - ix, fy - iy
        return float(
            (elev[iy, ix] * (1.0 - tx) + elev[iy, ix + 1] * tx) * (1.0 - ty)
            + (elev[iy + 1, ix] * (1.0 - tx) + elev[iy + 1, ix + 1] * tx) * ty
        )

    base = sample_raw(LAT0, LON0)

    def sample_xz(x: float, zz: float) -> float:
        lat, lon = to_ll(x, zz)
        return sample_raw(lat, lon) - base

    return sample_xz


def main():
    t_start = time.time()
    print("=== Baking FULL LIFELIKE Mango + Dimna (9x10 = 90 tiles, 4.6 km x 5.1 km) ===")

    # 1. Wipe old Mango/Dimna tile output cleanly
    if os.path.isdir(OUT_TILES):
        shutil.rmtree(OUT_TILES)
    os.makedirs(OUT_TILES, exist_ok=True)

    # 2. Build real high-res terrain from AWS Terrarium DEM (257x257)
    dem = load_dem_sampler()
    dx_cell = (MAX_X - MIN_X) / (TERR_N - 1)
    dz_cell = (MAX_Z - MIN_Z) / (TERR_N - 1)
    heights = np.zeros((TERR_N, TERR_N), dtype=np.float64)
    for iz in range(TERR_N):
        wz = MIN_Z + iz * dz_cell
        for ix in range(TERR_N):
            wx = MIN_X + ix * dx_cell
            heights[iz, ix] = dem(wx, wz)

    # Gentle smoothing pass (preserves Subarnarekha gorge & Dalma/Dimna slopes!)
    for _ in range(2):
        sm = heights.copy()
        sm[1:-1, 1:-1] = (
            heights[1:-1, 1:-1] * 0.48
            + (heights[:-2, 1:-1] + heights[2:, 1:-1] + heights[1:-1, :-2] + heights[1:-1, 2:]) * 0.13
        )
        heights = sm

    # Flatten RVS Academy campus strictly to exact flat datum so photo-matched walls never float
    rvs_samples = [dem(RVS_OX + dx, RVS_OZ + dz) for dx in range(-45, 75, 15) for dz in range(-60, 61, 15)]
    h_rvs = float(np.median(rvs_samples))
    for iz in range(TERR_N):
        wz = MIN_Z + iz * dz_cell
        for ix in range(TERR_N):
            wx = MIN_X + ix * dx_cell
            dx, dz = wx - RVS_OX, wz - RVS_OZ
            lx = dx * RVS_CY - dz * RVS_SY
            lz = dx * RVS_SY + dz * RVS_CY
            ox_d = max(0.0, abs(lx - 17.5) - 52.0)
            oz_d = max(0.0, abs(lz + 8.0) - 68.0)
            dist = math.hypot(ox_d, oz_d)
            if dist <= 0.0:
                heights[iz, ix] = h_rvs
            elif dist < 44.0:
                t = dist / 44.0
                s = t * t * (3.0 - 2.0 * t)
                heights[iz, ix] = h_rvs * (1.0 - s) + heights[iz, ix] * s

    print(f"  DEM ready: RVS datum={h_rvs:.2f}m, min={heights.min():.1f}m, max={heights.max():.1f}m")

    # 3. Parse OSM roads, bridges, junctions & OSM buildings
    print("  Parsing export.osm...")
    tree = ET.parse(OSM_PATH)
    root = tree.getroot()
    nodes = {el.attrib["id"]: (float(el.attrib["lat"]), float(el.attrib["lon"])) for el in root.iter("node")}

    HW_SPEC = {
        "trunk": (0, 6.4),
        "primary": (1, 5.8),
        "secondary": (1, 5.4),
        "tertiary": (2, 4.4),
        "unclassified": (2, 4.0),
        "residential": (3, 3.4),
        "living_street": (3, 2.8),
        "service": (4, 2.4),
        "footway": (5, 1.1),
    }

    roads = []          # full clipped to overall Mango+Dimna bbox
    bridges = []        # unclipped full spans kept intact in midpoint tile!
    osm_buildings = []
    node_uses = {}
    pad = 25.0

    for el in root.iter("way"):
        tags = {t.attrib["k"]: t.attrib["v"] for t in el.iter("tag")}
        nds = [nd.attrib["ref"] for nd in el.iter("nd") if nd.attrib["ref"] in nodes]
        if len(nds) < 2:
            continue
        if "highway" in tags and tags["highway"] in HW_SPEC:
            cls, hw = HW_SPEC[tags["highway"]]
            raw_pts = [to_world(*nodes[nid]) for nid in nds]
            if not any(MIN_X - pad <= x <= MAX_X + pad and MIN_Z - pad <= z <= MAX_Z + pad for x, z in raw_pts):
                continue
            is_bridge = tags.get("bridge") in ("yes", "viaduct")
            has_median = 1 if (cls == 0 or (cls == 1 and tags.get("oneway") == "yes" and hw >= 5.2)) else 0
            name = tags.get("name", "")
            if is_bridge:
                mx = sum(p[0] for p in raw_pts) / len(raw_pts)
                mz = sum(p[1] for p in raw_pts) / len(raw_pts)
                if MIN_X <= mx <= MAX_X and MIN_Z <= mz <= MAX_Z:
                    sub = subdivide_polyline(raw_pts, max_seg=12.0)
                    bridges.append({
                        "cls": cls, "hw": hw, "flags": 1 | (has_median << 1),
                        "name": name, "pts": sub, "raw_pts": raw_pts,
                        "mid": (mx, mz),
                    })
                # Also record in road_uses so approach junctions connect cleanly
                for nid in nds:
                    wx, wz = to_world(*nodes[nid])
                    if MIN_X <= wx <= MAX_X and MIN_Z <= wz <= MAX_Z:
                        prev = node_uses.get(nid)
                        if prev is None:
                            node_uses[nid] = [wx, wz, hw, cls, 1]
                        else:
                            prev[2] = max(prev[2], hw); prev[3] = min(prev[3], cls); prev[4] += 1
                continue

            clipped_runs = []
            cur_run = []
            for i in range(len(raw_pts) - 1):
                res = clip_segment_to_box(raw_pts[i], raw_pts[i + 1], MIN_X, MIN_Z, MAX_X, MAX_Z)
                if res is not None:
                    a, b = res
                    if not cur_run:
                        cur_run = [a, b]
                    elif math.hypot(cur_run[-1][0] - a[0], cur_run[-1][1] - a[1]) < 0.25:
                        cur_run.append(b)
                    else:
                        clipped_runs.append(cur_run)
                        cur_run = [a, b]
                elif cur_run:
                    clipped_runs.append(cur_run)
                    cur_run = []
            if cur_run:
                clipped_runs.append(cur_run)

            if cls <= 4:
                for nid in nds:
                    wx, wz = to_world(*nodes[nid])
                    if MIN_X <= wx <= MAX_X and MIN_Z <= wz <= MAX_Z:
                        prev = node_uses.get(nid)
                        if prev is None:
                            node_uses[nid] = [wx, wz, hw, cls, 1]
                        else:
                            prev[2] = max(prev[2], hw); prev[3] = min(prev[3], cls); prev[4] += 1

            for run in clipped_runs:
                if cls == 5 and any(point_in_poly(x, z, RVS_POLY_WORLD) for x, z in run):
                    continue
                sub = subdivide_polyline(run, max_seg=10.0)
                if len(sub) >= 2:
                    roads.append({
                        "cls": cls, "hw": hw, "flags": has_median << 1,
                        "name": name, "pts": sub, "raw_pts": run,
                    })
        elif "building" in tags and len(nds) >= 4:
            pts = [to_world(*nodes[nid]) for nid in nds[:-1]]
            if len(pts) < 3:
                continue
            cx = sum(p[0] for p in pts) / len(pts)
            cz = sum(p[1] for p in pts) / len(pts)
            if not (MIN_X <= cx <= MAX_X and MIN_Z <= cz <= MAX_Z):
                continue
            if point_in_poly(cx, cz, RVS_POLY_WORLD):
                continue
            osm_buildings.append({"name": tags.get("name", ""), "btype": tags.get("building", "yes"), "pts": pts})

    junctions = []
    for wx, wz, hw, cls, deg in node_uses.values():
        if deg >= 2 and not point_in_poly(wx, wz, RVS_POLY_WORLD):
            is_cross = 1 if (deg >= 3 and cls <= 3) else 0
            junctions.append((wx, wz, hw, cls, deg, is_cross))

    print(f"  OSM: {len(roads)} roads, {len(bridges)} bridges, {len(junctions)} junctions, {len(osm_buildings)} OSM bldgs")

    # 4. Load DuckDB spatial data: places, water, land_cover, infrastructure, buildings
    con = duckdb.connect()
    con.execute("LOAD spatial;")
    lat_max, lon_min = to_ll(MIN_X - 40.0, MIN_Z - 40.0)
    lat_min, lon_max = to_ll(MAX_X + 40.0, MAX_Z + 40.0)
    box_ll_wkt = f"POLYGON(({lon_min} {lat_min}, {lon_max} {lat_min}, {lon_max} {lat_max}, {lon_min} {lat_max}, {lon_min} {lat_min}))"
    box_xz_wkt = f"POLYGON(({MIN_X} {MIN_Z}, {MAX_X} {MIN_Z}, {MAX_X} {MAX_Z}, {MIN_X} {MAX_Z}, {MIN_X} {MIN_Z}))"

    # Places (temples, mosques, churches, gurudwaras, shops, banks, hospitals, schools, hotels!)
    places_raw = con.execute(
        f"""SELECT coalesce(name, ''), coalesce(cat, ''), lon, lat, coalesce(confidence, 0)
            FROM "{DATA_RAW}/places.parquet"
            WHERE lon BETWEEN {lon_min} AND {lon_max} AND lat BETWEEN {lat_min} AND {lat_max}
              AND confidence > 0.45"""
    ).fetchall()
    classified_places = []
    for pname, pcat, plon, plat, conf in places_raw:
        st = classify_place(pcat, pname)
        if st >= 0:
            px, pz = to_world(plat, plon)
            classified_places.append((px, pz, st, float(conf), pname))
    # Sort so religious/institutional/highest confidence claim buildings first!
    def place_prio(p):
        st = p[2]
        base = 3 if st in (5, 7, 8, 9) else (2 if st in (4, 3) else 1)
        return (base, p[3])
    classified_places.sort(key=place_prio, reverse=True)
    print(f"  Places classified: {len(classified_places)} (temples={sum(1 for p in classified_places if p[2]==5)}, masjids={sum(1 for p in classified_places if p[2]==7)}, churches={sum(1 for p in classified_places if p[2]==8)}, gurudwaras={sum(1 for p in classified_places if p[2]==9)}, shops={sum(1 for p in classified_places if p[2]==1)})")

    # Water polygons
    water_polys = []
    for subtype, wcls, gj in con.execute(
        f"""SELECT subtype, class, ST_AsGeoJSON(ST_Intersection(ST_GeomFromWKB(geom_wkb), ST_GeomFromText('{box_ll_wkt}')))
            FROM "{DATA_RAW}/water.parquet"
            WHERE ST_Intersects(ST_GeomFromWKB(geom_wkb), ST_GeomFromText('{box_ll_wkt}'))"""
    ).fetchall():
        if not gj:
            continue
        for ring in parse_geom_to_polys_xz(gj):
            ring = simplify_ring(ring, 0.85)
            if len(ring) >= 3 and abs(signed_area(ring)) >= 40.0:
                water_polys.append((1 if subtype == "pond" else 0, ring))
    print(f"  Water polygons: {len(water_polys)}")

    # Grass / forest / parks
    grass_polys = []
    for subtype, gj in con.execute(
        f"""SELECT subtype, ST_AsGeoJSON(ST_GeomFromWKB(geom_wkb))
            FROM "{DATA_RAW}/land_cover.parquet"
            WHERE subtype IN ('grass', 'forest', 'crop', 'shrub')
              AND ST_Intersects(ST_GeomFromWKB(geom_wkb), ST_GeomFromText('{box_ll_wkt}'))"""
    ).fetchall():
        for ring in parse_geom_to_polys_xz(gj):
            wkt = poly_to_wkt(ring)
            if not wkt:
                continue
            try:
                res = con.execute(
                    f"SELECT ST_AsGeoJSON(ST_Intersection(ST_MakeValid(ST_GeomFromText(?)), ST_GeomFromText('{box_xz_wkt}')))",
                    [wkt],
                ).fetchone()
                if res and res[0]:
                    for pr in parse_planar_geojson_polys(res[0]):
                        pr = simplify_ring(pr, 1.4)
                        if 60.0 <= abs(signed_area(pr)) <= 2500000.0 and 3 <= len(pr) <= 60:
                            grass_polys.append((1 if subtype == "forest" else 0, pr))
            except Exception:
                pass
    print(f"  Grass/forest polygons: {len(grass_polys)}")

    # Real Infrastructure (power towers, water towers, dam crests)
    infra_props = []
    for subtype, cls, gj in con.execute(
        f"""SELECT subtype, class, ST_AsGeoJSON(ST_GeomFromWKB(geom_wkb))
            FROM "{DATA_RAW}/infrastructure.parquet"
            WHERE class IN ('power_tower', 'water_tower', 'dam')
              AND ST_Intersects(ST_GeomFromWKB(geom_wkb), ST_GeomFromText('{box_ll_wkt}'))"""
    ).fetchall():
        if not gj:
            continue
        obj = json.loads(gj)
        gt = obj.get("type")
        if gt == "Point":
            lon, lat = obj["coordinates"][:2]
            ix, iz = to_world(lat, lon)
            if MIN_X <= ix <= MAX_X and MIN_Z <= iz <= MAX_Z:
                kind = 1 if cls == "water_tower" else 0
                infra_props.append((kind, ix, iz, 0.0, 1.0))
        elif gt in ("LineString", "Polygon") and cls == "dam":
            coords = obj["coordinates"] if gt == "LineString" else obj["coordinates"][0]
            pts = [to_world(lat, lon) for lon, lat in coords]
            for i in range(len(pts) - 1):
                ax, az = pts[i]
                bx, bz = pts[i + 1]
                mx, mz = (ax + bx) * 0.5, (az + bz) * 0.5
                ln = math.hypot(bx - ax, bz - az)
                if ln >= 2.0 and MIN_X <= mx <= MAX_X and MIN_Z <= mz <= MAX_Z:
                    infra_props.append((2, mx, mz, math.atan2(bx - ax, bz - az), ln))
    print(f"  Infrastructure props: {len(infra_props)}")

    # Update land-cover grid for terrain tinting
    lc_grid = np.full((TERR_N, TERR_N), 2, dtype=np.uint8)
    for kind, ring in grass_polys:
        if len(ring) > 35:
            continue
        xs = [p[0] for p in ring]; zs = [p[1] for p in ring]
        ix0 = max(0, int((min(xs) - MIN_X) / dx_cell)); ix1 = min(TERR_N - 1, int((max(xs) - MIN_X) / dx_cell) + 1)
        iz0 = max(0, int((min(zs) - MIN_Z) / dz_cell)); iz1 = min(TERR_N - 1, int((max(zs) - MIN_Z) / dz_cell) + 1)
        for iz in range(iz0, iz1 + 1):
            wz = MIN_Z + iz * dz_cell
            for ix in range(ix0, ix1 + 1):
                wx = MIN_X + ix * dx_cell
                if point_in_poly(wx, wz, ring):
                    lc_grid[iz, ix] = 1 if kind == 1 else 2

    # 5. Load ALL Overture buildings into memory, bucket by tile (super fast!)
    print("  Loading Overture buildings...")
    ov_rows = con.execute(
        f"""SELECT coalesce(height, 0), coalesce(num_floors, 0), coalesce(roof_shape, ''),
                   coalesce(class, ''), ST_AsGeoJSON(ST_GeomFromWKB(geom_wkb))
            FROM "{DATA_RAW}/buildings.parquet"
            WHERE xmin < {lon_max} AND xmax > {lon_min} AND ymin < {lat_max} AND ymax > {lat_min}"""
    ).fetchall()
    print(f"  Raw Overture rows: {len(ov_rows)}")

    # Build fast spatial grids for roads & places (so per-building road-clearance + classification is blazing fast!)
    CELL = 32.0
    road_seg_grid = {}
    road_segs = []
    for r in roads + bridges:
        if r["cls"] > 4:
            continue
        pts = r["pts"]
        sw = 1.6 if r["cls"] <= 3 else 0.9
        clear = r["hw"] + sw + 0.45
        for i in range(len(pts) - 1):
            ax, az = pts[i]; bx, bz = pts[i + 1]
            si = len(road_segs)
            road_segs.append((ax, az, bx, bz, clear, r["hw"]))
            for gx in range(int((min(ax, bx) - clear - 2) // CELL), int((max(ax, bx) + clear + 2) // CELL) + 1):
                for gz in range(int((min(az, bz) - clear - 2) // CELL), int((max(az, bz) + clear + 2) // CELL) + 1):
                    road_seg_grid.setdefault((gx, gz), []).append(si)

    def min_road_dist(x: float, z: float):
        best = 1e9
        best_clear = 0.0
        best_hw = 0.0
        for si in road_seg_grid.get((int(x // CELL), int(z // CELL)), ()):
            ax, az, bx, bz, clear, hw = road_segs[si]
            vx, vz = bx - ax, bz - az
            l2 = vx * vx + vz * vz
            t = 0.0 if l2 < 1e-6 else max(0.0, min(1.0, ((x - ax) * vx + (z - az) * vz) / l2))
            d = math.hypot(x - (ax + t * vx), z - (az + t * vz))
            if d - clear < best - best_clear:
                best = d; best_clear = clear; best_hw = hw
        return best, best_clear, best_hw

    def seg_hits_road(x: float, z: float, r_pad: float) -> bool:
        for si in road_seg_grid.get((int(x // CELL), int(z // CELL)), ()):
            ax, az, bx, bz, clear, hw = road_segs[si]
            vx, vz = bx - ax, bz - az
            l2 = vx * vx + vz * vz
            t = 0.0 if l2 < 1e-6 else max(0.0, min(1.0, ((x - ax) * vx + (z - az) * vz) / l2))
            if math.hypot(x - (ax + t * vx), z - (az + t * vz)) < hw * 0.88 + r_pad:
                return True
        return False

    place_grid = {}
    for pi, (px, pz, st, conf, nm) in enumerate(classified_places):
        place_grid.setdefault((int(px // 64.0), int(pz // 64.0)), []).append(pi)

    def nearest_place(cx: float, cz: float, max_d: float = 28.0):
        gx, gz = int(cx // 64.0), int(cz // 64.0)
        best = None
        for ox in (-1, 0, 1):
            for oz in (-1, 0, 1):
                for pi in place_grid.get((gx + ox, gz + oz), ()):
                    px, pz, st, conf, nm = classified_places[pi]
                    d = math.hypot(cx - px, cz - pz)
                    if d <= max_d:
                        prio = 3 if st in (5, 7, 8, 9) else (2 if st in (4, 3) else 1)
                        key = (prio, -d)
                        if best is None or key > best[0]:
                            best = (key, st, nm, pi)
        return best

    # Quick OSM dedup grid
    osm_centers = []
    for ob in osm_buildings:
        cx = sum(p[0] for p in ob["pts"]) / len(ob["pts"])
        cz = sum(p[1] for p in ob["pts"]) / len(ob["pts"])
        osm_centers.append((cx, cz))
    osm_grid = {}
    for oi, (cx, cz) in enumerate(osm_centers):
        osm_grid.setdefault((int(cx // 32.0), int(cz // 32.0)), []).append(oi)

    def overlaps_osm(cx: float, cz: float) -> bool:
        gx, gz = int(cx // 32.0), int(cz // 32.0)
        for ox in (-1, 0, 1):
            for oz in (-1, 0, 1):
                for oi in osm_grid.get((gx + ox, gz + oz), ()):
                    oxc, ozc = osm_centers[oi]
                    if math.hypot(cx - oxc, cz - ozc) < 7.5:
                        return True
        return False

    # Prepare per-tile buckets
    tiles = {}
    for tx in range(NX):
        for tz in range(NZ):
            tiles[(tx, tz)] = {
                "roads": [], "junctions": [], "buildings": [],
                "grass": [], "water": [], "trees": [], "lamps": [], "poles": [], "infra": [],
            }

    def tile_of(x: float, z: float):
        tx = int((x - MIN_X) // TILE_SIZE)
        tz = int((z - MIN_Z) // TILE_SIZE)
        if 0 <= tx < NX and 0 <= tz < NZ:
            return (tx, tz)
        return None

    # 6. Process & classify EVERY building (OSM + Overture), strictly clearing roads & RVS campus
    print("  Classifying & road-clearing every building...")
    style_counts = {k: 0 for k in range(10)}
    dropped_road = 0
    dropped_small = 0
    total_bldgs = 0
    claimed_places = set()

    def add_bldg(ring, h_hint: float, fl_hint: int, roof_s: str, bcls: str, is_osm: bool = False):
        nonlocal dropped_road, dropped_small, total_bldgs
        ring = simplify_ring(ring, 0.25)
        if len(ring) < 3 or len(ring) > 36:
            return
        area = abs(signed_area(ring))
        if area < 15.0 or area > 22000.0:
            dropped_small += 1
            return
        cx = sum(p[0] for p in ring) / len(ring)
        cz = sum(p[1] for p in ring) / len(ring)
        tkey = tile_of(cx, cz)
        if tkey is None:
            return
        if point_in_poly(cx, cz, RVS_POLY_WORLD):
            return
        # Clear RVS gate driveway approach
        ldx, ldz = cx - RVS_OX, cz - RVS_OZ
        dlx = ldx * RVS_CY - ldz * RVS_SY
        dlz = ldx * RVS_SY + ldz * RVS_CY
        if abs(dlx - 12.0) < 12.0 and 42.0 < dlz < 64.0:
            return
        # Road clearance: reject any building whose center OR any vertex sits on driveable asphalt!
        d_c, clr_c, hw_c = min_road_dist(cx, cz)
        if d_c < hw_c * 0.92 + 1.2:
            dropped_road += 1
            return
        for vx, vz in ring:
            if seg_hits_road(vx, vz, 0.25):
                dropped_road += 1
                return

        if not is_osm and overlaps_osm(cx, cz):
            return

        # Fast exact-oriented bounding box via PCA / longest edge
        best_len = -1.0
        best_ang = 0.0
        for i in range(len(ring)):
            ax, az = ring[i]
            bx, bz = ring[(i + 1) % len(ring)]
            ln = math.hypot(bx - ax, bz - az)
            if ln > best_len:
                best_len = ln
                best_ang = math.atan2(bz - az, bx - ax)
        cy = math.cos(-best_ang)
        sy = math.sin(-best_ang)
        lxs = [(x - cx) * cy - (z - cz) * sy for x, z in ring]
        lzs = [(x - cx) * sy + (z - cz) * cy for x, z in ring]
        mnx, mxx = min(lxs), max(lxs)
        mnz, mxz = min(lzs), max(lzs)
        hx = max(0.8, (mxx - mnx) * 0.5)
        hz = max(0.8, (mxz - mnz) * 0.5)
        lmid_x = (mnx + mxx) * 0.5
        lmid_z = (mnz + mxz) * 0.5
        ocx = cx + lmid_x * cy + lmid_z * sy
        ocz = cz - lmid_x * sy + lmid_z * cy
        obb = (ocx, ocz, cy, sy, hx, hz)

        # Deterministic per-building visual hash
        h_hash = (math.sin(cx * 12.9898 + cz * 78.233) * 43758.5453) % 1.0
        c_seed = int((h_hash * 255.0)) & 0xFF

        # Architectural classification from REAL Overture places + area + road adjacency
        style = 0
        np_hit = nearest_place(cx, cz, max_d=28.0)
        if np_hit is not None:
            _, st, _, pi = np_hit
            # Only let a temple/masjid/church/gurudwara claim its closest building!
            if st in (5, 7, 8, 9):
                if pi not in claimed_places:
                    style = st
                    claimed_places.add(pi)
            else:
                style = st
        elif bcls in ("temple", "place_of_worship"):
            style = 5
        elif bcls in ("mosque",):
            style = 7
        elif bcls in ("church",):
            style = 8
        elif bcls in ("school",):
            style = 3
        elif bcls in ("hospital",):
            style = 4
        elif bcls in ("commercial", "retail"):
            style = 1
        elif d_c < clr_c + 8.5 and 35.0 <= area <= 260.0 and h_hash < 0.34:
            # Ground-floor shops lining busy Mango/Dimna arterial roads!
            style = 1
        elif area > 420.0:
            style = 6

        # Realistic Indian building heights & roofs
        if style in (5, 7, 8, 9):
            hm = 5.4 + h_hash * 2.2
        elif style == 6:
            hm = float(h_hint) if h_hint > 3.0 else (fl_hint * 3.2 if fl_hint > 0 else 10.5 + h_hash * 7.8)
        elif style in (3, 4):
            hm = float(h_hint) if h_hint > 3.0 else (fl_hint * 3.4 if fl_hint > 0 else 7.6 + h_hash * 4.2)
        elif style in (1, 2):
            hm = float(h_hint) if h_hint > 3.0 else (fl_hint * 3.3 if fl_hint > 0 else (4.1 + h_hash * 3.6 if area < 120 else 6.8 + h_hash * 4.0))
        else:
            hm = float(h_hint) if h_hint > 2.5 else (fl_hint * 3.1 if fl_hint > 0 else (3.6 + h_hash * 3.6 if area < 110 else 6.4 + h_hash * 4.4))
        hm = max(3.2, min(26.0, hm))

        if style == 5:
            roof = 2  # Nagara Mandir shikhara
        elif style == 7:
            roof = 3  # Mosque dome + twin minarets
        elif style == 8:
            roof = 4  # Church gable + steeple + cross
        elif style == 9:
            roof = 5  # Gurudwara golden dome + Nishan Sahib
        elif "hip" in roof_s or "gable" in roof_s or (style == 0 and area < 92.0 and hm < 5.0 and h_hash > 0.62):
            roof = 1  # Corrugated / terracotta gable roof
        else:
            roof = 0  # Flat RCC Indian roof with parapet

        flags = 0
        if roof == 0 and hm >= 3.4 and h_hash > 0.25:
            flags |= 1  # Sintex water tank!
        if roof == 0 and hm >= 5.8 and (h_hash * 3.7 % 1.0) > 0.35:
            flags |= 2  # Staircase mumty headhouse!
        if style in (0, 6) and hm >= 6.0 and area >= 70.0:
            flags |= 4  # Projecting balconies & chhajja railings!
        if (c_seed & 1) == 1:
            flags |= 8  # Accent awning/trim variant

        style_counts[style] += 1
        total_bldgs += 1
        tiles[tkey]["buildings"].append({
            "pts": ring, "height": hm, "style": style, "roof": roof,
            "flags": flags, "cseed": c_seed, "obb": obb, "area": area,
        })

    for ob in osm_buildings:
        add_bldg(ob["pts"], 0.0, 0, "", ob["btype"], is_osm=True)

    for h_hint, fl_hint, roof_s, bcls, gj in ov_rows:
        for ring in parse_geom_to_polys_xz(gj):
            add_bldg(ring, float(h_hint), int(fl_hint), roof_s, bcls, is_osm=False)

    print(f"  Buildings kept: {total_bldgs} (dropped road={dropped_road}, tiny={dropped_small})")
    print("  Breakdown:", {STYLE_NAMES[k]: v for k, v in style_counts.items() if v > 0})

    # 7. Distribute clipped roads, intact bridges, junctions, grass, water, infra to tiles
    for r in roads:
        pts = r["pts"]
        # Split into per-tile runs so each tile holds clean geometry inside its bounds
        for i in range(len(pts) - 1):
            ax, az = pts[i]; bx, bz = pts[i + 1]
            tkey = tile_of((ax + bx) * 0.5, (az + bz) * 0.5)
            if tkey is not None:
                tiles[tkey]["roads"].append((r["cls"], r["flags"], r["hw"], [(ax, az), (bx, bz)]))

    # Coalesce consecutive same-style segments per tile into longer polylines (much smaller binaries!)
    for tkey, td in tiles.items():
        merged = []
        for cls, fl, hw, seg in td["roads"]:
            if merged and merged[-1][0] == cls and merged[-1][1] == fl and abs(merged[-1][2] - hw) < 0.05:
                prev_end = merged[-1][3][-1]
                if math.hypot(prev_end[0] - seg[0][0], prev_end[1] - seg[0][1]) < 0.35 and len(merged[-1][3]) < 60:
                    merged[-1][3].append(seg[1])
                    continue
            merged.append((cls, fl, hw, list(seg)))
        td["roads"] = merged

    # Keep FULL bridge spans intact inside their midpoint tile so decks never seam over water!
    for br in bridges:
        tkey = tile_of(br["mid"][0], br["mid"][1])
        if tkey is not None:
            tiles[tkey]["roads"].append((br["cls"], br["flags"], br["hw"], br["pts"]))

    for j in junctions:
        tkey = tile_of(j[0], j[1])
        if tkey is not None:
            tiles[tkey]["junctions"].append(j)

    for kind, ring in grass_polys:
        cx = sum(p[0] for p in ring) / len(ring)
        cz = sum(p[1] for p in ring) / len(ring)
        tkey = tile_of(cx, cz)
        if tkey is not None:
            tiles[tkey]["grass"].append((kind, ring))

    for kind, ring in water_polys:
        # Insert water polygons into EVERY tile their bounding box overlaps so rivers never cut out!
        xs = [p[0] for p in ring]; zs = [p[1] for p in ring]
        tx0 = max(0, int((min(xs) - MIN_X) // TILE_SIZE))
        tx1 = min(NX - 1, int((max(xs) - MIN_X) // TILE_SIZE))
        tz0 = max(0, int((min(zs) - MIN_Z) // TILE_SIZE))
        tz1 = min(NZ - 1, int((max(zs) - MIN_Z) // TILE_SIZE))
        for tx in range(tx0, tx1 + 1):
            for tz in range(tz0, tz1 + 1):
                tiles[(tx, tz)]["water"].append((kind, ring))

    for inf in infra_props:
        tkey = tile_of(inf[1], inf[2])
        if tkey is not None:
            tiles[tkey]["infra"].append(inf)

    # 8. Place streetlamps, Indian electric utility poles & organic roadside/forest trees per tile
    rng = np.random.default_rng(862029)
    tot_trees = tot_lamps = tot_poles = 0
    for tkey, td in tiles.items():
        b_obbs = [b["obb"] for b in td["buildings"]]

        def hits_b(x: float, z: float, pad_m: float = 1.6) -> bool:
            for cx, cz, cy, sy, hx, hz in b_obbs:
                dx, dz = x - cx, z - cz
                lx = dx * cy - dz * sy
                lz = dx * sy + dz * cy
                if abs(lx) <= hx + pad_m and abs(lz) <= hz + pad_m:
                    return True
            return False

        def in_rvs_gate(x: float, z: float) -> bool:
            ldx, ldz = x - RVS_OX, z - RVS_OZ
            dlx = ldx * RVS_CY - ldz * RVS_SY
            dlz = ldx * RVS_SY + ldz * RVS_CY
            return abs(dlx - 12.0) < 16.0 and 40.0 < dlz < 68.0

        t_pts = []
        for cls, fl, hw, pts in td["roads"]:
            if cls > 3 or (fl & 1) != 0:
                continue
            off_l = hw + 1.05
            off_t = hw + 3.2
            off_p = hw + 1.5
            acc = 0.0
            nl, nt, npole = 16.0, 12.0, 28.0
            side = 1.0
            for i in range(len(pts) - 1):
                ax, az = pts[i]; bx, bz = pts[i + 1]
                dx, dz = bx - ax, bz - az
                ln = math.hypot(dx, dz)
                if ln < 0.6:
                    continue
                nx, nz = -dz / ln, dx / ln
                # Lamps on trunk/primary/secondary roads
                if cls <= 2:
                    while acc + ln >= nl:
                        t = (nl - acc) / ln
                        lx, lz = ax + dx * t + nx * off_l * side, az + dz * t + nz * off_l * side
                        if not point_in_poly(lx, lz, RVS_POLY_WORLD) and not in_rvs_gate(lx, lz) and not hits_b(lx, lz, 0.7):
                            td["lamps"].append((lx, lz, math.atan2(-nx * side, -nz * side)))
                            tot_lamps += 1
                        side = -side
                        nl += 44.0 if cls <= 1 else 58.0
                # Concrete electric utility poles along residential/secondary lanes
                if 1 <= cls <= 3:
                    while acc + ln >= npole:
                        t = (npole - acc) / ln
                        px, pz = ax + dx * t - nx * off_p, az + dz * t - nz * off_p
                        if not point_in_poly(px, pz, RVS_POLY_WORLD) and not in_rvs_gate(px, pz) and not hits_b(px, pz, 0.6):
                            td["poles"].append((px, pz, math.atan2(dx, dz)))
                            tot_poles += 1
                        npole += 56.0
                # Roadside leafy Neem / Rain trees
                while acc + ln >= nt:
                    t = (nt - acc) / ln
                    tx, tz = ax + dx * t + nx * off_t * (-side), az + dz * t + nz * off_t * (-side)
                    if (
                        not point_in_poly(tx, tz, RVS_POLY_WORLD)
                        and not in_rvs_gate(tx, tz)
                        and not seg_hits_road(tx, tz, 1.4)
                        and not hits_b(tx, tz, 2.0)
                        and all(math.hypot(tx - qx, tz - qz) > 13.0 for qx, qz in t_pts)
                    ):
                        td["trees"].append((tx, tz, float(rng.uniform(0.95, 1.50)), int(rng.integers(1, 10000))))
                        t_pts.append((tx, tz))
                        tot_trees += 1
                    nt += float(rng.uniform(26.0, 38.0))
                acc += ln

        # Scattered trees inside forest/grass polygons (capped per tile to keep WebGL snappy)
        for kind, ring in td["grass"]:
            if len(td["trees"]) >= 160:
                break
            xs = [p[0] for p in ring]; zs = [p[1] for p in ring]
            step = 26.0 if kind == 1 else 42.0
            x = max(MIN_X + tkey[0] * TILE_SIZE + 8, min(xs))
            xmax_t = min(MIN_X + (tkey[0] + 1) * TILE_SIZE - 8, max(xs))
            zmax_t = min(MIN_Z + (tkey[1] + 1) * TILE_SIZE - 8, max(zs))
            while x < xmax_t and len(td["trees"]) < 160:
                z = max(MIN_Z + tkey[1] * TILE_SIZE + 8, min(zs))
                while z < zmax_t and len(td["trees"]) < 160:
                    jx = x + float(rng.uniform(-5, 5))
                    jz = z + float(rng.uniform(-5, 5))
                    if (
                        point_in_poly(jx, jz, ring)
                        and not point_in_poly(jx, jz, RVS_POLY_WORLD)
                        and not in_rvs_gate(jx, jz)
                        and not seg_hits_road(jx, jz, 2.0)
                        and not hits_b(jx, jz, 2.2)
                    ):
                        td["trees"].append((jx, jz, float(rng.uniform(1.05, 1.65)), int(rng.integers(1, 10000))))
                        tot_trees += 1
                    z += step
                x += step

    print(f"  Street furniture: {tot_trees} trees, {tot_lamps} lamps, {tot_poles} utility poles")

    # 9. Write www/terrain_mango.bin (JTRN v1, 257x257)
    out_terr = bytearray()
    out_terr += b"JTRN"
    out_terr += struct.pack("<HHffff", 1, TERR_N, MIN_X, MAX_X, MIN_Z, MAX_Z)
    out_terr += np.clip(np.round(heights * 20.0), -32767, 32767).astype(np.int16).ravel().tobytes()
    out_terr += lc_grid.ravel().tobytes()
    terr_path = os.path.join(WWW_DIR, "terrain_mango.bin")
    with open(terr_path, "wb") as f:
        f.write(out_terr)

    # 10. Write per-tile JFOC v2 binaries
    active_tiles = []
    tot_bytes = 0
    for (tx, tz), td in sorted(tiles.items()):
        if not td["roads"] and not td["buildings"] and not td["water"] and not td["grass"] and not td["infra"]:
            continue
        t_min_x = MIN_X + tx * TILE_SIZE
        t_max_x = t_min_x + TILE_SIZE
        t_min_z = MIN_Z + tz * TILE_SIZE
        t_max_z = t_min_z + TILE_SIZE

        buf = bytearray()
        buf += b"JFOC"
        buf += struct.pack("<HHffff", 2, 0, t_min_x, t_max_x, t_min_z, t_max_z)
        buf += struct.pack(
            "<IIIIIIIII",
            len(td["roads"]), len(td["junctions"]), len(td["buildings"]),
            len(td["grass"]), len(td["water"]), len(td["trees"]),
            len(td["lamps"]), len(td["poles"]), len(td["infra"]),
        )
        for cls, fl, hw, pts in td["roads"]:
            buf += struct.pack("<BBfH", cls, fl, hw, len(pts))
            for x, z in pts:
                buf += struct.pack("<ff", x, z)
        for wx, wz, hw, cls, deg, is_cross in td["junctions"]:
            buf += struct.pack("<fffBB", wx, wz, hw, cls, is_cross)
        for b in td["buildings"]:
            pts = b["pts"]
            cx, cz, cy, sy, hx, hz = b["obb"]
            buf += struct.pack(
                "<fBBBBHffffff",
                b["height"], b["style"], b["roof"], b["flags"], b["cseed"], len(pts),
                cx, cz, cy, sy, hx, hz,
            )
            for x, z in pts:
                buf += struct.pack("<ff", x, z)
        for kind, ring in td["grass"]:
            buf += struct.pack("<BBH", kind, 0, len(ring))
            for x, z in ring:
                buf += struct.pack("<ff", x, z)
        for kind, ring in td["water"]:
            buf += struct.pack("<BBH", kind, 0, len(ring))
            for x, z in ring:
                buf += struct.pack("<ff", x, z)
        for x, z, sc, seed in td["trees"]:
            buf += struct.pack("<fffI", x, z, sc, seed)
        for x, z, yaw in td["lamps"]:
            buf += struct.pack("<fff", x, z, yaw)
        for x, z, yaw in td["poles"]:
            buf += struct.pack("<fff", x, z, yaw)
        for kind, x, z, yaw, sc in td["infra"]:
            buf += struct.pack("<BBHffff", kind, 0, 0, x, z, yaw, sc)

        fn = f"t_{tx}_{tz}.bin"
        with open(os.path.join(OUT_TILES, fn), "wb") as f:
            f.write(buf)
        tot_bytes += len(buf)
        active_tiles.append([tx, tz, len(buf), len(td["buildings"])])

    # 11. Compute exact road-snapped destination anchors across Mango & Dimna
    def snap(tx: float, tz: float, max_cls: int = 2):
        best = None
        best_d = 1e9
        for r in roads:
            if r["cls"] > max_cls:
                continue
            pts = r["pts"]
            for i in range(len(pts) - 1):
                ax, az = pts[i]; bx, bz = pts[i + 1]
                vx, vz = bx - ax, bz - az
                ln = math.hypot(vx, vz)
                if ln < 1.0:
                    continue
                t = max(0.1, min(0.9, ((tx - ax) * vx + (tz - az) * vz) / (ln * ln)))
                px, pz = ax + vx * t, az + vz * t
                if point_in_poly(px, pz, RVS_POLY_WORLD):
                    continue
                d = math.hypot(px - tx, pz - tz)
                if d < best_d:
                    best_d = d
                    best = (round(px, 2), round(pz, 2), round(math.atan2(-vx, -vz), 4))
        return best

    rvs_gate_x, rvs_gate_z = rvs_local_to_world(12.0, 53.8)
    rvs_court_x, rvs_court_z = rvs_local_to_world(17.0, -27.0)
    sp_bridge = (852.0, -1462.0, -2.1)
    # Snap Mango Bridge straight onto the longest trunk bridge centerline!
    trunk_bridges = [b for b in bridges if b["cls"] == 0]
    if trunk_bridges:
        mb = max(trunk_bridges, key=lambda b: len(b["pts"]))
        p0, p1 = mb["pts"][0], mb["pts"][1]
        sp_bridge = (round(p0[0], 2), round(p0[1], 2), round(math.atan2(-(p1[0] - p0[0]), -(p1[1] - p0[1])), 4))
    sp_mango = snap(985.0, -2660.0, 2) or (985.0, -2660.0, 0.0)
    sp_mgm = snap(3039.0, -4120.0, 1) or (3039.0, -4120.0, 0.0)
    sp_dimna_lake = snap(4680.0, -5650.0, 3) or (4680.0, -5650.0, 0.0)

    manifest = {
        "bounds": [MIN_X, MAX_X, MIN_Z, MAX_Z],
        "tileSize": TILE_SIZE,
        "nx": NX,
        "nz": NZ,
        "stats": {
            "buildings": total_bldgs,
            "roads": len(roads),
            "bridges": len(bridges),
            "trees": tot_trees,
            "lamps": tot_lamps,
            "poles": tot_poles,
            "styles": {STYLE_NAMES[k]: v for k, v in style_counts.items() if v > 0},
        },
        "spawns": [
            {"id": 0, "name": "RVS Gate", "x": round(rvs_gate_x, 2), "z": round(rvs_gate_z, 2), "yaw": round(RVS_YAW, 4)},
            {"id": 1, "name": "RVS Courtyard", "x": round(rvs_court_x, 2), "z": round(rvs_court_z, 2), "yaw": round(RVS_YAW + math.pi, 4)},
            {"id": 2, "name": "Mango Bridge", "x": sp_bridge[0], "z": sp_bridge[1], "yaw": sp_bridge[2]},
            {"id": 3, "name": "Mango Chowk", "x": sp_mango[0], "z": sp_mango[1], "yaw": sp_mango[2]},
            {"id": 4, "name": "Dimna Rd / MGM", "x": sp_mgm[0], "z": sp_mgm[1], "yaw": sp_mgm[2]},
            {"id": 5, "name": "Dimna Lake & Dam", "x": sp_dimna_lake[0], "z": sp_dimna_lake[1], "yaw": sp_dimna_lake[2]},
        ],
        "tiles": active_tiles,
    }
    with open(os.path.join(OUT_TILES, "manifest.json"), "w") as f:
        json.dump(manifest, f, separators=(",", ":"))

    # 12. Write compact www/radar_mango.json (roads + water + major buildings for rotating minimap)
    radar_bldgs = []
    for td in tiles.values():
        for b in td["buildings"]:
            # Include all temples/schools/hospitals/apartments/shops & larger houses for super crisp minimap
            if b["style"] != 0 or b["area"] >= 95.0:
                radar_bldgs.append([
                    round(b["obb"][0], 1), round(b["obb"][1], 1),
                    round(b["obb"][4] * 2.0, 1), round(b["obb"][5] * 2.0, 1),
                ])
    radar = {
        "bounds": [MIN_X, MAX_X, MIN_Z, MAX_Z],
        "center": [(MIN_X + MAX_X) * 0.5, (MIN_Z + MAX_Z) * 0.5],
        "roads": [[r["cls"], [[round(x, 1), round(z, 1)] for x, z in r["raw_pts"]]] for r in roads + bridges if r["cls"] <= 3],
        "grass": [],
        "water": [[[round(x, 1), round(z, 1)] for x, z in ring] for _, ring in water_polys],
        "buildings": radar_bldgs[:6500],
        "anchors": manifest["spawns"],
    }
    with open(os.path.join(WWW_DIR, "radar_mango.json"), "w") as f:
        json.dump(radar, f, separators=(",", ":"))

    print(f"=== DONE in {time.time() - t_start:.1f}s ===")
    print(f"  terrain_mango.bin: {len(out_terr):,} B")
    print(f"  active tiles: {len(active_tiles)} / {NX*NZ} (total {tot_bytes/1024:.0f} KiB raw)")
    print(f"  radar_mango.json: {os.path.getsize(os.path.join(WWW_DIR, 'radar_mango.json')):,} B ({len(radar_bldgs[:6500])} footprints)")
    print("  Spawns:")
    for sp in manifest["spawns"]:
        print(f"    {sp['id']}: {sp['name']:18s} ({sp['x']:7.2f}, {sp['z']:8.2f}) yaw={sp['yaw']:.4f}")


if __name__ == "__main__":
    main()
