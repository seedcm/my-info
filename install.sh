#!/usr/bin/env bash
set -euo pipefail

PREFIX=${PREFIX:-"$HOME/.local"}
UNINSTALL=0

usage() {
    cat <<'EOF'
Install or uninstall the mi command.

Usage:
  ./install.sh [--prefix DIR] [--uninstall]

Options:
  --prefix DIR   install to DIR/bin (default: $HOME/.local, or $PREFIX on Termux)
  --uninstall    remove DIR/bin/mi; configuration and reports are kept
  -h, --help     show this help

Requires a Rust 1.85+ toolchain and cargo. No root privileges are used.
EOF
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --prefix|-p)
            if [ "$#" -lt 2 ]; then
                echo "error: --prefix requires a directory" >&2
                exit 2
            fi
            PREFIX="$2"
            shift 2
            ;;
        --uninstall)
            UNINSTALL=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "error: unknown option: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
done

BIN_DIR="$PREFIX/bin"
ROOT="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"

if [ "$UNINSTALL" -eq 1 ]; then
    rm -f "$BIN_DIR/mi"
    echo "Removed $BIN_DIR/mi"
    exit 0
fi

if ! command -v cargo >/dev/null 2>&1 && [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
    export PATH
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo was not found in PATH" >&2
    echo "Install Rust from https://rustup.rs/ and run this script again." >&2
    exit 1
fi

echo "Building my-info (release) ..."
cargo build --release --locked --manifest-path "$ROOT/Cargo.toml" --package my-info

mkdir -p "$BIN_DIR"
cp "$ROOT/target/release/mi" "$BIN_DIR/mi"
chmod 0755 "$BIN_DIR/mi"

echo "Installed $BIN_DIR/mi"
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) echo "Note: add $BIN_DIR to PATH to run mi from any directory." ;;
esac
"$BIN_DIR/mi" --version
