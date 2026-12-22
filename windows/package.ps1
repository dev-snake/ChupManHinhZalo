# Dựng bản tải cho Windows: một tệp zip chứa snapvn.exe (không cần cài thêm Visual C++ runtime).
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$ver = (Select-String -Path "$here\Cargo.toml" -Pattern '^version = "(.*)"').Matches[0].Groups[1].Value
# crt-static: chạy được trên máy sạch. remap: tệp chạy không chứa đường dẫn thư mục của người dựng.
$env:CARGO_ENCODED_RUSTFLAGS = @(
    '-Ctarget-feature=+crt-static',
    "--remap-path-prefix=$env:USERPROFILE=~",
    "--remap-path-prefix=$(Split-Path $here)=."
) -join [char]0x1f
$target = "$here\target\package"
cargo build --release --manifest-path "$here\Cargo.toml" --target-dir $target
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Copy-Item -Force "$target\release\snapvn.exe" "$here\target\snapvn.exe"
$zip = "$here\target\snapvn-$ver-windows-x64.zip"
Compress-Archive -Force -DestinationPath $zip -Path "$target\release\snapvn.exe", "$here\..\LICENSE"
Write-Host "Đã tạo $here\target\snapvn.exe và $zip"
