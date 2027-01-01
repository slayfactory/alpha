#!/usr/bin/env python3
"""TK-1129: the median over the rounds of p50 / p90 / p99 of each stage of road-stages.log, a case and a variant.
usage: road-stages.py road-stages.log [stage part..]"""
import re
import statistics as st
import sys

want = sys.argv[2:] or ["whole", "ours"]
got = {}
for line in open(sys.argv[1], encoding="utf-8"):
    m = re.match(r"r\d+ (.*?) \| (\S+) \| stage (.*?) p50 (\S+) p90 (\S+) p99 (\S+)", line)
    if m and any(w in m[3] for w in want):
        got.setdefault((m[1], m[3].strip()), {}).setdefault(m[2], []).append(tuple(map(float, m.groups()[3:])))
print("case | stage | m | h3 | h4")
for (case, stage), of in got.items():
    cells = [" / ".join(f"{st.median(x):.1f}" for x in zip(*of[n])) if n in of else "-" for n in ("m", "h3", "h4")]
    print(" | ".join([case, stage.split(":")[0], *cells]))
