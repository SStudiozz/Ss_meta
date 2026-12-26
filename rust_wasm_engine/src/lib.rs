use rayon::prelude::*;
use wasm_bindgen::prelude::*;

#[cfg(feature = "parallel")]
pub use wasm_bindgen_rayon::init_thread_pool;

#[wasm_bindgen]
#[inline]
pub fn dist2d(x1: f32, z1: f32, x2: f32, z2: f32) -> f32 {
    let dx = x2 - x1;
    let dz = z2 - z1;
    (dx * dx + dz * dz).sqrt()
}

#[wasm_bindgen]
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[wasm_bindgen]
#[inline]
pub fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
    x.max(lo).min(hi)
}

#[wasm_bindgen]
#[inline]
pub fn box_clear(px: f32, pz: f32, r: f32, min_x: f32, max_x: f32, min_z: f32, max_z: f32) -> i32 {
    if px + r > min_x && px - r < max_x && pz + r > min_z && pz - r < max_z {
        0
    } else {
        1
    }
}

/// AABB obstacle layout: packed [min_x, max_x, min_z, max_z] per pillar/wall.
#[wasm_bindgen]
pub fn resolve_move_col(
    px: f32,
    pz: f32,
    dx: f32,
    dz: f32,
    r: f32,
    aabbs: &[f32],
    out_pos: &mut [f32],
) {
    let mut nx = (px + dx).clamp(-59.2, 59.2);
    let mut nz = (pz + dz).clamp(-47.2, 47.2);

    let blocked = |tx: f32, tz: f32| -> bool {
        if aabbs.len() >= 256 {
            aabbs
                .par_chunks_exact(4)
                .any(|b| box_clear(tx, tz, r, b[0], b[1], b[2], b[3]) == 0)
        } else {
            aabbs
                .chunks_exact(4)
                .any(|b| box_clear(tx, tz, r, b[0], b[1], b[2], b[3]) == 0)
        }
    };

    if blocked(nx, pz) {
        nx = px;
    }
    if blocked(nx, nz) {
        nz = pz;
    }

    if out_pos.len() >= 2 {
        out_pos[0] = nx;
        out_pos[1] = nz;
    }
}

/// Parallel batch update for falling debris particles.
/// state: packed [x, y, z, vx, vy, vz] per particle (length = count * 6).
#[wasm_bindgen]
pub fn step_debris_parallel(state: &mut [f32], dt: f32, gravity: f32, floor_y: f32) {
    state.par_chunks_exact_mut(6).for_each(|p| {
        p[4] -= gravity * dt;
        p[0] += p[3] * dt;
        p[1] += p[4] * dt;
        p[2] += p[5] * dt;

        if p[1] < floor_y {
            p[1] = floor_y;
            p[4] = -p[4] * 0.34;
            p[3] *= 0.72;
            p[5] *= 0.72;
            if p[4].abs() < 0.08 {
                p[4] = 0.0;
            }
        }
    });
}

/// Parallel frustum/distance culling mask for garage meshes or lights.
/// positions: packed [x, z] per item (length = count * 2).
/// out_visible: 1 if within max_dist, else 0.
#[wasm_bindgen]
pub fn cull_distance_parallel(
    cam_x: f32,
    cam_z: f32,
    max_dist: f32,
    positions: &[f32],
    out_visible: &mut [u8],
) {
    let max_d2 = max_dist * max_dist;
    positions
        .par_chunks_exact(2)
        .zip(out_visible.par_iter_mut())
        .for_each(|(pos, vis)| {
            let dx = pos[0] - cam_x;
            let dz = pos[1] - cam_z;
            *vis = if dx * dx + dz * dz <= max_d2 { 1 } else { 0 };
        });
}
