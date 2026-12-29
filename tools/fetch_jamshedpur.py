#!/usr/bin/env python3
"""
Fetches real Jamshedpur geospatial layers into data_raw/ (excluded from git & Cloud Run):
  1. AWS Terrarium DEM heightmap (z12, covering Jamshedpur + Dalma Hills + Dimna Lake)
  2. Overture Maps release/2026-12-16.0 via DuckDB S3 HTTP range requests:
       - buildings (Google Open Buildings + Microsoft ML + OSM merged!)
       - places (schools, colleges, hospitals, malls, markets, temples, stations, stadiums)
       - base/land_use, base/land_cover, base/water, base/infrastructure
"""

from __future__ import annotations

import io
import math
import time
import urllib.request
from pathlib import Path

import duckdb
import numpy as np
from PIL import Image

OUT = Path(__file__).resolve().parent.parent / "data_raw"
OUT.mkdir(parents=True, exist_ok=True)

RELEASE = "2026-12-16.0"
S3 = f"s3://overturemaps-us-west-2/release/{RELEASE}"

# Padded city bbox matching Sakchi origin (-6400..6600 X, -7000..6000 Z)
LON_MIN, LON_MAX = 86.132, 86.276
LAT_MIN, LAT_MAX = 22.742, 22.878

# Wider DEM bbox so the real Dalma Hills massif rises behind Dimna Lake & Mango
DEM_LON_MIN, DEM_LON_MAX = 86.06, 86.35
DEM_LAT_MIN, DEM_LAT_MAX = 22.69, 22.94


def ll_to_tile(lat: float, lon: float, z: int) -> tuple[int, int]:
    n = 1 << z
    x = int((lon + 180.0) / 360.0 * n)
    r = math.radians(lat)
    y = int((1.0 - math.log(math.tan(r) + 1.0 / math.cos(r)) / math.pi) / 2.0 * n)
    return x, y


def fetch_dem() -> None:
    z = 12
    x0, y1 = ll_to_tile(DEM_LAT_MIN, DEM_LON_MIN, z)
    x1, y0 = ll_to_tile(DEM_LAT_MAX, DEM_LON_MAX, z)
    w_tiles = x1 - x0 + 1
    h_tiles = y1 - y0 + 1
    print(f"[DEM] Downloading {w_tiles}x{h_tiles} Terrarium z{z} tiles ({x0}..{x1}, {y0}..{y1})...", flush=True)
    mosaic = np.zeros((h_tiles * 256, w_tiles * 256), dtype=np.float32)
    for ty in range(y0, y1 + 1):
        for tx in range(x0, x1 + 1):
            url = f"https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{tx}/{ty}.png"
            with urllib.request.urlopen(url, timeout=30) as resp:
                img = Image.open(io.BytesIO(resp.read())).convert("RGB")
            arr = np.asarray(img, dtype=np.float32)
            elev = (arr[:, :, 0] * 256.0 + arr[:, :, 1] + arr[:, :, 2] / 256.0) - 32768.0
            ry = (ty - y0) * 256
            rx = (tx - x0) * 256
            mosaic[ry : ry + 256, rx : rx + 256] = elev

    # Store WebMercator tile bounds for exact lat/lon lookup during baking
    out_path = OUT / "dem_z12.npz"
    np.savez_compressed(out_path, elev=mosaic, z=z, x0=x0, y0=y0, x1=x1, y1=y1)
    print(
        f"[DEM] Saved {out_path.name} shape={mosaic.shape} "
        f"min={mosaic.min():.1f}m max={mosaic.max():.1f}m",
        flush=True,
    )


def fetch_overture() -> None:
    t0 = time.time()
    con = duckdb.connect()
    con.execute("INSTALL spatial; LOAD spatial;")
    con.execute("INSTALL httpfs; LOAD httpfs;")
    con.execute("SET s3_region='us-west-2';")
    con.execute("SET enable_progress_bar=false;")

    bbox_sql = (
        f"bbox.xmin <= {LON_MAX} AND bbox.xmax >= {LON_MIN} "
        f"AND bbox.ymin <= {LAT_MAX} AND bbox.ymax >= {LAT_MIN}"
    )

    jobs = [
        (
            "places",
            f"{S3}/theme=places/type=place/*",
            f"""
            SELECT
                id,
                names.primary AS name,
                basic_category AS cat,
                taxonomy.primary AS tax,
                ST_X(geometry) AS lon,
                ST_Y(geometry) AS lat,
                confidence
            FROM read_parquet('{S3}/theme=places/type=place/*', filename=false, hive_partitioning=1)
            WHERE {bbox_sql}
            """,
            "places.parquet",
        ),
        (
            "land_use",
            f"{S3}/theme=base/type=land_use/*",
            f"""
            SELECT
                id,
                subtype,
                class,
                names.primary AS name,
                ST_AsWKB(geometry) AS geom_wkb
            FROM read_parquet('{S3}/theme=base/type=land_use/*', filename=false, hive_partitioning=1)
            WHERE {bbox_sql}
            """,
            "land_use.parquet",
        ),
        (
            "land_cover",
            f"{S3}/theme=base/type=land_cover/*",
            f"""
            SELECT
                id,
                subtype,
                ST_AsWKB(geometry) AS geom_wkb
            FROM read_parquet('{S3}/theme=base/type=land_cover/*', filename=false, hive_partitioning=1)
            WHERE {bbox_sql}
            """,
            "land_cover.parquet",
        ),
        (
            "water",
            f"{S3}/theme=base/type=water/*",
            f"""
            SELECT
                id,
                subtype,
                class,
                names.primary AS name,
                ST_AsWKB(geometry) AS geom_wkb
            FROM read_parquet('{S3}/theme=base/type=water/*', filename=false, hive_partitioning=1)
            WHERE {bbox_sql}
            """,
            "water.parquet",
        ),
        (
            "infrastructure",
            f"{S3}/theme=base/type=infrastructure/*",
            f"""
            SELECT
                id,
                subtype,
                class,
                names.primary AS name,
                ST_AsWKB(geometry) AS geom_wkb
            FROM read_parquet('{S3}/theme=base/type=infrastructure/*', filename=false, hive_partitioning=1)
            WHERE {bbox_sql}
            """,
            "infrastructure.parquet",
        ),
        (
            "buildings",
            f"{S3}/theme=buildings/type=building/*",
            f"""
            SELECT
                id,
                subtype,
                class,
                height,
                num_floors,
                roof_shape,
                names.primary AS name,
                bbox.xmin AS xmin,
                bbox.ymin AS ymin,
                bbox.xmax AS xmax,
                bbox.ymax AS ymax,
                ST_AsWKB(geometry) AS geom_wkb
            FROM read_parquet('{S3}/theme=buildings/type=building/*', filename=false, hive_partitioning=1)
            WHERE {bbox_sql}
            """,
            "buildings.parquet",
        ),
    ]

    for label, _src, sql, fname in jobs:
        out_p = OUT / fname
        s = time.time()
        print(f"[Overture] Querying {label} -> {fname} ...", flush=True)
        try:
            con.execute(f"COPY ({sql}) TO '{out_p}' (FORMAT PARQUET, COMPRESSION ZSTD)")
            cnt = con.execute(f"SELECT COUNT(*) FROM read_parquet('{out_p}')").fetchone()[0]
            sz_mb = out_p.stat().st_size / (1024 * 1024)
            print(f"[Overture] {label}: {cnt:,} rows ({sz_mb:.2f} MB) in {time.time() - s:.1f}s", flush=True)
        except Exception as e:
            print(f"[Overture] ERROR on {label}: {e}", flush=True)

    print(f"[Overture] Total elapsed: {time.time() - t0:.1f}s", flush=True)


if __name__ == "__main__":
    fetch_dem()
    fetch_overture()
