#!/bin/sh
set -e
cd "$(dirname "$0")"
pkg=middle_korean_web/www/pkg
wasm-pack build middle_korean_wasm --target no-modules --no-typescript --no-pack --out-dir "$PWD/$pkg"
{
    cat "$pkg/middle_korean_wasm.js"
    printf '\nwasm_bindgen.initSync({ module: Uint8Array.from(atob("'
    base64 < "$pkg/middle_korean_wasm_bg.wasm" | tr -d '\n'
    printf '"), (c) => c.charCodeAt(0)) });\n'
} > "$pkg/bundle.js"
