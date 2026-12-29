//! Exact 2D rigid-body collision primitives (OBB + Circle) with inside-box escape
//! and line-of-sight ray-casting for chase camera wall avoidance.

#[derive(Clone, Copy, Debug)]
pub struct Obb {
    pub cx: f32,
    pub cz: f32,
    pub cos_y: f32,
    pub sin_y: f32,
    pub hx: f32,
    pub hz: f32,
}

impl Obb {
    /// Construct an OBB matching `CampusFrame::b` and `MeshBuilder::add_box_yaw`:
    /// world offset `(dx, dz)` from `(cx, cz)` maps to local `(lx, lz)`:
    ///   lx = dx * cos(yaw) - dz * sin(yaw)
    ///   lz = dx * sin(yaw) + dz * cos(yaw)
    #[inline]
    pub fn from_yaw(cx: f32, cz: f32, yaw: f32, hx: f32, hz: f32) -> Self {
        let (sin_y, cos_y) = yaw.sin_cos();
        Self { cx, cz, cos_y, sin_y, hx, hz }
    }

    #[inline]
    pub fn broad_radius(&self) -> f32 {
        (self.hx * self.hx + self.hz * self.hz).sqrt()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Circle {
    pub cx: f32,
    pub cz: f32,
    pub r: f32,
}

#[derive(Default)]
pub struct Colliders {
    pub obbs: Vec<Obb>,
    pub circles: Vec<Circle>,
}

impl Colliders {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.obbs.clear();
        self.circles.clear();
    }

    pub fn extend_from(&mut self, other: &Colliders) {
        self.obbs.extend_from_slice(&other.obbs);
        self.circles.extend_from_slice(&other.circles);
    }
}

/// Resolves a moving circle `(px, pz, r)` against an oriented bounding box.
/// Handles BOTH shallow edge overlap AND full interior penetration (minimum penetration axis)
/// so fast cars can NEVER ghost through buildings or thin compound walls.
/// Returns `Some(impact_speed)` if a solid collision occurred.
#[inline]
pub fn resolve_circle_obb(
    px: &mut f32,
    pz: &mut f32,
    vx: &mut f32,
    vz: &mut f32,
    car_r: f32,
    b: &Obb,
) -> Option<f32> {
    let dxw = *px - b.cx;
    let dzw = *pz - b.cz;
    // Quick broad-phase rejection
    let max_r = b.hx.max(b.hz) * 1.45 + car_r + 0.5;
    if dxw.abs() > max_r || dzw.abs() > max_r {
        return None;
    }

    // Transform into OBB local frame
    let lx = dxw * b.cos_y - dzw * b.sin_y;
    let lz = dxw * b.sin_y + dzw * b.cos_y;

    let clx = lx.clamp(-b.hx, b.hx);
    let clz = lz.clamp(-b.hz, b.hz);
    let dlx = lx - clx;
    let dlz = lz - clz;
    let d2 = dlx * dlx + dlz * dlz;

    let (nlx, nlz, pen) = if d2 > 1e-6 {
        if d2 >= car_r * car_r {
            return None;
        }
        let d = d2.sqrt();
        (dlx / d, dlz / d, car_r - d)
    } else {
        // Inside OBB! Escape strictly along the minimum penetration axis!
        let pen_x = b.hx - lx.abs();
        let pen_z = b.hz - lz.abs();
        if pen_x < pen_z {
            let sx = if lx >= 0.0 { 1.0 } else { -1.0 };
            (sx, 0.0, pen_x + car_r)
        } else {
            let sz = if lz >= 0.0 { 1.0 } else { -1.0 };
            (0.0, sz, pen_z + car_r)
        }
    };

    // Transform outward normal back to world XZ (inverse rotation: transpose of [cos -sin; sin cos])
    let nwx = nlx * b.cos_y + nlz * b.sin_y;
    let nwz = -nlx * b.sin_y + nlz * b.cos_y;

    *px += nwx * pen;
    *pz += nwz * pen;

    let vn = *vx * nwx + *vz * nwz;
    if vn < 0.0 {
        let bounce = if vn.abs() > 4.0 { 1.24 } else { 1.02 };
        *vx -= bounce * vn * nwx;
        *vz -= bounce * vn * nwz;
        // Mild tangential scrape damping
        let tx = -nwz;
        let tz = nwx;
        let vt = *vx * tx + *vz * tz;
        let scrape = vt * 0.08;
        *vx -= scrape * tx;
        *vz -= scrape * tz;
        Some(vn.abs())
    } else {
        None
    }
}

/// Resolves a moving circle `(px, pz, r)` against a static circle `(c.cx, c.cz, c.r)`.
#[inline]
pub fn resolve_circle_circle(
    px: &mut f32,
    pz: &mut f32,
    vx: &mut f32,
    vz: &mut f32,
    car_r: f32,
    c: &Circle,
) -> Option<f32> {
    let min_d = car_r + c.r;
    let dx = *px - c.cx;
    let dz = *pz - c.cz;
    if dx.abs() > min_d || dz.abs() > min_d {
        return None;
    }
    let d2 = dx * dx + dz * dz;
    if d2 >= min_d * min_d {
        return None;
    }
    let (nx, nz, pen) = if d2 > 1e-6 {
        let d = d2.sqrt();
        (dx / d, dz / d, min_d - d)
    } else {
        (1.0, 0.0, min_d)
    };
    *px += nx * pen;
    *pz += nz * pen;
    let vn = *vx * nx + *vz * nz;
    if vn < 0.0 {
        let bounce = if vn.abs() > 4.0 { 1.26 } else { 1.04 };
        *vx -= bounce * vn * nx;
        *vz -= bounce * vn * nz;
        Some(vn.abs())
    } else {
        None
    }
}

/// Ray-cast segment `p(t) = (ox, oz) + t * (dx, dz)` for `t in [0, max_t]` against all OBBs.
/// Returns the smallest hit `t` so the chase camera stops cleanly outside buildings/walls.
pub fn ray_cast_obbs(ox: f32, oz: f32, dx: f32, dz: f32, max_t: f32, obbs: &[Obb]) -> f32 {
    let mut best = max_t;
    for b in obbs {
        // Quick midpoint distance check
        let mid_t = best * 0.5;
        let mx = ox + dx * mid_t - b.cx;
        let mz = oz + dz * mid_t - b.cz;
        let br = b.broad_radius() + mid_t + 1.5;
        if mx.abs() > br || mz.abs() > br {
            continue;
        }

        // Transform ray into OBB local frame
        let rpx = ox - b.cx;
        let rpz = oz - b.cz;
        let lox = rpx * b.cos_y - rpz * b.sin_y;
        let loz = rpx * b.sin_y + rpz * b.cos_y;
        let ldx = dx * b.cos_y - dz * b.sin_y;
        let ldz = dx * b.sin_y + dz * b.cos_y;

        let mut tmin = 0.0_f32;
        let mut tmax = best;

        // X slab
        if ldx.abs() < 1e-6 {
            if lox.abs() > b.hx {
                continue;
            }
        } else {
            let inv = 1.0 / ldx;
            let mut t1 = (-b.hx - lox) * inv;
            let mut t2 = (b.hx - lox) * inv;
            if t1 > t2 {
                core::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                continue;
            }
        }

        // Z slab
        if ldz.abs() < 1e-6 {
            if loz.abs() > b.hz {
                continue;
            }
        } else {
            let inv = 1.0 / ldz;
            let mut t1 = (-b.hz - loz) * inv;
            let mut t2 = (b.hz - loz) * inv;
            if t1 > t2 {
                core::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                continue;
            }
        }

        if tmin > 0.05 && tmin < best {
            best = tmin;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obb_blocks_outside_hit() {
        let wall = Obb::from_yaw(0.0, 0.0, 0.0, 5.0, 0.35);
        let (mut x, mut z, mut vx, mut vz) = (0.0, 1.5, 0.0, -20.0);
        let hit = resolve_circle_obb(&mut x, &mut z, &mut vx, &mut vz, 1.48, &wall);
        assert!(hit.is_some());
        assert!(z >= 0.35 + 1.48 - 1e-3, "car must be pushed outside wall: z={z}");
        assert!(vz > 0.0, "car velocity must bounce back: vz={vz}");
    }

    #[test]
    fn obb_escapes_center_inside_wide_building() {
        let bldg = Obb::from_yaw(10.0, 10.0, 0.3, 12.0, 8.0);
        let (mut x, mut z, mut vx, mut vz) = (10.0, 10.0, 15.0, 0.0);
        let hit = resolve_circle_obb(&mut x, &mut z, &mut vx, &mut vz, 1.48, &bldg);
        // Car center inside must ALWAYS be pushed outside to local |lz| >= hz + car_r or |lx| >= hx + car_r
        let dx = x - bldg.cx;
        let dz = z - bldg.cz;
        let lx = dx * bldg.cos_y - dz * bldg.sin_y;
        let lz = dx * bldg.sin_y + dz * bldg.cos_y;
        assert!(lx.abs() >= bldg.hx + 1.47 || lz.abs() >= bldg.hz + 1.47, "lx={lx}, lz={lz}");
        let _ = hit;
    }

    #[test]
    fn circle_blocks_tree_trunk() {
        let tree = Circle { cx: 0.0, cz: 0.0, r: 0.55 };
        let (mut x, mut z, mut vx, mut vz) = (0.0, 1.2, 0.0, -10.0);
        let hit = resolve_circle_circle(&mut x, &mut z, &mut vx, &mut vz, 1.48, &tree);
        assert!(hit.is_some());
        assert!(x.hypot(z) >= 2.02, "car must clear trunk radius + car_r");
    }

    #[test]
    fn ray_cast_stops_camera_before_wall() {
        let wall = Obb::from_yaw(0.0, -5.0, 0.0, 10.0, 0.5);
        let t = ray_cast_obbs(0.0, 0.0, 0.0, -1.0, 10.0, &[wall]);
        assert!((t - 4.5).abs() < 1e-2, "expected camera hit at t=4.5, got {t}");
    }
}
