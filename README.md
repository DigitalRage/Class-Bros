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
- Choose **Isometric** from the mode picker (or cycle to **Isometric World** with the map button) to explore and battle across a 2.5D isometric 4200×4200 procedural island with eight biomes, extruded elevation cliffs, environmental props, and five interactive shrines.
- **Isometric Performance Engine**: Precomputes the 4200×4200 island terrain grid, biome colors, extruded cliff heights, and offscreen prop sprites at startup with spatial-chunk culling and zero-allocation depth sorting for smooth 60+ FPS gameplay.
- **Rust/WebAssembly + Pre-Baked Geometry Sectors**: Isometric mode compiles a standalone `no_std` WebAssembly linear-memory terrain/culling kernel (embedded directly in `index.html` so it runs natively on stock/static hosting, with full Rust source included under `rust-iso-engine/`) and pre-bakes 10×10 extruded isometric terrain sectors onto offscreen canvases to reduce ~1,800+ per-frame polygon draws down to a handful of GPU-accelerated `drawImage` blits.
