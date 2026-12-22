#!/usr/bin/env python3
"""Điều khiển máy ảo qua QMP, chạy trong WSL.

vm.py shot <tệp.png> | key ctrl-alt-t | type <chữ ASCII> | click X Y | drag X1 Y1 X2 Y2 [giữ]
vm.py sh <lệnh>   chạy lệnh trong máy ảo (cần agent.sh đang chạy trong đó)
Nối nhiều thao tác bằng dấu "," đứng riêng. Toạ độ theo điểm ảnh của ảnh chụp.
"""
import json, os, socket, struct, sys, tempfile, time

HOME = os.path.expanduser("~/snapvn-vm")
KEYS = {" ": "spc", "-": "minus", "=": "equal", "/": "slash", ".": "dot", ",": "comma",
        ";": "semicolon", "'": "apostrophe", "\\": "backslash", "`": "grave_accent",
        "[": "bracket_left", "]": "bracket_right", "\n": "ret"}
SHIFT = dict(zip('~!@#$%^&*()_+{}|:"<>?', "`1234567890-=[]\\;',./"))


class VM:
    def __init__(self):
        s = socket.socket(socket.AF_UNIX)
        s.connect(HOME + "/qmp.sock")
        self.f = s.makefile("rw")
        self.f.readline()
        self.cmd("qmp_capabilities")
        self.size = None

    def cmd(self, name, **args):
        self.f.write(json.dumps({"execute": name, "arguments": args}) + "\n")
        self.f.flush()
        while True:
            r = json.loads(self.f.readline())
            if "error" in r:
                sys.exit(r["error"]["desc"])
            if "return" in r:
                return r["return"]

    def events(self, *ev):
        self.cmd("input-send-event", events=list(ev))
        time.sleep(0.02)

    def shot(self, path):
        self.cmd("screendump", filename=os.path.abspath(path), format="png")

    def keys(self, names):
        ev = lambda k, d: {"type": "key", "data": {"down": d, "key": {"type": "qcode", "data": k}}}
        for k in names:
            self.events(ev(k, True))
        for k in reversed(names):
            self.events(ev(k, False))

    def type(self, text):
        for c in text:
            base = SHIFT.get(c, c.lower())
            k = KEYS.get(base, base)
            self.keys(["shift", k] if c in SHIFT or c.isupper() else [k])

    def move(self, x, y):
        if not self.size:
            with tempfile.NamedTemporaryFile(suffix=".png") as t:
                self.shot(t.name)
                self.size = struct.unpack(">II", open(t.name, "rb").read(24)[16:])
        self.events(*({"type": "abs", "data": {"axis": a, "value": round(v * 32767 / (n - 1))}}
                      for a, v, n in zip("xy", (x, y), self.size)))

    def button(self, down):
        self.events({"type": "btn", "data": {"down": down, "button": "left"}})

    def drag(self, x1, y1, x2, y2, hold=False):
        self.move(x1, y1)
        time.sleep(0.2)
        self.button(True)
        time.sleep(0.2)
        for i in range(1, 11):
            self.move(x1 + (x2 - x1) * i / 10, y1 + (y2 - y1) * i / 10)
        if not hold:
            self.button(False)


def sh(command, timeout=60):
    share, key = HOME + "/share/", str(time.time_ns())
    with open(share + key + ".tmp", "w") as f:
        f.write(command)
    os.rename(share + key + ".tmp", share + key + ".cmd")
    end = time.time() + timeout
    while not os.path.exists(share + key + ".done"):
        if time.time() > end:
            sys.exit("agent.sh không trả lời")
        time.sleep(0.05)
    print(open(share + key + ".out").read(), end="")
    for x in (".out", ".done"):
        os.remove(share + key + x)


def main(argv):
    vm, group = None, []
    for a in argv + [","]:
        if a != ",":
            group.append(a)
            continue
        op, *r = group
        group = []
        if op == "sh":
            sh(" ".join(r))
        elif op == "sleep":
            time.sleep(float(r[0]))
        else:
            vm = vm or VM()
            if op == "shot":
                vm.shot(r[0])
            elif op == "key":
                vm.keys(r[0].split("-"))
            elif op == "type":
                vm.type(" ".join(r) + "\n")
            elif op == "click":
                vm.move(*map(float, r))
                vm.button(True)
                vm.button(False)
            elif op == "drag":
                vm.drag(*map(float, r[:4]), hold=len(r) > 4)
            else:
                sys.exit("không rõ thao tác " + op)


main(sys.argv[1:])
