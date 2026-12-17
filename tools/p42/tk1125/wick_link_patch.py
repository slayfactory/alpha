#!/usr/bin/env python3
"""TK-1125: put the link to /wick/ into the LIVE index.html of :8090 without a rebuild or a restart (idempotent; publish.sh builds the same link from tk593_template.html, so the next publish keeps it).
usage (srv): python3 wick_link_patch.py /data/pages/ml/index.html"""
import sys

p = sys.argv[1]
b = open(p, "rb").read()
if b"wick-link" in b:
    print("link already there")
    sys.exit(0)
m1 = b'id="toptabs" role="tablist"></div><button id="theme-toggle"'
n1 = 'id="toptabs" role="tablist"></div><a id="wick-link" href="wick/" title="TK-1125: все сделки шпилей на графиках">Шпили · сделки →</a><button id="theme-toggle"'.encode("utf-8")
css = '#wick-link{font:500 12.5px inherit;color:var(--mfg);text-decoration:none;padding:5px 10px;border:1px solid var(--border);border-radius:6px;white-space:nowrap}#wick-link:hover{color:var(--fg);background:var(--muted)}\n'.encode("utf-8")
assert b.count(m1) == 1 and b.count(b"</style>") >= 1, "index.html is not the expected page"
b = b.replace(m1, n1).replace(b"</style>", css + b"</style>", 1)
open(p + ".tmp", "wb").write(b)
import os
os.replace(p + ".tmp", p)
print("link added")
