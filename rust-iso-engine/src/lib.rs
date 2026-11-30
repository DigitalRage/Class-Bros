#![no_std]
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! { loop {} }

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

// Reserve the first 64 KiB for Rust/wasm-ld metadata; keep these offsets synchronized with index.html.
pub const ELEV_OFFSET: usize = 0x10000;
pub const MOIST_OFFSET: usize = 0x1F000;
pub const TILE_X_OFFSET: usize = 0x2E000;
pub const TILE_Y_OFFSET: usize = 0x3D000;
pub const TILE_EXTRUDE_OFFSET: usize = 0x4C000;
pub const TILE_BIOME_OFFSET: usize = 0x5B000;
pub const PLATFORMS_OFFSET: usize = 0x5F000;
pub const PHYSICS_OUT_OFFSET: usize = 0x62000;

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
    sample_grid(ELEV_OFFSET as *const f32, wx, wy)
}

#[no_mangle]
pub unsafe extern "C" fn sample_moist(wx: f32, wy: f32) -> f32 {
    sample_grid(MOIST_OFFSET as *const f32, wx, wy)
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
    let platforms = PLATFORMS_OFFSET as *const IsoPlatform;
    let output = PHYSICS_OUT_OFFSET as *mut PhysicsResult;

    let mut best_floor: f32 = 0.0;
    let mut bounce: f32 = 0.0;
    let mut hit_idx: i32 = -1;
    let mut blocked: u32 = 0;

    let count = platform_count.min(MAX_PLATFORMS);
    let mut i = 0;
    while i < count {
        let p = &*platforms.add(i);
        let s = fast_sin(time_sec * p.move_freq + p.phase);
        let px = p.x + p.move_amp_x * s;
        let py = p.y + p.move_amp_y * s;
        let top = p.z_top + p.move_amp_z * s;
        let base = p.z_base + p.move_amp_z * s;

        if (wx - px).abs() <= p.half_w + 12.0 && (wy - py).abs() <= p.half_d + 12.0 {
            if vz <= 0.0 && wz >= top - 14.0 && top >= best_floor {
                best_floor = top;
                hit_idx = i as i32;
                if p.kind == 2 {
                    bounce = 560.0;
                }
            } else if wz + 28.0 > base && wz < top - 14.0 {
                blocked = 1;
            }
        }
        i += 1;
    }

    output.write(PhysicsResult {
        floor_z: best_floor,
        bounce_impulse: bounce,
        hit_platform_idx: hit_idx,
        blocked_wall: blocked,
    });
}
