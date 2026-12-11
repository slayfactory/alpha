#!/usr/bin/env python3
"""TK-1002 mechanism: the newly fired trades of each variant by the class of the engine row ((a) cell): n and Σ Δ % per class, the best single trade, Σ without it, the 2025 / 2026-old / new-days split; RIVERUSDT decision.
  python3 -I mech.py <model.json> <out.txt>"""
import collections
import json
import sys

M = json.load(open(sys.argv[1]))
out = []
P = out.append
per = lambda r: "P25" if r["mo"] < "2026" else ("P26o" if r["day"] <= "2026-11-13" else "NEW")  # noqa: E731
for sh in ("S1", "S2", "S3"):
    for ln in ("K0N", "K5N"):
        eng = {r["id"]: r for r in M["cells"][f"{sh}/{ln}/a"]}
        for v in ("b", "c", "e", "f"):
            new = [r for r in M["cells"][f"{sh}/{ln}/{v}"] if r.get("new") and not r.get("re")]
            by = collections.defaultdict(lambda: [0, 0.0])
            sp = collections.defaultdict(lambda: [0, 0.0])
            for r in new:
                e = eng[r["id"]]
                c = "stop" if e["kind"] == "stop" else ("win" if e["pnl"] > 0 else "small")
                by[c][0] += 1
                by[c][1] += r["dlt"]
                sp[per(r)][0] += 1
                sp[per(r)][1] += r["dlt"]
            tot = sum(r["dlt"] for r in new)
            best = max(new, key=lambda r: r["dlt"]) if new else None
            P(f"{sh} {ln} ({v}): newly fired {len(new)} | " + " | ".join(f"{c} {by[c][0]} · {by[c][1]:+.2f}" for c in ("stop", "small", "win")) + f" | Σ Δ {tot:+.2f} | best {best['sym'] if best else '-'} {best['day'] if best else ''} {best['dlt'] if best else 0:+.2f} → without it {tot - (best['dlt'] if best else 0):+.2f} | "
              + " ".join(f"{p} {sp[p][0]} · {sp[p][1]:+.2f}" for p in ("P25", "P26o", "NEW")))
    dec = M["cells"][f"{sh}/K0N/dec"]
    for k, d in dec.items():
        if k.startswith("RIVERUSDT-") and d["ever"] is not None and d.get("run") is not None and d["close"] > 0.99:
            P(f"{sh} RIVERUSDT {k}: run {d['run']} ever {d['ever']} close/entry {d['close']:.5f} busy {d['busy']} untouched {d['untouched']}")
open(sys.argv[2], "w").write("\n".join(out) + "\n")
print("\n".join(out))
