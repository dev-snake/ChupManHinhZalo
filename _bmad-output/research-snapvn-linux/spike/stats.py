#!/usr/bin/env python3
"""Tóm tắt độ trễ từ spike.log và keys.log (ms). Đối số: số lần gần nhất."""
import json, os, statistics as st, sys

D = os.path.dirname(os.path.abspath(__file__))
keys = [int(x) for x in open(D + "/keys.log")]
runs = [e for e in map(json.loads, open(D + "/spike.log")) if e["ev"] == "shown"][-int(sys.argv[1]):]
rows = []
for r in runs:
    k = max(x for x in keys if x <= r["activated"])
    p = [k, r["activated"], r["uri"], r["loaded"], r["presented"]]
    rows.append([(b - a) / 1000 for a, b in zip(p, p[1:])] + [(p[-1] - k) / 1000])
print(len(rows), "lần; tex", runs[-1]["tex"], "win", runs[-1]["win"], "scale", runs[-1]["scale"])
for name, col in zip(("phím->tín hiệu", "portal chụp", "nạp ảnh", "hiện cửa sổ", "TỔNG"), zip(*rows)):
    print(f"{name:15} trung vị {st.median(col):6.0f}  nhỏ nhất {min(col):6.0f}  lớn nhất {max(col):6.0f}")
