#!/usr/bin/env bash
set -euo pipefail

PREFIX=${PREFIX:-"$HOME/.local"}
UNINSTALL=0

usage() {
    cat <<'EOF'
Install or uninstall the mi command. / 安装或卸载 mi 命令。

用法:
  ./install.sh [--prefix DIR] [--uninstall]

选项:
  --prefix DIR   安装到 DIR/bin（默认 $HOME/.local，Termux 使用 $PREFIX）
  --uninstall    删除 DIR/bin/mi；保留配置和报告
  -h, --help     显示帮助

需要 Rust 1.85+ 与 cargo；不需要 root。
EOF
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --prefix|-p)
            if [ "$#" -lt 2 ]; then
                echo "error: --prefix requires a directory / --prefix 需要目录" >&2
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
            echo "error: unknown option: $1 / 未知选项: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
done

BIN_DIR="$PREFIX/bin"
ROOT="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"

if [ "$UNINSTALL" -eq 1 ]; then
    rm -f "$BIN_DIR/mi"
    echo "Removed $BIN_DIR/mi / 已删除 $BIN_DIR/mi"
    exit 0
fi

if ! command -v cargo >/dev/null 2>&1 && [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
    export PATH
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo was not found in PATH / PATH 中找不到 cargo" >&2
    echo "Install Rust from https://rustup.rs/ and run this script again. 请先安装 Rust 后重试。" >&2
    exit 1
fi

echo "Building my-info (release) ... / 正在构建 my-info（release）..."
cargo build --release --locked --manifest-path "$ROOT/Cargo.toml" --package my-info

mkdir -p "$BIN_DIR"
cp "$ROOT/target/release/mi" "$BIN_DIR/mi"
chmod 0755 "$BIN_DIR/mi"

echo "Installed $BIN_DIR/mi / 已安装 $BIN_DIR/mi"
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) echo "Note: add $BIN_DIR to PATH to run mi from any directory. / 提示：将 $BIN_DIR 加入 PATH。" ;;
esac
"$BIN_DIR/mi" --version
