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

### Isometric RPG controls

- WASD / Arrow keys: move; Space: jump
- Z: weapon attack; C: heavy attack; X: character technique
- F: collect nearby loot / interact with objects (underground descent is physical)
- I: inventory; J: quests; K: skill tree
- Use the **Mode** panel to choose Campaign, Co-op Expedition, Rift Survival, or Wayfarer Training. Use **Class** to select a character path.
- RPG character, inventory, experience, Level Orbs, unlocked weapons, and skill branches save in the browser's local storage on that device.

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
- Choose **Isometric** from the mode picker to enter a separate open-world RPG mode. The 72,000×72,000 world is 100× the area of the previous 7,200×7,200 island and retains eight biomes, elevation cliffs, props, and shrines.
- Isometric RPG has four expedition styles: **Campaign**, **Co-op Expedition**, **Rift Survival**, and **Wayfarer Training**. Its character paths are Vanguard, Ranger, Arcanist, Warden, and Duelist, each with a unique technique.
- Equip six weapon families as they are discovered: sword, greatsword, daggers, bow, staff, and spear. Isometric combat uses **Z** for a weapon attack, **C** for a heavy attack, and **X** for the character technique; legacy Smash attacks are disabled in this mode.
- Defeated enemies grant experience and monster materials. Level-ups award spendable **Level Orbs**. The Might, Vitality, Mastery, and Fortune skill branches are sequential; refunding any unlocked node also refunds every downstream node in that same branch.
- **Inventory / quests / skill tree** are available from the isometric HUD or with **I / J / K**. **F** collects nearby loot and interacts with nearby objects. The Hollow Below is a physically excavated cave network: the overworld tile mesh is removed at a large sinkhole and along several narrow branching passages. Walk down the sloped spiral ramp to descend; no cave portal or layer teleport is used. The tunnels have exposed rock walls, ribbed supports, torch sconces, side chambers, patrol enemies, and a deep Warden boss chamber. Your vertical depth is derived from your position in the carved tunnel network, so you can walk back up to daylight. The separate Aether Reach remains a distinct optional layer.
- Co-op expedition uses the existing room-based player synchronization and relays weapon attack events between clients. This is an early browser prototype: enemy state and loot are locally simulated rather than backed by a server-authoritative shared world, so it is not yet a production MMO persistence system.
- The isometric renderer precomputes terrain, biome colors, extruded cliffs, and offscreen prop sprites with spatial-chunk culling and pre-baked sectors. The Rust/WASM kernel remains an optional acceleration layer; the JavaScript fallback keeps the game playable on stock browsers and static hosting.


## 7200×7200 Rust engine upgrade

The isometric island now uses a 120×120 tile grid (121×121 terrain vertices) across a 72,000×72,000 world, with 600-unit world spacing, 24×24 spatial prop chunks, and 12×12 pre-baked 10×10-tile terrain sectors. The world keeps the existing 68×34 isometric tile geometry while scaling movement, terrain sampling, prop spacing, collision footprints, and shrine locations for the 10× linear expansion.

The Rust source in `rust-iso-engine/src/lib.rs` exports terrain sampling, isometric projection, and moving-platform physics using the same 72,000-unit world scale. The JS typed-array uploads use the same fixed offsets documented in that source. To compile and embed the optimized WASM kernel, install Rust and run `rust-iso-engine/build_wasm.sh` from the project root (or execute the script from its own directory). The script creates `assets/wasm/iso_engine.wasm` and embeds the fresh binary into `index.html`. Until that build step is run, the game uses its JavaScript terrain-sampling fallback; the previous 70×70 WASM binary is intentionally not loaded because its memory layout is incompatible with the upgraded grid.

## GitHub Pages deployment (Rust/WASM)

The repository includes `.github/workflows/deploy-pages.yml`. Push to `main` or `master` (or run the workflow manually) and GitHub Actions will install the Rust WebAssembly target, compile the optimized kernel, run a WebAssembly smoke test, embed the binary into `index.html`, and deploy the static site to GitHub Pages.

In repository settings, set **Pages → Build and deployment → Source** to **GitHub Actions**. The game does not need a separate `.wasm` request: the compiled kernel is embedded in the HTML, avoiding `.wasm` MIME-type and relative-path problems on static hosting. Browsers without WebAssembly support, or browsers where instantiation fails, continue using the JavaScript terrain fallback.

To build locally, install Rust and the `wasm32-unknown-unknown` target, then run `bash rust-iso-engine/build_wasm.sh` from the repository root. The build script checks the generated module and its exports before embedding it.

## Physical cave and HUD revision

The Isometric mode now has a carved sinkhole at the spawn-side plateau, with the surface terrain mesh omitted over the opening and over a multi-branch cave cutaway. The player walks down a sloped, winding ramp into narrow passages and several chambers; depth is computed from world position and changes the player/camera projection continuously. Cave collision keeps the player and cave patrols inside the tunnel network, and the player can retrace the route to the surface. The old Hollow Below portal/tint transition has been removed.

Cave enemies use patrol anchors, aggro/leash ranges, approach behavior, visible attack windups, and committed strikes instead of continuously homing onto the player. The Isometric HUD is a compact top-left status/navigation strip so it no longer occupies the right side of the map; full panels open as a centered overlay. The classic and Adventure HUDs share the updated glass-style skin.
