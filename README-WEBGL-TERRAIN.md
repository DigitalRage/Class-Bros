# Class-Bros GPU terrain update

This revision adds a browser-native WebGL terrain path for isometric mode while retaining the existing Canvas renderer as a compatibility fallback.

## What changed

- Added a transparent, GPU-backed terrain canvas beneath the existing gameplay canvas. The existing canvas remains responsible for players, enemies, effects, HUD, props, and other game elements.
- Replaced the opaque pre-baked 2D terrain sectors with a per-frame visible-region mesh made of terrain triangles when WebGL is available.
- Terrain cells inside the authored cave corridors are omitted from the surface mesh, exposing the underground mesh.
- Added triangulated tunnel cross-sections along cave paths, including floor, side-wall, and roof surfaces, with depth-aware WebGL rendering.
- Kept the old Canvas terrain/cave renderer as fallback when WebGL initialization is unavailable.
- Kept the existing Rust/WASM kernel source and build workflow. It remains optional until built with the Rust `wasm32-unknown-unknown` target and embedded using `rust-iso-engine/build_wasm.sh`.

## Performance notes

The renderer only builds geometry for the visible neighborhood around the player, caps device pixel ratio at 2, and submits the terrain as one dynamic GPU buffer. Cave sampling is restricted to the authored dungeon neighborhood to avoid running path-distance tests across the entire visible terrain.

## Important scope note

This is the first GPU-mesh conversion pass, not a finished AAA 3D engine. The game still uses its existing isometric coordinate projection and existing movement/collision rules. The cave meshes are real GPU-rendered mesh surfaces, but full volumetric world-space terrain, generalized destructible terrain, and mesh-based collision are future work. The existing Rust kernel was not compiled in this environment because Rust/Cargo are not installed; no compiled WASM artifact is claimed.

## Run

Open `index.html` in a modern browser. For GitHub Pages, publish the project contents as usual. WebGL is browser-native and does not require a CDN. The existing project still uses its pre-existing external dependencies for unrelated systems.
