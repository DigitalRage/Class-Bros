# Class-Bros WebGPU Terrain & Multi-Core Update

This revision upgrades the isometric terrain renderer from WebGL2 to **WebGPU (`navigator.gpu`)** with reduced polygon density and multi-core Web Worker terrain grid generation, while retaining the pre-baked 2D Canvas sector renderer as an automatic compatibility fallback.

## What changed

- **WebGPU Compute/Render Pipeline (`#iso-webgpu-terrain`)**: Replaced the WebGL2 GLSL shader path with a native WGSL vertex/fragment render pipeline with `depth24plus` depth buffering, persistent `GPUBuffer` reuse, and zero per-frame buffer reallocation.
- **Reduced Polygon Density Without Visual Compromise**:
  - Increased surface mesh step to `400` world units (matching the precomputed heightfield grid and cutting surface triangles by ~5x) and switched vertex lookups to fast bilinear grid interpolation instead of recomputing 8-octave fBm per vertex every frame.
  - Reduced underground cave tunnel cross-sections from 24-sided to 10-sided rings and dungeon chambers from 24 to 12 segments (~4x fewer underground polygons while preserving walkable floors, walls, and roofs).
- **Multi-Core CPU Parallelism**: Distributed procedural elevation and moisture grid generation across `navigator.hardwareConcurrency` Web Workers.
- **Audio Assets Unicode Fix**: Decoded `#UXXXX` escape codes in `assets/music/` filenames to their actual UTF-8 characters (`「Dragon Ball Z」...` and `【Undertale 音乐】...`).
- **Automatic Fallback**: Automatically falls back to the 2D sector/cave renderer if WebGPU is unavailable in the browser.
