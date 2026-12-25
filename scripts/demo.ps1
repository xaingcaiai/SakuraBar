param($FFmpeg="ffmpeg",$Out=".")
cargo build --release --bin preview --locked
if($LASTEXITCODE){throw 'Compilation failed'}
$target = if($env:CARGO_TARGET_DIR){$env:CARGO_TARGET_DIR}else{'target'}
$exe=(Resolve-Path "$target/release/preview.exe").Path
Push-Location $Out
try{
 if($PSVersionTable.PSVersion -lt [version]'7.4'){throw 'PowerShell 7.4+ required for binary pipe'}
 & $exe | & $FFmpeg -v error -y -f rawvideo -pix_fmt rgba -s 960x720 -r 60 -i - -c:v libx264 -crf 16 -pix_fmt yuv420p -movflags +faststart -an SakuraBar-demo.mp4
}finally{Pop-Location}
