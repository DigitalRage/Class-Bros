#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TARGET="wasm32-unknown-unknown"
rustup target add "$TARGET"
# Fixed data regions occupy 0x10000..0x62010. The first 64 KiB is reserved
# for module metadata; the 64 KiB stack lives at the top of eight-page memory.
export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-zstack-size=65536 -C link-arg=--initial-memory=524288 -C link-arg=--export-memory"

cargo build --manifest-path "$ROOT/rust-iso-engine/Cargo.toml" --target "$TARGET" --release
WASM="${CARGO_TARGET_DIR:-$ROOT/rust-iso-engine/target}/$TARGET/release/class_bros_iso_engine.wasm"
test -s "$WASM"
mkdir -p "$ROOT/assets/wasm"
cp "$WASM" "$ROOT/assets/wasm/iso_engine.wasm"

# Validate the artifact in a stock WebAssembly runtime before embedding it.
node - "$WASM" <<'JS'
const fs = require('node:fs');
(async () => {
  const bytes = fs.readFileSync(process.argv[2]);
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const e = instance.exports;
  for (const name of ['memory', 'world_to_iso_x', 'world_to_iso_y', 'sample_elev', 'sample_moist', 'resolve_iso_platform_physics']) {
    if (!(name in e)) throw new Error(`Missing WASM export: ${name}`);
  }
  if (e.memory.buffer.byteLength < 524288) throw new Error('WASM memory is smaller than eight pages');
  if (!Number.isFinite(e.world_to_iso_x(60, 0))) throw new Error('Kernel smoke test failed');
  console.log(`WASM smoke test passed (${bytes.length} bytes, ${e.memory.buffer.byteLength} bytes memory)`);
})().catch(err => { console.error(err); process.exit(1); });
JS

# Embed the binary to avoid separate .wasm fetch/MIME/path issues on GitHub Pages.
python3 - "$ROOT/index.html" "$WASM" <<'PY'
import base64, pathlib, re, sys
html_path, wasm_path = map(pathlib.Path, sys.argv[1:])
html = html_path.read_text()
encoded = base64.b64encode(wasm_path.read_bytes()).decode('ascii')
html, count = re.subn(r'const ISO_WASM_BASE64 = "[^"]*";',
                      'const ISO_WASM_BASE64 = "' + encoded + '";', html, count=1)
if count != 1:
    raise SystemExit('Could not find ISO_WASM_BASE64 declaration in index.html')
html_path.write_text(html)
print(f'Embedded {wasm_path.stat().st_size:,} byte WASM kernel into index.html')
PY

echo "Built and embedded the 120x120 Rust/WASM kernel."
