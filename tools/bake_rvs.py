#!/usr/bin/env python3
"""
Exact Focus Baker for Zone 1: Mango — Dimna Road / R.V.S. Academy (1.1 km x 1.1 km)
World bounds: x in [2475, 3575], z in [-4932, -3832] (origin = Sakchi Golchakkar)
Center: (3025.0, -4382.0), RVS Academy yaw = -0.262 rad

Outputs:
  - www/terrain_rvs.bin  (JTRN v1, 161x161)
  - www/focus_rvs.bin    (JFOC v1, single fast-load binary)
  - www/radar_rvs.json   (exact 1.1 km district radar + road-snapped anchors)
"""

import json
import math
import os
import struct
import xml.etree.ElementTree as ET
import duckdb
import numpy as np

from bake_focus import (
    ROOT, OSM_PATH, DATA_RAW, WWW_DIR, LAT0, LON0, MLAT, MLON, TERR_N,
    to_world, to_ll, point_in_poly, subdivide_polyline, signed_area,
    simplify_ring, clip_segment_to_box, parse_geom_to_polys_xz,
    parse_planar_geojson_polys, poly_to_wkt, compute_obb,
)

# Focus district: Dimna Road, Mango (1100m x 1100m around R.V.S. Academy)
MIN_X, MAX_X = 2475.0, 3575.0
MIN_Z, MAX_Z = -4932.0, -3832.0
CENTER_X, CENTER_Z = (MIN_X + MAX_X) * 0.5, (MIN_Z + MAX_Z) * 0.5

# RVS Academy Campus Frame (matches src/landmarks.rs)
RVS_OX, RVS_OZ, RVS_YAW = 3025.0, -4382.0, -0.262
RVS_SY, RVS_CY = math.sin(RVS_YAW), math.cos(RVS_YAW)

# Exact campus exclusion polygon hugging RVS compound walls (+1.5m clearance)
RVS_POLY_LOCAL = [
    (-26.8, -61.0),
    (61.0, -61.0),
    (61.0, 44.0),
    (-26.8, 44.0),
]


def rvs_local_to_world(lx, lz):
    return RVS_OX + lx * RVS_CY + lz * RVS_SY, RVS_OZ - lx * RVS_SY + lz * RVS_CY


RVS_POLY_WORLD = [rvs_local_to_world(lx, lz) for lx, lz in RVS_POLY_LOCAL]


def main():
    dem_file = "/tmp/terrain_full_20km.bin"
    with open(dem_file, "rb") as f:
        raw = f.read()
    tn = struct.unpack_from("<H", raw, 6)[0]
    t_min_x, t_max_x, t_min_z, t_max_z = struct.unpack_from("<ffff", raw, 8)
    t_heights = np.frombuffer(raw, dtype=np.int16, count=tn * tn, offset=24).reshape((tn, tn)) * 0.05

    def old_h(x, z):
        fx = max(0.0, min(tn - 1.001, (x - t_min_x) / (t_max_x - t_min_x) * (tn - 1)))
        fz = max(0.0, min(tn - 1.001, (z - t_min_z) / (t_max_z - t_min_z) * (tn - 1)))
        ix, iz = int(fx), int(fz)
        tx, tz = fx - ix, fz - iz
        return float(
            (t_heights[iz, ix] * (1.0 - tx) + t_heights[iz, ix + 1] * tx) * (1.0 - tz)
            + (t_heights[iz + 1, ix] * (1.0 - tx) + t_heights[iz + 1, ix + 1] * tx) * tz
        )

    print("Parsing export.osm for RVS Academy / Dimna Rd...")
    tree = ET.parse(OSM_PATH)
    root = tree.getroot()
    nodes = {el.attrib["id"]: (float(el.attrib["lat"]), float(el.attrib["lon"])) for el in root.iter("node")}

    HW_SPEC = {
        "trunk": (0, 6.2),
        "primary": (1, 5.8),
        "secondary": (1, 5.4),
        "tertiary": (2, 4.4),
        "unclassified": (2, 4.1),
        "residential": (3, 3.5),
        "living_street": (3, 2.9),
        "service": (4, 2.5),
        "footway": (5, 1.1),
    }

    roads = []
    osm_buildings = []
    node_uses = {}
    pad = 15.0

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
            clipped_runs = []
            cur_run = []
            for i in range(len(raw_pts) - 1):
                res = clip_segment_to_box(raw_pts[i], raw_pts[i + 1], MIN_X, MIN_Z, MAX_X, MAX_Z)
                if res is not None:
                    a, b = res
                    if not cur_run:
                        cur_run = [a, b]
                    elif math.hypot(cur_run[-1][0] - a[0], cur_run[-1][1] - a[1]) < 0.2:
                        cur_run.append(b)
                    else:
                        clipped_runs.append(cur_run)
                        cur_run = [a, b]
                elif cur_run:
                    clipped_runs.append(cur_run)
                    cur_run = []
            if cur_run:
                clipped_runs.append(cur_run)

            name = tags.get("name", "")
            is_bridge = tags.get("bridge") in ("yes", "viaduct")
            if cls <= 4:
                for nid in nds:
                    wx, wz = to_world(*nodes[nid])
                    if MIN_X <= wx <= MAX_X and MIN_Z <= wz <= MAX_Z:
                        prev = node_uses.get(nid)
                        if prev is None:
                            node_uses[nid] = [wx, wz, hw, cls, 1]
                        else:
                            prev[2] = max(prev[2], hw)
                            prev[3] = min(prev[3], cls)
                            prev[4] += 1

            for run in clipped_runs:
                if cls == 5 and any(point_in_poly(x, z, RVS_POLY_WORLD) for x, z in run):
                    continue
                sub = subdivide_polyline(run, max_seg=8.0)
                if len(sub) >= 2:
                    roads.append({
                        "cls": cls, "hw": hw, "name": name,
                        "is_bridge": is_bridge, "pts": sub, "raw_pts": run,
                        "way_id": el.attrib["id"],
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

    print(f"  Roads: {len(roads)}, junctions: {len(junctions)}, non-RVS OSM buildings: {len(osm_buildings)}")

    # High-res 161x161 terrain flattened cleanly across RVS Academy campus + Dimna Rd front apron
    rvs_samples = [old_h(RVS_OX + dx, RVS_OZ + dz) for dx in range(-45, 75, 15) for dz in range(-60, 61, 15)]
    h_rvs = float(np.median(rvs_samples))
    print(f"  RVS Academy exact flat datum: {h_rvs:.3f} m")

    heights = np.zeros((TERR_N, TERR_N), dtype=np.float64)
    dx_cell = (MAX_X - MIN_X) / (TERR_N - 1)
    dz_cell = (MAX_Z - MIN_Z) / (TERR_N - 1)
    for iz in range(TERR_N):
        wz = MIN_Z + iz * dz_cell
        for ix in range(TERR_N):
            wx = MIN_X + ix * dx_cell
            heights[iz, ix] = old_h(wx, wz)

    for _ in range(3):
        sm = heights.copy()
        sm[1:-1, 1:-1] = (
            heights[1:-1, 1:-1] * 0.40
            + (heights[:-2, 1:-1] + heights[2:, 1:-1] + heights[1:-1, :-2] + heights[1:-1, 2:]) * 0.15
        )
        heights = sm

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
            elif dist < 42.0:
                t = dist / 42.0
                s = t * t * (3.0 - 2.0 * t)
                heights[iz, ix] = h_rvs * (1.0 - s) + heights[iz, ix] * s

    print(f"  Final terrain heights: min={heights.min():.2f}m max={heights.max():.2f}m span={heights.max()-heights.min():.2f}m")

    con = duckdb.connect()
    con.execute("LOAD spatial;")

    lat_max, lon_min = to_ll(MIN_X - 20.0, MIN_Z - 20.0)
    lat_min, lon_max = to_ll(MAX_X + 20.0, MAX_Z + 20.0)
    box_ll_wkt = f"POLYGON(({lon_min} {lat_min}, {lon_max} {lat_min}, {lon_max} {lat_max}, {lon_min} {lat_max}, {lon_min} {lat_min}))"
    box_xz_wkt = f"POLYGON(({MIN_X} {MIN_Z}, {MAX_X} {MIN_Z}, {MAX_X} {MAX_Z}, {MIN_X} {MAX_Z}, {MIN_X} {MIN_Z}))"

    con.execute("CREATE TEMP TABLE road_bufs (g GEOMETRY, cls INT);")
    con.execute("CREATE TEMP TABLE road_lines (g GEOMETRY, cls INT, hw DOUBLE);")
    for r in roads:
        if len(r["pts"]) < 2:
            continue
        lstr = "LINESTRING(" + ", ".join(f"{x:.3f} {z:.3f}" for x, z in r["pts"]) + ")"
        sw = 1.6 if r["cls"] <= 3 else (0.95 if r["cls"] == 4 else 0.3)
        if r["cls"] <= 4:
            clear_r = r["hw"] + sw + 0.55
            con.execute("INSERT INTO road_bufs VALUES (ST_Buffer(ST_GeomFromText(?), ?), ?)", [lstr, clear_r, r["cls"]])
            con.execute("INSERT INTO road_lines VALUES (ST_GeomFromText(?), ?, ?)", [lstr, r["cls"], r["hw"]])
        else:
            con.execute("INSERT INTO road_bufs VALUES (ST_Buffer(ST_GeomFromText(?), ?), ?)", [lstr, r["hw"] + 0.4, r["cls"]])

    rvs_wkt = poly_to_wkt(RVS_POLY_WORLD)
    con.execute("CREATE TEMP TABLE rvs_zone AS SELECT ST_GeomFromText(?) AS g;", [rvs_wkt])
    road_union_wkt = con.execute("SELECT ST_AsText(ST_Union_Agg(g)) FROM road_bufs WHERE cls <= 4;").fetchone()[0]
    con.execute("CREATE TEMP TABLE road_union AS SELECT ST_GeomFromText(?) AS g;", [road_union_wkt])

    places = con.execute(
        f"""
        SELECT name, cat, lon, lat, confidence FROM "{DATA_RAW}/places.parquet"
        WHERE lon BETWEEN {lon_min} AND {lon_max} AND lat BETWEEN {lat_min} AND {lat_max}
          AND confidence > 0.72
        """
    ).fetchall()
    place_pts = []
    for pname, pcat, plon, plat, _ in places:
        px, pz = to_world(plat, plon)
        cat_s = (pcat or "").lower()
        name_s = (pname or "").lower()
        style = 0
        if "hospital" in cat_s or "hospital" in name_s:
            style = 4
        elif "school" in cat_s or "school" in name_s or "academy" in name_s:
            style = 3
        elif "temple" in name_s or "mandir" in name_s or "church" in name_s:
            style = 5
        elif "mall" in cat_s or "hotel" in cat_s or "bank" in cat_s:
            style = 1
        if style != 0:
            place_pts.append((px, pz, style, pname))

    ov_rows = con.execute(
        f"""
        SELECT coalesce(height, 0), coalesce(num_floors, 0), coalesce(roof_shape, ''),
               coalesce(class, ''), ST_AsGeoJSON(ST_GeomFromWKB(geom_wkb))
        FROM "{DATA_RAW}/buildings.parquet"
        WHERE xmin < {lon_max} AND xmax > {lon_min} AND ymin < {lat_max} AND ymax > {lat_min}
        """
    ).fetchall()

    con.execute("CREATE TEMP TABLE raw_bldgs (idx INT, src INT, g GEOMETRY, orig_area DOUBLE, h_hint DOUBLE, fl_hint INT, roof_s VARCHAR, bcls VARCHAR);")
    idx_c = 0
    for ob in osm_buildings:
        wkt = poly_to_wkt(ob["pts"])
        if not wkt:
            continue
        try:
            con.execute(
                "INSERT INTO raw_bldgs VALUES (?, 1, ST_MakeValid(ST_GeomFromText(?)), ST_Area(ST_GeomFromText(?)), 0, 0, '', ?)",
                [idx_c, wkt, wkt, ob["btype"]],
            )
            idx_c += 1
        except Exception:
            pass
    for h_hint, fl_hint, roof_s, bcls, gj in ov_rows:
        for ring in parse_geom_to_polys_xz(gj):
            ring = simplify_ring(ring, 0.18)
            wkt = poly_to_wkt(ring)
            if not wkt:
                continue
            try:
                con.execute(
                    "INSERT INTO raw_bldgs VALUES (?, 0, ST_MakeValid(ST_GeomFromText(?)), ST_Area(ST_GeomFromText(?)), ?, ?, ?, ?)",
                    [idx_c, wkt, wkt, float(h_hint), int(fl_hint), roof_s, bcls],
                )
                idx_c += 1
            except Exception:
                pass

    cleared = con.execute(
        f"""
        WITH osm_only AS (SELECT g FROM raw_bldgs WHERE src = 1),
        dedup AS (
            SELECT b.* FROM raw_bldgs b
            WHERE b.src = 1 OR NOT EXISTS (
                SELECT 1 FROM osm_only o
                WHERE ST_Intersects(b.g, o.g) AND ST_Area(ST_Intersection(b.g, o.g)) > 0.25 * b.orig_area
            )
        ),
        in_box AS (
            SELECT orig_area, h_hint, fl_hint, roof_s, bcls,
                   ST_Intersection(g, ST_GeomFromText('{box_xz_wkt}')) AS gb
            FROM dedup WHERE ST_Intersects(g, ST_GeomFromText('{box_xz_wkt}'))
        ),
        no_rvs AS (
            SELECT orig_area, h_hint, fl_hint, roof_s, bcls,
                   CASE WHEN ST_Intersects(b.gb, d.g) THEN ST_Difference(b.gb, d.g) ELSE b.gb END AS gd
            FROM in_box b CROSS JOIN rvs_zone d WHERE NOT ST_Contains(d.g, b.gb)
        ),
        clipped AS (
            SELECT orig_area, h_hint, fl_hint, roof_s, bcls,
                   CASE WHEN ST_Intersects(n.gd, r.g) THEN ST_Difference(n.gd, r.g) ELSE n.gd END AS gc
            FROM no_rvs n CROSS JOIN road_union r
        )
        SELECT orig_area, ST_Area(gc), h_hint, fl_hint, roof_s, bcls, ST_AsGeoJSON(gc)
        FROM clipped WHERE gc IS NOT NULL AND NOT ST_IsEmpty(gc) AND ST_Area(gc) >= 16.0
        """
    ).fetchall()

    buildings = []
    dropped = 0
    for orig_area, new_area, h_hint, fl_hint, roof_s, bcls, gj in cleared:
        if orig_area > 1.0 and new_area < 0.48 * orig_area:
            dropped += 1
            continue
        for ring in parse_planar_geojson_polys(gj):
            ring = simplify_ring(ring, 0.16)
            if len(ring) < 3 or len(ring) > 60:
                continue
            area = abs(signed_area(ring))
            if area < 16.0:
                continue
            cx = sum(p[0] for p in ring) / len(ring)
            cz = sum(p[1] for p in ring) / len(ring)
            if point_in_poly(cx, cz, RVS_POLY_WORLD):
                continue
            ldx, ldz = cx - RVS_OX, cz - RVS_OZ
            dlx = ldx * RVS_CY - ldz * RVS_SY
            dlz = ldx * RVS_SY + ldz * RVS_CY
            if abs(dlx - 12.0) < 12.0 and 42.0 < dlz < 64.0:
                continue
            obb = compute_obb(ring)
            if obb is None:
                continue
            h_hash = (math.sin(cx * 12.9898 + cz * 78.233) * 43758.5453) % 1.0
            style = 0
            for px, pz, pstyle, _ in place_pts:
                if math.hypot(cx - px, cz - pz) < 28.0:
                    style = pstyle
                    break
            if style == 0 and area > 380.0:
                style = 6
            hm = float(h_hint) if h_hint > 2.5 else (fl_hint * 3.3 + 0.6 if fl_hint > 0 else (3.8 + h_hash * 3.2 if area < 130 else 6.8 + h_hash * 5.2))
            hm = max(3.4, min(24.0, hm))
            roof = 1 if ("hip" in roof_s or "gable" in roof_s or (style == 0 and area < 100 and h_hash > 0.72)) else (2 if style == 5 else 0)
            buildings.append({"pts": ring, "height": hm, "style": style, "roof": roof, "obb": obb, "area": area})

    print(f"  Road-cleared final buildings: {len(buildings)} (dropped {dropped} slivers)")
    con.execute("CREATE TEMP TABLE final_bldgs (g GEOMETRY);")
    for b in buildings:
        w = poly_to_wkt(b["pts"])
        if w:
            con.execute("INSERT INTO final_bldgs VALUES (ST_GeomFromText(?))", [w])
    ov_cnt = con.execute("SELECT count(*) FROM final_bldgs b CROSS JOIN road_lines r WHERE ST_Intersects(b.g, ST_Buffer(r.g, r.hw * 0.85))").fetchone()[0]
    print(f"  VERIFICATION: Buildings overlapping driveable asphalt = {ov_cnt}")

    grass_polys = []
    for subtype, gj in con.execute(
        f"""SELECT subtype, ST_AsGeoJSON(ST_GeomFromWKB(geom_wkb)) FROM "{DATA_RAW}/land_cover.parquet"
            WHERE subtype IN ('grass', 'forest', 'crop', 'shrub') AND ST_Intersects(ST_GeomFromWKB(geom_wkb), ST_GeomFromText('{box_ll_wkt}'))"""
    ).fetchall():
        for ring in parse_geom_to_polys_xz(gj):
            wkt = poly_to_wkt(ring)
            if not wkt:
                continue
            try:
                res = con.execute(f"SELECT ST_AsGeoJSON(ST_Intersection(ST_MakeValid(ST_GeomFromText(?)), ST_GeomFromText('{box_xz_wkt}')))", [wkt]).fetchone()
                if res and res[0]:
                    for pr in parse_planar_geojson_polys(res[0]):
                        pr = simplify_ring(pr, 0.65)
                        if 25.0 <= abs(signed_area(pr)) <= 180000.0 and 3 <= len(pr) <= 40:
                            grass_polys.append((1 if subtype == "forest" else 0, pr))
            except Exception:
                pass

    water_polys = []
    for subtype, wcls, gj in con.execute(
        f"""SELECT subtype, class, ST_AsGeoJSON(ST_Intersection(ST_GeomFromWKB(geom_wkb), ST_GeomFromText('{box_ll_wkt}')))
            FROM "{DATA_RAW}/water.parquet" WHERE ST_Intersects(ST_GeomFromWKB(geom_wkb), ST_GeomFromText('{box_ll_wkt}'))"""
    ).fetchall():
        if not gj:
            continue
        for ring in parse_geom_to_polys_xz(gj):
            ring = simplify_ring(ring, 0.35)
            if len(ring) >= 3 and abs(signed_area(ring)) >= 12.0:
                water_polys.append((0, ring))

    lc_grid = np.full((TERR_N, TERR_N), 2, dtype=np.uint8)
    for kind, ring in grass_polys:
        xs = [p[0] for p in ring]
        zs = [p[1] for p in ring]
        ix0 = max(0, int((min(xs) - MIN_X) / dx_cell))
        ix1 = min(TERR_N - 1, int((max(xs) - MIN_X) / dx_cell) + 1)
        iz0 = max(0, int((min(zs) - MIN_Z) / dz_cell))
        iz1 = min(TERR_N - 1, int((max(zs) - MIN_Z) / dz_cell) + 1)
        for iz in range(iz0, iz1 + 1):
            wz = MIN_Z + iz * dz_cell
            for ix in range(ix0, ix1 + 1):
                wx = MIN_X + ix * dx_cell
                if point_in_poly(wx, wz, ring):
                    lc_grid[iz, ix] = 1 if kind == 1 else 2

    bldg_obbs = [b["obb"] for b in buildings]
    bldg_grid = {}
    CELL = 40.0
    for bi, obb in enumerate(bldg_obbs):
        cx, cz, cy, sy, hx, hz = obb
        rad = math.hypot(hx, hz) + 6.0
        for gx in range(int((cx - rad) // CELL), int((cx + rad) // CELL) + 1):
            for gz in range(int((cz - rad) // CELL), int((cz + rad) // CELL) + 1):
                bldg_grid.setdefault((gx, gz), []).append(bi)

    def hits_any_building(x, z, pad_m=1.8):
        for bi in bldg_grid.get((int(x // CELL), int(z // CELL)), ()):
            cx, cz, cy, sy, hx, hz = bldg_obbs[bi]
            dx, dz = x - cx, z - cz
            lx = dx * cy - dz * sy
            lz = dx * sy + dz * cy
            if abs(lx) <= hx + pad_m and abs(lz) <= hz + pad_m:
                return True
        return False

    road_seg_grid = {}
    road_segs = []
    for r in roads:
        pts = r["pts"]
        sw = 1.6 if r["cls"] <= 3 else (0.95 if r["cls"] == 4 else 0.3)
        clear = r["hw"] + sw + 0.65
        for i in range(len(pts) - 1):
            ax, az = pts[i]
            bx, bz = pts[i + 1]
            si = len(road_segs)
            road_segs.append((ax, az, bx, bz, clear))
            for gx in range(int((min(ax, bx) - clear - 2) // CELL), int((max(ax, bx) + clear + 2) // CELL) + 1):
                for gz in range(int((min(az, bz) - clear - 2) // CELL), int((max(az, bz) + clear + 2) // CELL) + 1):
                    road_seg_grid.setdefault((gx, gz), []).append(si)

    def too_close_to_road(x, z, extra=0.0):
        for si in road_seg_grid.get((int(x // CELL), int(z // CELL)), ()):
            ax, az, bx, bz, clear = road_segs[si]
            vx, vz = bx - ax, bz - az
            l2 = vx * vx + vz * vz
            t = 0.0 if l2 < 1e-6 else max(0.0, min(1.0, ((x - ax) * vx + (z - az) * vz) / l2))
            if math.hypot(x - (ax + t * vx), z - (az + t * vz)) < clear + extra:
                return True
        return False

    def snap_to_road(tx, tz, max_cls=3):
        best = None
        best_d = float("inf")
        for r in roads:
            if r["cls"] > max_cls or r["is_bridge"]:
                continue
            pts = r["pts"]
            for i in range(len(pts) - 1):
                ax, az = pts[i]
                bx, bz = pts[i + 1]
                vx, vz = bx - ax, bz - az
                l = math.hypot(vx, vz)
                if l < 1.0:
                    continue
                t = max(0.1, min(0.9, ((tx - ax) * vx + (tz - az) * vz) / (l * l)))
                px, pz = ax + vx * t, az + vz * t
                if hits_any_building(px, pz, pad_m=2.6) or point_in_poly(px, pz, RVS_POLY_WORLD):
                    continue
                d = math.hypot(px - tx, pz - tz)
                if d < best_d:
                    best_d = d
                    best = (px, pz, math.atan2(-vx, -vz), d)
        return best

    trees = []
    tree_grid = {}
    rng = np.random.default_rng(771229)

    def try_add_tree(x, z, scale, seed, min_spacing=10.5):
        if not (MIN_X + 10 < x < MAX_X - 10 and MIN_Z + 10 < z < MAX_Z - 10):
            return False
        if point_in_poly(x, z, RVS_POLY_WORLD):
            return False
        ldx, ldz = x - RVS_OX, z - RVS_OZ
        dlx = ldx * RVS_CY - ldz * RVS_SY
        dlz = ldx * RVS_SY + ldz * RVS_CY
        if abs(dlx - 12.0) < 16.0 and 42.0 < dlz < 68.0:
            return False
        if too_close_to_road(x, z, extra=0.8) or hits_any_building(x, z, pad_m=2.1):
            return False
        if any(point_in_poly(x, z, wr) for _, wr in water_polys):
            return False
        gx, gz = int(x // 20.0), int(z // 20.0)
        for ox in (-1, 0, 1):
            for oz in (-1, 0, 1):
                for tx, tz in tree_grid.get((gx + ox, gz + oz), ()):
                    if math.hypot(x - tx, z - tz) < min_spacing:
                        return False
        trees.append((x, z, scale, seed))
        tree_grid.setdefault((gx, gz), []).append((x, z))
        return True

    for r in roads:
        if r["cls"] > 3 or r["is_bridge"]:
            continue
        pts = r["pts"]
        off = r["hw"] + 1.6 + 2.4
        acc = 0.0
        next_t = 9.0
        side = 1.0
        for i in range(len(pts) - 1):
            ax, az = pts[i]
            bx, bz = pts[i + 1]
            dx, dz = bx - ax, bz - az
            l = math.hypot(dx, dz)
            if l < 0.5:
                continue
            nx, nz = -dz / l, dx / l
            while acc + l >= next_t:
                t = (next_t - acc) / l
                try_add_tree(ax + dx * t + nx * off * side, az + dz * t + nz * off * side, float(rng.uniform(0.95, 1.48)), int(rng.integers(1, 10000)), 11.5)
                side = -side
                next_t += float(rng.uniform(16.0, 24.0))
            acc += l

    for kind, ring in grass_polys:
        xs = [p[0] for p in ring]
        zs = [p[1] for p in ring]
        step = 15.0 if kind == 1 else 26.0
        x = min(xs) + step * 0.5
        while x < max(xs):
            z = min(zs) + step * 0.5
            while z < max(zs):
                jx = x + float(rng.uniform(-4.0, 4.0))
                jz = z + float(rng.uniform(-4.0, 4.0))
                if point_in_poly(jx, jz, ring):
                    try_add_tree(jx, jz, float(rng.uniform(1.05, 1.6)), int(rng.integers(1, 10000)), 10.5)
                z += step
            x += step

    lamps = []
    for r in roads:
        if r["cls"] > 3 or r["is_bridge"]:
            continue
        pts = r["pts"]
        off = r["hw"] + 1.05
        acc = 0.0
        next_l = 14.0
        side = 1.0
        for i in range(len(pts) - 1):
            ax, az = pts[i]
            bx, bz = pts[i + 1]
            dx, dz = bx - ax, bz - az
            l = math.hypot(dx, dz)
            if l < 0.5:
                continue
            nx, nz = -dz / l, dx / l
            while acc + l >= next_l:
                t = (next_l - acc) / l
                lx = ax + dx * t + nx * off * side
                lz = az + dz * t + nz * off * side
                ldx, ldz = lx - RVS_OX, lz - RVS_OZ
                dlx = ldx * RVS_CY - ldz * RVS_SY
                dlz = ldx * RVS_SY + ldz * RVS_CY
                in_gate = abs(dlx - 12.0) < 9.5 and 42.0 < dlz < 60.0
                if not in_gate and not point_in_poly(lx, lz, RVS_POLY_WORLD) and not hits_any_building(lx, lz, pad_m=0.8):
                    lamps.append((lx, lz, math.atan2(-nx * side, -nz * side)))
                side = -side
                next_l += 36.0 if r["cls"] <= 2 else 46.0
            acc += l

    print(f"  Placed {len(trees)} trees + {len(lamps)} streetlamps, {len(grass_polys)} grass polys, {len(water_polys)} water polys")

    # Write www/terrain_rvs.bin
    out_terr = bytearray()
    out_terr += b"JTRN"
    out_terr += struct.pack("<HHffff", 1, TERR_N, MIN_X, MAX_X, MIN_Z, MAX_Z)
    out_terr += np.clip(np.round(heights * 20.0), -32767, 32767).astype(np.int16).ravel().tobytes()
    out_terr += lc_grid.ravel().tobytes()
    with open(os.path.join(WWW_DIR, "terrain_rvs.bin"), "wb") as f:
        f.write(out_terr)

    # Write www/focus_rvs.bin
    buf = bytearray()
    buf += b"JFOC"
    buf += struct.pack("<HHffff", 1, 0, MIN_X, MAX_X, MIN_Z, MAX_Z)
    buf += struct.pack("<IIIIIII", len(roads), len(junctions), len(buildings), len(grass_polys), len(water_polys), len(trees), len(lamps))
    for r in roads:
        pts = r["pts"]
        buf += struct.pack("<BBfH", r["cls"], 1 if r["is_bridge"] else 0, r["hw"], len(pts))
        for x, z in pts:
            buf += struct.pack("<ff", x, z)
    for wx, wz, hw, cls, deg, is_cross in junctions:
        buf += struct.pack("<fffBB", wx, wz, hw, cls, is_cross)
    for b in buildings:
        pts = b["pts"]
        cx, cz, cy, sy, hx, hz = b["obb"]
        buf += struct.pack("<fBBHffffff", b["height"], b["style"], b["roof"], len(pts), cx, cz, cy, sy, hx, hz)
        for x, z in pts:
            buf += struct.pack("<ff", x, z)
    for kind, ring in grass_polys:
        buf += struct.pack("<BBH", kind, 0, len(ring))
        for x, z in ring:
            buf += struct.pack("<ff", x, z)
    for kind, ring in water_polys:
        buf += struct.pack("<BBH", kind, 0, len(ring))
        for x, z in ring:
            buf += struct.pack("<ff", x, z)
    for tx, tz, sc, seed in trees:
        buf += struct.pack("<fffI", tx, tz, sc, seed)
    for lx, lz, yaw in lamps:
        buf += struct.pack("<fff", lx, lz, yaw)
    with open(os.path.join(WWW_DIR, "focus_rvs.bin"), "wb") as f:
        f.write(buf)
    print(f"Wrote www/terrain_rvs.bin ({len(out_terr):,} bytes) + www/focus_rvs.bin ({len(buf):,} bytes)")

    spawn_x, spawn_z = rvs_local_to_world(12.0, 53.5)
    court_x, court_z = rvs_local_to_world(17.0, -5.0)
    bball_x, bball_z = rvs_local_to_world(19.5, -24.0)
    # RVS car nose faces -Z local => (-sin(cyaw), -cos(cyaw)) = (sin(yaw), -cos(yaw))? Wait:
    # local -Z is (-RVS_SY, -RVS_CY). Car forward is (-sin(a), -cos(a)). So a = RVS_YAW!
    s_west = snap_to_road(2840.0, -4380.0, max_cls=3)
    s_east = snap_to_road(3190.0, -4360.0, max_cls=3)
    s_north = snap_to_road(3030.0, -4560.0, max_cls=3)
    s_south = snap_to_road(3040.0, -4120.0, max_cls=3)

    print("RVS KEY COORDS:")
    print(f"  Spawn: ({spawn_x:.2f}, {spawn_z:.2f}) yaw={RVS_YAW:.4f}")
    print(f"  Courtyard: ({court_x:.2f}, {court_z:.2f}) yaw={RVS_YAW:.4f}")
    for nm, s in [("West Mango St", s_west), ("East Mango St", s_east), ("North Siroman Rd", s_north), ("Dimna Rd South", s_south)]:
        if s:
            print(f"  {nm}: ({s[0]:.2f}, {s[1]:.2f}) yaw={s[2]:.4f}")

    radar = {
        "bounds": [MIN_X, MAX_X, MIN_Z, MAX_Z],
        "center": [CENTER_X, CENTER_Z],
        "roads": [[r["cls"], [[round(x, 1), round(z, 1)] for x, z in r["raw_pts"]]] for r in roads if r["cls"] <= 4],
        "grass": [[[round(x, 1), round(z, 1)] for x, z in ring] for _, ring in grass_polys[:40]],
        "water": [[[round(x, 1), round(z, 1)] for x, z in ring] for _, ring in water_polys],
        "buildings": [[round(b["obb"][0], 1), round(b["obb"][1], 1), round(b["obb"][4] * 2.0, 1), round(b["obb"][5] * 2.0, 1)] for b in buildings],
        "anchors": [
            {"id": 0, "name": "RVS Gate (Spawn)", "x": round(spawn_x, 1), "z": round(spawn_z, 1), "yaw": round(RVS_YAW, 3)},
            {"id": 1, "name": "RVS Courtyard", "x": round(court_x, 1), "z": round(court_z, 1), "yaw": round(RVS_YAW, 3)},
            {"id": 2, "name": "West Mango St", "x": round(s_west[0], 1), "z": round(s_west[1], 1), "yaw": round(s_west[2], 3)} if s_west else {"id": 2, "name": "RVS Court", "x": round(bball_x, 1), "z": round(bball_z, 1), "yaw": round(RVS_YAW, 3)},
            {"id": 3, "name": "East Mango St", "x": round(s_east[0], 1), "z": round(s_east[1], 1), "yaw": round(s_east[2], 3)} if s_east else {"id": 3, "name": "RVS Court", "x": round(bball_x, 1), "z": round(bball_z, 1), "yaw": round(RVS_YAW, 3)},
            {"id": 4, "name": "North Siroman Rd", "x": round(s_north[0], 1), "z": round(s_north[1], 1), "yaw": round(s_north[2], 3)} if s_north else {"id": 4, "name": "RVS Court", "x": round(bball_x, 1), "z": round(bball_z, 1), "yaw": round(RVS_YAW, 3)},
            {"id": 5, "name": "Dimna Rd South", "x": round(s_south[0], 1), "z": round(s_south[1], 1), "yaw": round(s_south[2], 3)} if s_south else {"id": 5, "name": "RVS Court", "x": round(bball_x, 1), "z": round(bball_z, 1), "yaw": round(RVS_YAW, 3)},
        ],
    }
    with open(os.path.join(WWW_DIR, "radar_rvs.json"), "w") as f:
        json.dump(radar, f, separators=(",", ":"))
    print(f"Wrote www/radar_rvs.json ({os.path.getsize(os.path.join(WWW_DIR, 'radar_rvs.json')):,} bytes)")


if __name__ == "__main__":
    main()
