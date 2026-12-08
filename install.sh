#!/usr/bin/env bash
set -euo pipefail

PREFIX="${PREFIX:-$HOME/.local}"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/sparkbench"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "=== SparkBench Installer ==="
echo "Source : $ROOT_DIR"
echo "Bin    : $PREFIX/bin"
echo "Data   : $DATA_DIR"
echo ""

# 1. Check prerequisites
for cmd in cargo rustc; do
    if ! command -v "$cmd" >/dev/null 2>&1; then
        echo "Error: '$cmd' is required. Install Rust via https://rustup.rs" >&2
        exit 1
    fi
done

if ! command -v g++ >/dev/null 2>&1 && ! command -v clang++ >/dev/null 2>&1; then
    echo "Error: A C++ compiler (g++ or clang++) is required for Arduino sketch compilation." >&2
    exit 1
fi

UBE_BIN="${UBE_BIN:-}"
if [[ -z "$UBE_BIN" ]]; then
    if [[ -x "$ROOT_DIR/../bin/ube" ]]; then
        UBE_BIN="$ROOT_DIR/../bin/ube"
    elif command -v ube >/dev/null 2>&1; then
        UBE_BIN="$(command -v ube)"
    else
        echo "Error: 'ube' compiler not found on PATH or at ../bin/ube." >&2
        exit 1
    fi
fi
echo "Using ube: $UBE_BIN"

# 2. Build sparkbench.wasm (non-fatal warning if ube needs the ube:hardware/mcu patch)
echo "Building sparkbench.wasm..."
if (cd "$ROOT_DIR/app" && "$UBE_BIN" build main.ube --target=wasi2 -o ../sparkbench.wasm); then
    echo "  -> Built $ROOT_DIR/sparkbench.wasm"
else
    echo "" >&2
    echo "Warning: 'ube build' failed (see above)." >&2
    echo "If it reported 'missing component import mapping for ube:hardware/mcu@0.2.0'," >&2
    echo "add ube:hardware/mcu@0.2.0 to pkg/targets/wasi2/component.go, rebuild ube, and run 'sparkbench setup'." >&2
    echo "Continuing CLI + runtime installation..." >&2
    echo "" >&2
fi

# 3. Install runtime assets to $DATA_DIR
mkdir -p "$DATA_DIR" "$PREFIX/bin"
for dir in host app pkgs wit include circuits; do
    if [[ -d "$ROOT_DIR/$dir" ]]; then
        rm -rf "$DATA_DIR/$dir"
        cp -a "$ROOT_DIR/$dir" "$DATA_DIR/$dir"
    fi
done
cp -f "$ROOT_DIR/Cargo.toml" "$DATA_DIR/Cargo.toml"
[[ -f "$ROOT_DIR/sparkbench.wasm" ]] && cp -f "$ROOT_DIR/sparkbench.wasm" "$DATA_DIR/sparkbench.wasm"

# 4. Build and install sparkbench CLI
echo "Building sparkbench CLI (release)..."
cargo build --release --manifest-path "$ROOT_DIR/cli/Cargo.toml"
cp -f "$ROOT_DIR/target/release/sparkbench" "$PREFIX/bin/sparkbench"
chmod +x "$PREFIX/bin/sparkbench"

echo ""
echo "Installed: $PREFIX/bin/sparkbench"
if [[ ":$PATH:" != *":$PREFIX/bin:"* ]]; then
    echo "Note: Add '$PREFIX/bin' to your PATH:"
    echo "  export PATH=\"$PREFIX/bin:\$PATH\""
fi

echo ""
echo "Try:"
echo "  sparkbench doctor"
echo "  sparkbench list"
echo "  sparkbench start 01_blink_and_burnout"
