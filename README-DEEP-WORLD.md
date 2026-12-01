# Class-Bros — Deep World / Layered Cavern Revision

## World surface
The previous Shattered Crown height formula has been replaced with a folded-continent generator: oblique mountain chains, cross-ridges, branching fault gorges, eroded mesas, and a broad lowland starting basin. The primary WebGL terrain renderer samples the continuous procedural function at 180-world-unit spacing and builds a smooth triangle surface. These triangles are GPU tessellation, not visible tiles or a flat tile map. Existing coarse arrays remain as compatibility caches for gameplay queries and the legacy non-WebGL fallback.

## Hidden multi-level cave
The exposed central sinkhole and large surface cutaway are removed. The cave now begins at a narrow fissure on a distant escarpment. Most of the labyrinth remains roofed by the surface. Authored passages descend through three depth strata: upper caverns, deep fault galleries, and the abyssal undercroft. The passages are built as world-space tunnel meshes with floors, walls, and ceilings; chambers have separate floor and wall geometry. Cave depth also affects the player's projected underground position and records a stratum index.

## Materials
Surface colors use world-space procedural material noise at several scales for mineral grain, erosion breakup, and striation. This is shader-generated texture detail rather than external image files. Existing biome palettes continue to determine broad material families.

## Verification notes
JavaScript syntax and ZIP integrity were checked. Full browser/GPU rendering and gameplay collision were not validated in this environment. Rust/WASM remains source-only and is not claimed to be compiled in this archive.
