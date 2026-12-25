#!/bin/sh
# Builds the browser demo into dist/index.html: one file, the program inside it.   Needs: rustup target add wasm32-unknown-unknown
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
mkdir -p dist
cp target/wasm32-unknown-unknown/release/bloop_web.wasm dist/bloop.wasm
python3 - <<'PY'
import base64
wasm = base64.b64encode(open('dist/bloop.wasm', 'rb').read()).decode()
html = open('index.template.html').read().replace('__WASM_BASE64__', wasm)
open('dist/index.html', 'w').write(html)
print('dist/index.html', len(html) // 1024, 'KB')
PY
