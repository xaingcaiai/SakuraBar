param([string]$Out="dist")
$ErrorActionPreference="Stop"
Set-Location "$PSScriptRoot/.."
New-Item -Type Directory -Force -Path $Out | Out-Null
$Out=(Resolve-Path $Out).Path
$version=(Get-Content VERSION -Raw).Trim()
$target=if($env:CARGO_TARGET_DIR){$env:CARGO_TARGET_DIR}else{'target'}
$env:RUSTFLAGS="--remap-path-prefix=$env:USERPROFILE=/build"
cargo test --locked --release
if($LASTEXITCODE){throw "Tests failed"}
cargo build --locked --release --bin SakuraBar
if($LASTEXITCODE){throw "Build failed"}
$exe=Join-Path $Out "SakuraBar.exe"
Copy-Item "$target/release/SakuraBar.exe" -Destination $exe -Force
& "$PSScriptRoot/icon.ps1" $exe
& "$PSScriptRoot/installer.ps1" $exe "$Out/SakuraBar-$version-x64.msi"
Compress-Archive -Path $exe,README.md,CHANGELOG.md,LICENSE,ASSETS_LICENSE.md,THIRD_PARTY_NOTICES.md -DestinationPath "$Out/SakuraBar-$version-portable.zip" -Force
