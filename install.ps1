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
        Write-Host "Removed $target"
    } else {
        Write-Host "Nothing to remove at $target"
    }
    exit 0
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "cargo was not found in PATH. Install Rust from https://rustup.rs/ first."
}

Write-Host "Building my-info (release) ..."
cargo build --release --locked --manifest-path (Join-Path $root "Cargo.toml") --package my-info

New-Item -ItemType Directory -Force -Path $bin | Out-Null
Copy-Item -Force (Join-Path $root "target\release\mi.exe") $target
Write-Host "Installed $target"

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if (-not $userPath) {
    $userPath = ""
}
$entries = $userPath.Split(";", [StringSplitOptions]::RemoveEmptyEntries)
if ($entries -notcontains $bin) {
    Write-Host "Note: add $bin to your user PATH to run mi from any directory."
}

& $target --version
