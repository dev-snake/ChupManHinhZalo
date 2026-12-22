# Dựng bản tải cho Windows: một tệp zip chứa snapvn.exe (không cần cài thêm Visual C++ runtime).
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$ver = (Select-String -Path "$here\Cargo.toml" -Pattern '^version = "(.*)"').Matches[0].Groups[1].Value
$env:RUSTFLAGS = '-C target-feature=+crt-static'
$target = "$here\target\package"
cargo build --release --manifest-path "$here\Cargo.toml" --target-dir $target
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$zip = "$here\target\snapvn-$ver-windows-x64.zip"
Compress-Archive -Force -DestinationPath $zip -Path "$target\release\snapvn.exe", "$here\..\LICENSE"
Write-Host "Đã tạo $zip"
