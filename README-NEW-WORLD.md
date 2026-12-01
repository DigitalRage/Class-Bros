# Class-Bros: The Shattered Crown World

This revision replaces the previous radial island-and-river terrain formula with a new deterministic procedural continent generator.

## New world shape

- A sweeping, broken volcanic mountain backbone with high alpine peaks.
- A northern ridge belt and a tall eastern escarpment.
- A winding main canyon with branching tributary ravines.
- Eroded mesa shelves and stepped basalt highlands.
- A lower, gentler starter basin around the initial spawn area.
- An irregular coastal shelf and ocean falloff.
- Moisture fields that feed the existing biome selection system.

The world remains 72,000 × 72,000 world units so existing gameplay coordinates, player progression, enemy placement, portals, and multiplayer assumptions remain compatible. This does **not** mean the old grid map still defines the world: the new continuous procedural height function defines the landforms. A 400-unit sampling lattice is used only to sample/cache the continuous heightfield for rendering and gameplay. The renderer projects actual X/Y/Z terrain vertices; the sampling lattice is not a set of flat tile platforms.

## Stronger vertical scale

Terrain elevation scale is increased from 64 to 220 screen-space units per normalized elevation unit. The WebGL terrain vertex Z mapping uses the same scale. Steep faces receive slope-aware shading, and the renderer's visible sample window is adjusted for the denser 400-unit mesh spacing.

## Performance notes

- Height and moisture samples are precomputed into typed arrays (181 × 181 vertices).
- Terrain geometry is culled to the camera neighborhood and uploaded to the GPU as a dynamic vertex buffer.
- Terrain sectors are sized for the new 180 × 180 sample layout.
- The world generator is deterministic and uses no network assets or runtime downloads.
- The Rust/WASM kernel is still not bundled/compiled in this environment; the JavaScript generator remains the active path unless a compatible WASM build is supplied.

## Verification

The inline JavaScript blocks pass `node --check`. A deterministic terrain sampling smoke test produced elevations from approximately 0.14 to 1.16, including ocean samples and high alpine peak samples, while the initial spawn region remains in the walkable lowland range. A full browser/GPU visual test is still required on the target machine.
