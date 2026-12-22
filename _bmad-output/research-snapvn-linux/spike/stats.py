#!/usr/bin/env python3
"""Tóm tắt độ trễ từ spike.log và keys.log (ms). Đối số: số lần gần nhất."""
import json, os, statistics as st, sys

D = os.path.dirname(os.path.abspath(__file__))
keys = [int(x) for x in open(D + "/keys.log")]
log = [json.loads(x) for x in open(D + "/spike.log")]
runs = [e for e in log if e["ev"] == "shown"][-int(sys.argv[1]):]
rows = []
for r in runs:
    k = max(x for x in keys if x <= r["activated"])
    swap = next((e["t"] for e in log if e["ev"] in ("swap", "screenshot") and e["t"] > r["activated"]
                 and (e["ev"] == "swap" or r["src"] == "shot")), 0)
    rows.append([(b - a) / 1000 for a, b in (
        (k, r["activated"]), (r["activated"], r["ready"]), (r["ready"], r["presented"]),
        (k, r["presented"]), (k, swap))])
print(len(rows), "lần; tex", runs[-1]["tex"], "scale", runs[-1]["scale"],
      "nguồn", {x: sum(r["src"] == x for r in runs) for x in ("cast", "shot")})
for name, col in zip(("phím->tín hiệu", "có ảnh đầu", "hiện cửa sổ", "TỔNG", "có ảnh sạch"), zip(*rows)):
    print(f"{name:15} trung vị {st.median(col):6.0f}  nhỏ nhất {min(col):6.0f}  lớn nhất {max(col):6.0f}")
