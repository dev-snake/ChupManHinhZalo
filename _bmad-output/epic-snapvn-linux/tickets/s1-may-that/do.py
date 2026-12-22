#!/usr/bin/env python3
"""Đo nghiệm thu story 1 trên máy thật (OKR-2, OKR-3, T-1, T-3). Chỉ đọc nhật ký, không gửi gì đi.

do.py nhac [số lần] [nghỉ]   xoá nhật ký cũ rồi nhắc từng lần nhấn phím (mặc định 20 lần, cách 7 giây)
do.py xem                    đọc nhật ký, đo bộ nhớ, in đạt hay chưa đạt
"""
import os, statistics, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
LOG = os.path.expanduser("~/.local/state/snapvn/timing.log")
KEYS = HERE + "/keys.log"  # do keylog.py ghi


def lines(p):
    return open(p).read().splitlines() if os.path.exists(p) else []


def verdict(ok, enough=True):
    return "CHƯA ĐỦ MẪU" if not enough else "ĐẠT" if ok else "CHƯA ĐẠT"


def remind(n, gap):
    if os.path.exists(LOG):
        os.replace(LOG, LOG + ".cu")
    print("Đợi 6 giây để lần đầu là chụp nguội. Đừng chụp trước khi được nhắc.")
    time.sleep(6)
    for i in range(1, n + 1):
        print(f"\a[{i}/{n}] Nhấn Ctrl+Alt+Z, thấy Lớp phủ thì nhấn ESC", flush=True)
        time.sleep(gap)
    print("Xong. Chạy: python3 do.py xem")


def report():
    keys = [int(x) for x in lines(KEYS)]
    cold, drags, no_key = [], [], 0
    for line in lines(LOG):
        kind, *rest = line.split()
        d = dict(p.split("=", 1) for p in rest)
        if kind == "drag":
            drags.append((int(d["frames"]), float(d["median_ms"]), float(d["max_ms"])))
        elif d.get("cold") == "1" and "shown_ms" in d:
            act = int(d["act"])
            near = [k for k in keys if 0 <= act - k < 200_000]
            no_key += not near
            lag = (act - near[-1]) / 1000 if near else 0
            cold.append((lag + float(d["shown_ms"]), d))
    if cold:
        t = [x for x, _ in cold]
        mid, top = statistics.median(t), max(t)
        print(f"OKR-3: {len(t)} lần nguội, trung vị {mid:.0f} ms, lớn nhất {top:.0f} ms: "
              f"{verdict(mid <= 300 and top <= 500, len(t) >= 20)}")
        if no_key:
            print(f"  {no_key} lần không có mốc nhấn phím: keylog.py chưa chạy, số trên thiếu đoạn từ phím tới tín hiệu.")
        for x, d in cold:
            if x > 300:
                print("  chậm:", f"{x:.0f} ms", {k: v for k, v in d.items() if k.endswith("_ms")})
        empty = sum(d.get("patch", "R=-").startswith("R=-") for _, d in cold)
        print(f"T-1: {empty} lần có vùng R rỗng: {verdict(not empty, len(t) >= 20)}")
    else:
        print("Chưa có lần chụp nguội nào trong", LOG)
    for frames, mid, top in drags:
        if frames >= 100:
            print(f"T-3: kéo {frames} khung, trung vị {mid:.1f} ms, lớn nhất {top:.1f} ms: {verdict(mid <= 16.7)}")
    pid = subprocess.run(["pgrep", "-x", "snapvn"], capture_output=True, text=True).stdout.split()
    if len(pid) == 1:
        with open(f"/proc/{pid[0]}/smaps_rollup") as f:
            pss = next(int(x.split()[1]) for x in f if x.startswith("Pss:")) / 1024
        age = time.time() - os.stat(f"/proc/{pid[0]}").st_mtime
        print(f"OKR-2: PSS {pss:.0f} MB, {age / 60:.0f} phút sau khi khởi động: {verdict(pss <= 100, age >= 300)}")
        if age < 300:
            print("  Đợi đủ 5 phút kể từ lúc mở SnapVN rồi đo lại.")
    else:
        print("OKR-2: cần đúng một tiến trình snapvn, đang có", len(pid))


if sys.argv[1:2] == ["nhac"]:
    a = sys.argv[2:]
    remind(int(a[0]) if a else 20, float(a[1]) if len(a) > 1 else 7)
elif sys.argv[1:2] == ["xem"]:
    report()
else:
    sys.exit(__doc__)
