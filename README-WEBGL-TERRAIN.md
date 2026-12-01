# Class-Bros GPU terrain update

This revision adds a browser-native WebGL terrain path for isometric mode while retaining the existing Canvas renderer as a compatibility fallback. The WebGL vertex buffer now stores world-space X/Y/Z positions; the vertex shader applies the isometric orthographic camera.

## What changed

- Added a transparent, GPU-backed terrain canvas beneath the existing gameplay canvas. The existing canvas remains responsible for players, enemies, effects, HUD, props, and other game elements.
- Replaced the opaque pre-baked 2D terrain sectors with a per-frame visible-region mesh made of terrain triangles when WebGL is available.
- Terrain corner vertices use independently sampled elevations, producing a continuous heightfield rather than flat center-sampled tiles.
- The WebGL vertex shader projects world-space coordinates into the isometric view; cave tunnel cross-sections use world-space lateral and vertical axes.
- Terrain cells inside the authored cave corridors are omitted from the surface mesh, exposing the underground mesh.
- Added triangulated tunnel cross-sections along cave paths, including floor, side-wall, and roof surfaces, with world-space depth and vertical clearance.
- Kept the old Canvas terrain/cave renderer as fallback when WebGL initialization is unavailable.
- Kept the existing Rust/WASM kernel source and build workflow. It remains optional until built with the Rust `wasm32-unknown-unknown` target and embedded using `rust-iso-engine/build_wasm.sh`.

## Performance notes

The renderer only builds geometry for the visible neighborhood around the player, caps device pixel ratio at 2, and submits the terrain as one dynamic GPU buffer. Cave sampling is restricted to the authored dungeon neighborhood to avoid running path-distance tests across the entire visible terrain.

## Important scope note

This is an incremental world-space mesh conversion, not a finished AAA 3D engine. The GPU terrain and tunnel vertices are now stored in world-space coordinates and projected by the shader into the existing isometric camera. The game still uses its existing movement/collision rules; mesh-based collision, generalized destructible terrain, and a perspective/free-rotation camera remain future work. The surface opening is currently cut at terrain-cell resolution, so its edge can still look stepped at close range. The existing Rust kernel was not compiled in this environment because Rust/Cargo are not installed; no compiled WASM artifact is claimed.

## Run

Open `index.html` in a modern browser. For GitHub Pages, publish the project contents as usual. WebGL is browser-native and does not require a CDN. The existing project still uses its pre-existing external dependencies for unrelated systems.


## New procedural world

See [README-NEW-WORLD.md](README-NEW-WORLD.md) for the replacement Shattered Crown generator, stronger vertical relief, 400-unit continuous-heightfield sampling, and validation notes. The prior radial island/river formula has been removed.
