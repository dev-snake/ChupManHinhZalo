#!/usr/bin/env python3
"""Chụp màn hình máy ảo qua QMP: shot.py <tệp.png>"""
import json, os, socket, sys

s = socket.socket(socket.AF_UNIX)
s.connect(os.path.expanduser("~/snapvn-vm/qmp.sock"))
f = s.makefile("rw")
f.readline()
for cmd in ({"execute": "qmp_capabilities"},
            {"execute": "screendump",
             "arguments": {"filename": os.path.abspath(sys.argv[1]), "format": "png"}}):
    f.write(json.dumps(cmd) + "\n")
    f.flush()
    while True:
        r = json.loads(f.readline())
        if "error" in r:
            sys.exit(r["error"]["desc"])
        if "return" in r:
            break
