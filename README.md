# Super-Class-Bros

Open the secret UCAS button to launch the game. Choose a fighter, stage, and match mode in the HUD; the game includes Canvas, myUVU, training, and a generated open-world map, Smash-style combat, UI Tag, Adventure quests, local CPUs/dummies, and multiplayer rooms.

## Default controls

- A / D: move left / right
- W / S: aim up / crouch, fast-fall, or drop through a platform
- Space: jump
- Q: shield / dodge
- Shift: fighter class movement
- Left Arrow: light / tilt attack
- Right Arrow: smash attack
- Down Arrow: ranged special
- Up Arrow: recovery special
- Backquote key: enter or leave the game

Open **Settings** to rebind controls. Bindings are saved on this device. Touch controls are shown on mobile and coarse-pointer screens, and gamepads are supported.

## Music

The optional music player is available in **Settings → Music player**. It supports track selection, play/pause, previous/next, seek, volume, mute, shuffle, playlist/track/off loop modes, and an optional top-left mini player. Music can be played on either stage.

Tracks are read from `assets/music/`. The game attempts to discover MP3s from a server directory listing; GitHub Pages does not expose directory listings, so its known tracks use explicit relative paths in `MUSIC_TRACK_PATHS` in `index.html`. When adding a track for GitHub Pages, add its path there as well as the MP3 file. Browsers block playback when the page is opened with `file://`; use GitHub Pages or a local web server.

## Gameplay and multiplayer

- Fighters have distinct movement abilities, specials, shields, dodges, and Smash-style combat.
- Solid surfaces, walls, and slopes have collision; semisolid platforms can be dropped through.
- The myUVU portal stage scrolls vertically to keep the player near the center of the view; manual scrolling is also supported, with a floor at the bottom of the stage.
- Remote player positions and animation states are synchronized, and Tag/Fight modes use separate room channels.
- The HUD includes fighter selection, host stage/mode controls, rooms, player customization, and training dummy reset.
- Choose **Adventure** from the mode picker to platform through a giant school-web dashboard: Canvas courses, myUVU, GitHub Campus, Aspire Learning, and a class directory. The 25-by-8-viewport world is filled with course cards, menus, filters, and difficult platform routes; collect five class badges, visit every site, and reach the Help Desk. Use **A/D** to move, **Space** to jump, and **E** at the Help Desk to interact. Touch players can use **TALK**.
- Choose **Isometric** from the mode picker (or cycle to **Isometric World** with the map button) to explore and battle across a 2.5D isometric 7200×7200 procedural island with eight biomes, extruded elevation cliffs, environmental props, and five interactive shrines.
- **Isometric Performance Engine**: Precomputes the 7200×7200 island terrain grid, biome colors, extruded cliff heights, and offscreen prop sprites at startup with spatial-chunk culling and zero-allocation depth sorting for smooth 60+ FPS gameplay.
- **Rust/WebAssembly + Pre-Baked Geometry Sectors**: Isometric mode compiles a standalone `no_std` WebAssembly linear-memory terrain-sampling and platform-physics kernel (embedded directly in `index.html` so it runs natively on stock/static hosting, with full Rust source included under `rust-iso-engine/`) and pre-bakes 10×10 extruded isometric terrain sectors onto offscreen canvases to reduce ~1,800+ per-frame polygon draws down to a handful of GPU-accelerated `drawImage` blits.


## 7200×7200 Rust engine upgrade

The isometric island now uses a 120×120 tile grid (121×121 terrain vertices), 24×24 spatial prop chunks, and 12×12 pre-baked 10×10-tile terrain sectors. The world keeps the existing 60-unit tile spacing and 68×34 isometric tile geometry while increasing vertical elevation projection to 64. Shrine locations have been scaled into the larger world.

The Rust source in `rust-iso-engine/src/lib.rs` exports terrain sampling, isometric projection, and moving-platform physics. The JS typed-array uploads use the same fixed offsets documented in that source. To compile and embed the optimized WASM kernel, install Rust and run `rust-iso-engine/build_wasm.sh` from the project root (or execute the script from its own directory). The script creates `assets/wasm/iso_engine.wasm` and embeds the fresh binary into `index.html`. Until that build step is run, the game uses its JavaScript terrain-sampling fallback; the previous 70×70 WASM binary is intentionally not loaded because its memory layout is incompatible with the upgraded grid.

## GitHub Pages deployment (Rust/WASM)

The repository includes `.github/workflows/deploy-pages.yml`. Push to `main` or `master` (or run the workflow manually) and GitHub Actions will install the Rust WebAssembly target, compile the optimized kernel, run a WebAssembly smoke test, embed the binary into `index.html`, and deploy the static site to GitHub Pages.

In repository settings, set **Pages → Build and deployment → Source** to **GitHub Actions**. The game does not need a separate `.wasm` request: the compiled kernel is embedded in the HTML, avoiding `.wasm` MIME-type and relative-path problems on static hosting. Browsers without WebAssembly support, or browsers where instantiation fails, continue using the JavaScript terrain fallback.

To build locally, install Rust and the `wasm32-unknown-unknown` target, then run `bash rust-iso-engine/build_wasm.sh` from the repository root. The build script checks the generated module and its exports before embedding it.
