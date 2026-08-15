# Builds FastFav.exe (release, size-optimized) into .\dist\
# Usage: .\build.ps1

$ErrorActionPreference = "Stop"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "Rust toolchain not found. Install it from https://rustup.rs first."
    exit 1
}

# Regenerate icon.ico if Python + Pillow are available (safe to skip otherwise,
# assets/icon.ico is already checked in).
if (Get-Command python -ErrorAction SilentlyContinue) {
    try {
        python assets/gen_icon.py
    } catch {
        Write-Warning "Icon regeneration skipped: $_"
    }
}

cargo build --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

New-Item -ItemType Directory -Force -Path dist | Out-Null
Copy-Item -Force target\release\fastfav.exe dist\FastFav.exe

$size = (Get-Item dist\FastFav.exe).Length / 1KB
Write-Host ("Built dist\FastFav.exe ({0:N0} KB)" -f $size)
