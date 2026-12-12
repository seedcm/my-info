[CmdletBinding()]
param(
    [string]$Prefix = (Join-Path $env:USERPROFILE ".cargo"),
    [switch]$Uninstall
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$bin = Join-Path $Prefix "bin"
$target = Join-Path $bin "mi.exe"

if ($Uninstall) {
    if (Test-Path $target) {
        Remove-Item -Force $target
        Write-Host "Removed $target / 已删除 $target"
    } else {
        Write-Host "Nothing to remove at $target / 没有可删除的文件"
    }
    exit 0
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "cargo was not found in PATH. Install Rust from https://rustup.rs/ first. / PATH 中找不到 cargo，请先安装 Rust。"
}

Write-Host "Building my-info (release) ... / 正在构建 my-info（release）..."
cargo build --release --locked --manifest-path (Join-Path $root "Cargo.toml") --package my-info

New-Item -ItemType Directory -Force -Path $bin | Out-Null
Copy-Item -Force (Join-Path $root "target\release\mi.exe") $target
Write-Host "Installed $target / 已安装 $target"

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if (-not $userPath) {
    $userPath = ""
}
$entries = $userPath.Split(";", [StringSplitOptions]::RemoveEmptyEntries)
if ($entries -notcontains $bin) {
    Write-Host "Note: add $bin to your user PATH to run mi from any directory. / 提示：将 $bin 加入用户 PATH。"
}

& $target --version
