# 更新 / Updating my-info

本文说明在线、本地和离线更新，以及安装、卸载后的服务重启。所有方法都保留
`~/.config/my-info/config.json` 和已有报告；更新不会自动上传任何数据。

This page covers online, local and offline updates, plus service restarts. Every method keeps
`~/.config/my-info/config.json` and existing reports; nothing is uploaded.

## 先检查 / Check first

```bash
cd my-info
./scripts/update.sh --check
./scripts/update.sh --check --remote gitee
```

检查会 `git fetch` 并列出本地缺失的提交，不修改工作区。工作区有未提交修改时脚本会拒绝继续；
请先提交或 `git stash`。

## 在线更新 / Online update

```bash
./scripts/update.sh                     # GitHub origin/main
./scripts/update.sh --remote gitee      # Gitee
./scripts/update.sh --prefix /opt       # custom install prefix
./scripts/update.sh --no-install        # pull + build only
```

脚本执行：检查工作区 → `git fetch` → `git merge --ff-only` → `cargo build --release
--locked` → `install.sh`。不会覆盖未提交的修改。

## 本地/离线更新 / Local or offline

从 Release 下载源码归档，或用 `git bundle` 导出：

```bash
git bundle create my-info.bundle main
git clone my-info.bundle my-info-offline
cd my-info-offline
./scripts/update.sh --local .
```

已有本地源码目录时：

```bash
./scripts/update.sh --local /path/to/my-info
./scripts/update.sh --local /path/to/my-info --prefix "$HOME/.local"
```

等价手动步骤：

```bash
cargo build --release --locked --package my-info
./install.sh --prefix "$HOME/.local"
```

## Windows

```powershell
git pull --ff-only
cargo build --release --locked --package my-info
.\install.ps1
```

在 Git Bash 中可直接运行 `./scripts/update.sh`。

## 重启服务 / Restart the service

```bash
systemctl --user restart my-info
systemctl --user status my-info
```

## 验证与回滚 / Verify and roll back

```bash
mi version
mi selftest
```

回滚可使用上一个 git 提交/标签重新构建安装：

```bash
git checkout <previous-tag-or-commit>
cargo build --release --locked --package my-info
./install.sh --prefix "$HOME/.local"
```

更新前备份配置不是必需的，但建议保留 `~/.config/my-info/config.json` 的副本。

## 卸载 / Uninstall

```bash
./install.sh --uninstall
./install.sh --prefix /opt --uninstall
cargo uninstall my-info       # if installed with cargo install
```

安装脚本只删除 `bin/mi`；配置文件、报告和服务文件需要手动删除。
