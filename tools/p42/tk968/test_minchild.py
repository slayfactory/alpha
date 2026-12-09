#!/usr/bin/env python3
"""TK-968 FIX 8 follow-up: the planted eat feature reaches AUC 0,993 but first-fire precision 5 % under min_child_samples = 1 % of the
training rows (positives are < 1 % of the eat frames, so no leaf can hold only positives). Q2 on the planted synthetic set under three
rules.   python3 test_minchild.py <planted dir> <out dir>"""
import re
import sys

import lib968 as L
import q2

L.PARAMS["num_threads"] = 1
_init = L.Boot.__init__
L.Boot.__init__ = lambda self, y, p, grp, draws=2000, seed=968: _init(self, y, p, grp, draws=100, seed=seed)
for of, fr in (("rows", 0.01), ("pos", 0.01), ("rows", 0.0)):
    L.MIN_CHILD_OF, L.MIN_CHILD_FRAC = of, fr
    q2.main(sys.argv[1], f"{sys.argv[2]}/{of}-{fr}")
    t = open(f"{sys.argv[2]}/{of}-{fr}/q2.md", encoding="utf-8").read()
    for st in ("T", "A"):
        m = re.search(rf"\| {st} \| W \| (.*)", t)
        print(f"min_child = max(15, {fr} × {of}) · set {st} W: {m.group(1) if m else None}", flush=True)
