#!/usr/bin/env bash
# Update my-info from a git remote or a local source tree.
set -euo pipefail

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
REMOTE="origin"
BRANCH="main"
PREFIX="${PREFIX:-$HOME/.local}"
MODE="online"
LOCAL_SOURCE=""
CHECK_ONLY=0
INSTALL=1

usage() {
    cat <<'EOF'
Update my-info / 更新 my-info

Usage / 用法:
  ./scripts/update.sh [options]

Options / 选项:
  --check              only fetch and report whether an update exists / 只检查更新
  --remote NAME        git remote (default origin) / git 远程名（默认 origin）
  --branch NAME        branch (default main) / 分支（默认 main）
  --prefix DIR         install prefix (default $HOME/.local) / 安装前缀
  --no-install         pull and build, do not copy the binary / 只拉取并构建
  --local PATH         use a local source tree instead of a remote / 使用本地源码目录
  -h, --help           show this help / 显示帮助

Online / 在线:
  ./scripts/update.sh --check
  ./scripts/update.sh
  ./scripts/update.sh --remote gitee

Offline/local / 离线或本地:
  ./scripts/update.sh --local /path/to/my-info
  ./scripts/update.sh --local /path/to/my-info --prefix "$HOME/.local"

The script refuses to pull over uncommitted changes. Configuration and reports
are never removed. Restart the user service after a server update.
脚本不会覆盖未提交的修改；配置和报告不会被删除。更新服务后请重启用户服务。
EOF
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --check) CHECK_ONLY=1; shift ;;
        --remote) REMOTE="$2"; shift 2 ;;
        --branch) BRANCH="$2"; shift 2 ;;
        --prefix) PREFIX="$2"; shift 2 ;;
        --no-install) INSTALL=0; shift ;;
        --local) MODE="local"; LOCAL_SOURCE="$2"; shift 2 ;;
        -h|--help) usage; exit 0 ;;
        *) echo "error: unknown option: $1" >&2; usage >&2; exit 2 ;;
    esac
done

if ! command -v cargo >/dev/null 2>&1 && [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
    export PATH
fi
if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo was not found in PATH" >&2
    echo "Install Rust from https://rustup.rs/ and retry." >&2
    exit 1
fi

if [ "$MODE" = "local" ]; then
    if [ -z "$LOCAL_SOURCE" ] || [ ! -f "$LOCAL_SOURCE/Cargo.toml" ]; then
        echo "error: --local must point to a my-info source tree (Cargo.toml missing)" >&2
        exit 2
    fi
    ROOT="$(CDPATH= cd -- "$LOCAL_SOURCE" && pwd)"
    echo "Local update from $ROOT"
else
    command -v git >/dev/null 2>&1 || {
        echo "error: git is required for online update" >&2
        exit 1
    }
    if [ -n "$(git -C "$ROOT" status --porcelain 2>/dev/null || true)" ]; then
        echo "error: working tree has uncommitted changes; commit or stash them first" >&2
        git -C "$ROOT" status --short >&2 || true
        exit 1
    fi
    echo "Fetching $REMOTE/$BRANCH ..."
    git -C "$ROOT" fetch --prune "$REMOTE" "$BRANCH"
    if [ "$CHECK_ONLY" -eq 1 ]; then
        local_ref="$(git -C "$ROOT" rev-parse HEAD)"
        remote_ref="$(git -C "$ROOT" rev-parse FETCH_HEAD)"
        if [ "$local_ref" = "$remote_ref" ]; then
            echo "Already up to date: $local_ref"
            exit 0
        fi
        echo "Update available:"
        git -C "$ROOT" log --oneline --no-decorate "$local_ref..$remote_ref" | head -20
        echo "Run ./scripts/update.sh to apply it."
        exit 0
    fi
    echo "Fast-forwarding ..."
    git -C "$ROOT" merge --ff-only FETCH_HEAD
fi

echo "Building release binary ..."
cargo build --release --locked --manifest-path "$ROOT/Cargo.toml" --package my-info

if [ "$INSTALL" -eq 1 ]; then
    echo "Installing to $PREFIX/bin ..."
    bash "$ROOT/install.sh" --prefix "$PREFIX"
fi

echo "Update complete / 更新完成."
if [ "$INSTALL" -eq 1 ]; then
    echo "If the service is running, restart it:"
    echo "  systemctl --user restart my-info"
    echo "Check the version: $PREFIX/bin/mi version"
else
    echo "Built binary: $ROOT/target/release/mi (not installed)"
fi
