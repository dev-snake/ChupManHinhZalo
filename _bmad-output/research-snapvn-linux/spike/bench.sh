#!/bin/bash
# Chạy trong WSL: nhấn phím chụp N lần rồi tóm tắt độ trễ.
R=$(cd "$(dirname "$0")/.." && pwd); N=${1:-20}
cp "$R"/spike/* ~/snapvn-vm/share/spike/
a=()
for ((i = 0; i < N; i++)); do a+=(key ctrl-alt-z , sleep 1.1 , key esc , sleep 0.3 ,); done
python3 "$R/vm/vm.py" "${a[@]}" sh "python3 /mnt/spike/stats.py $N"
