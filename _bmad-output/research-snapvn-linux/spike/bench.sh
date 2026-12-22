#!/bin/bash
# Chạy trong WSL: bench.sh [số lần] [nghỉ giữa hai lần, giây]. Nghỉ 7 giây để biểu tượng chia sẻ tắt.
R=$(cd "$(dirname "$0")/.." && pwd); N=${1:-20}; REST=${2:-0.3}
a=()
for ((i = 0; i < N; i++)); do a+=(key ctrl-alt-z , sleep 1.2 , key esc , sleep "$REST" ,); done
python3 "$R/vm/vm.py" "${a[@]}" sh "python3 /mnt/spike/stats.py $N"
