#![no_std]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

pub const WORLD_WIDTH: f32 = 4200.0;
pub const WORLD_HEIGHT: f32 = 4200.0;
pub const GRID_STEP: f32 = 60.0;
pub const GRID_COLS: usize = 70;
pub const GRID_ROWS: usize = 70;
pub const VERT_COLS: usize = 71;
pub const VERT_ROWS: usize = 71;
pub const TILE_W: f32 = 68.0;
pub const TILE_H: f32 = 34.0;
pub const ELEV_SCALE: f32 = 56.0;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct VisibleTile {
    pub px: f32,
    pub py: f32,
    pub extrude: f32,
    pub biome_id: u32,
}

#[repr(C)]
pub struct IsoEngineState {
    pub elev_grid: [f32; VERT_COLS * VERT_ROWS],
    pub moist_grid: [f32; VERT_COLS * VERT_ROWS],
    pub tile_iso_x: [f32; GRID_COLS * GRID_ROWS],
    pub tile_iso_y: [f32; GRID_COLS * GRID_ROWS],
    pub tile_extrude: [f32; GRID_COLS * GRID_ROWS],
    pub tile_biome: [u8; GRID_COLS * GRID_ROWS],
    pub visible_tiles: [VisibleTile; 1024],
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
    let gx = (wx / GRID_STEP).clamp(0.0, 69.999);
    let gy = (wy / GRID_STEP).clamp(0.0, 69.999);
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
    sample_grid(0x05000 as *const f32, wx, wy)
}

#[no_mangle]
pub unsafe extern "C" fn cull_visible_tiles(
    cam_x: f32,
    cam_y: f32,
    view_w: f32,
    view_h: f32,
    min_col: i32,
    max_col: i32,
    min_row: i32,
    max_row: i32,
) -> i32 {
    let min_x = cam_x - 80.0;
    let max_x = cam_x + view_w + 80.0;
    let min_y = cam_y - 110.0;
    let max_y = cam_y + view_h + 110.0;

    let tile_x_ptr = 0x0A000 as *const f32;
    let tile_y_ptr = 0x0F000 as *const f32;
    let tile_ext_ptr = 0x14000 as *const f32;
    let tile_biome_ptr = 0x19000 as *const u8;
    let mut out_ptr = 0x1A400 as *mut VisibleTile;

    let mut count: i32 = 0;
    let mut row = min_row;
    while row <= max_row {
        let mut col = min_col;
        while col <= max_col {
            if count >= 1024 {
                break;
            }
            let t_idx = (row * 70 + col) as usize;
            let px = *tile_x_ptr.add(t_idx);
            let py = *tile_y_ptr.add(t_idx);

            if !(px < min_x || px > max_x || py < min_y || py > max_y) {
                let extrude = *tile_ext_ptr.add(t_idx);
                let biome_id = *tile_biome_ptr.add(t_idx) as u32;
                out_ptr.write(VisibleTile {
                    px,
                    py,
                    extrude,
                    biome_id,
                });
                out_ptr = out_ptr.add(1);
                count += 1;
            }
            col += 1;
        }
        row += 1;
    }
    count
}
