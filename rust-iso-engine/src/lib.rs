#![no_std]
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

pub const WORLD_WIDTH: f32 = 7200.0;
pub const WORLD_HEIGHT: f32 = 7200.0;
pub const GRID_STEP: f32 = 60.0;
pub const GRID_COLS: usize = 120;
pub const GRID_ROWS: usize = 120;
pub const VERT_COLS: usize = 121;
pub const VERT_ROWS: usize = 121;
pub const TILE_W: f32 = 68.0;
pub const TILE_H: f32 = 34.0;
pub const ELEV_SCALE: f32 = 64.0;
pub const MAX_PLATFORMS: usize = 256;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct IsoPlatform {
    pub x: f32,
    pub y: f32,
    pub half_w: f32,
    pub half_d: f32,
    pub z_base: f32,
    pub z_top: f32,
    pub move_amp_x: f32,
    pub move_amp_y: f32,
    pub move_amp_z: f32,
    pub move_freq: f32,
    pub phase: f32,
    pub kind: u32, // 0: stone slab, 1: floating ruin, 2: bounce pad, 3: moving bridge, 4: ice/crumbling
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct PhysicsResult {
    pub floor_z: f32,
    pub bounce_impulse: f32,
    pub hit_platform_idx: i32,
    pub blocked_wall: u32,
}

// Memory Map (64KB pages: 6 pages = 393,216 bytes):
// 0x00000: elev_grid      (121 * 121 * 4 = 58,564 bytes)
// 0x0F000: moist_grid     (121 * 121 * 4 = 58,564 bytes)
// 0x1E000: tile_iso_x     (120 * 120 * 4 = 57,600 bytes)
// 0x2D000: tile_iso_y     (120 * 120 * 4 = 57,600 bytes)
// 0x3C000: tile_extrude   (120 * 120 * 4 = 57,600 bytes)
// 0x4B000: tile_biome     (120 * 120 * 1 = 14,400 bytes)
// 0x4F000: platforms      (256 * 48 = 12,288 bytes)
// 0x52000: physics_out    (16 bytes)

#[no_mangle]
pub extern "C" fn world_to_iso_x(wx: f32, wy: f32) -> f32 {
    ((wx - wy) / GRID_STEP) * (TILE_W * 0.5)
}

#[no_mangle]
pub extern "C" fn world_to_iso_y(wx: f32, wy: f32, elev: f32) -> f32 {
    let lift = if elev > 0.18 { (elev - 0.18) * ELEV_SCALE } else { 0.0 };
    ((wx + wy) / GRID_STEP) * (TILE_H * 0.5) - lift
}

#[inline(always)]
unsafe fn sample_grid(base_ptr: *const f32, wx: f32, wy: f32) -> f32 {
    let gx = (wx / GRID_STEP).clamp(0.0, 119.999);
    let gy = (wy / GRID_STEP).clamp(0.0, 119.999);
    let c0 = gx as usize;
    let r0 = gy as usize;
    let fx = gx - (c0 as f32);
    let fy = gy - (r0 as f32);

    let idx = r0 * VERT_COLS + c0;
    let v00 = *base_ptr.add(idx);
    let v10 = *base_ptr.add(idx + 1);
    let v01 = *base_ptr.add(idx + VERT_COLS);
    let v11 = *base_ptr.add(idx + VERT_COLS + 1);

    let top = v00 + (v10 - v00) * fx;
    let bot = v01 + (v11 - v01) * fx;
    top + (bot - top) * fy
}

#[no_mangle]
pub unsafe extern "C" fn sample_elev(wx: f32, wy: f32) -> f32 {
    sample_grid(0x00000 as *const f32, wx, wy)
}

#[no_mangle]
pub unsafe extern "C" fn sample_moist(wx: f32, wy: f32) -> f32 {
    sample_grid(0x0F000 as *const f32, wx, wy)
}

#[inline(always)]
fn fast_sin(mut x: f32) -> f32 {
    const PI: f32 = 3.14159265;
    const TWO_PI: f32 = 6.2831853;
    x = x % TWO_PI;
    if x > PI { x -= TWO_PI; }
    if x < -PI { x += TWO_PI; }
    let x2 = x * x;
    x * (1.0 - x2 * (0.16666667 - x2 * (0.00833333 - x2 * 0.0001984)))
}

#[no_mangle]
pub unsafe extern "C" fn resolve_iso_platform_physics(
    wx: f32,
    wy: f32,
    wz: f32,
    vz: f32,
    platform_count: usize,
    time_sec: f32,
) {
    let plats = 0x4F000 as *const IsoPlatform;
    let out = 0x52000 as *mut PhysicsResult;

    let mut best_floor: f32 = 0.0;
    let mut bounce: f32 = 0.0;
    let mut hit_idx: i32 = -1;
    let mut blocked: u32 = 0;

    let count = if platform_count > MAX_PLATFORMS { MAX_PLATFORMS } else { platform_count };
    let mut i = 0;
    while i < count {
        let p = &*plats.add(i);
        let s = fast_sin(time_sec * p.move_freq + p.phase);
        let px = p.x + p.move_amp_x * s;
        let py = p.y + p.move_amp_y * s;
        let pz_top = p.z_top + p.move_amp_z * s;
        let pz_base = p.z_base + p.move_amp_z * s;

        let dx = (wx - px).abs();
        let dy = (wy - py).abs();

        if dx <= p.half_w + 12.0 && dy <= p.half_d + 12.0 {
            if vz <= 0.0 && wz >= pz_top - 14.0 && pz_top >= best_floor {
                best_floor = pz_top;
                hit_idx = i as i32;
                if p.kind == 2 {
                    bounce = 560.0; // Bounce pad launch impulse
                }
            } else if wz + 28.0 > pz_base && wz < pz_top - 14.0 {
                blocked = 1;
            }
        }
        i += 1;
    }

    out.write(PhysicsResult {
        floor_z: best_floor,
        bounce_impulse: bounce,
        hit_platform_idx: hit_idx,
        blocked_wall: blocked,
    });
}
