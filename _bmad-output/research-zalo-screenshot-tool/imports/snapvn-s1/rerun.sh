#!/bin/bash
taskkill //IM snapvn.exe //F >/dev/null 2>&1
cd F:/ChupManHinhZalo/snapvn && cargo build --release --features timing 2>&1 | grep -E "^error|^warning|-->" 
powershell -NoProfile -Command "Start-Process F:\ChupManHinhZalo\snapvn\target\release\snapvn.exe; Start-Sleep 2"
