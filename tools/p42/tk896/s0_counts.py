#!/usr/bin/env python3
"""TK-896 step 0: data check only (counts, no P&L): the K5N list with all signs defined; prints counts per sign and per half. No outcome is printed."""
import lib896 as X

rows = X.load()
print("rows", len(rows), "halves", {h: sum(r["half"] == h for r in rows) for h in ("A1", "A2", "F")})
nan = lambda v: v != v  # noqa: E731
for c in ("natr30", "l685_n", "act_h", "d24h", "lvl7", "s1"):
    print(c, "undefined", sum(nan(r[c]) for r in rows) if c != "s1" else 0)
print("l685_n max", max(r["l685_n"] for r in rows if r["l685_n"] == r["l685_n"]), "min", min(r["l685_n"] for r in rows if r["l685_n"] == r["l685_n"]))
for nm, sg, txt, _ in X.SIGNS:
    print(f"{nm:6s} {sg:+d} n ALL {sum(r['f_' + nm] for r in rows)} A1 {sum(r['f_' + nm] for r in rows if r['half'] == 'A1')} A2 {sum(r['f_' + nm] for r in rows if r['half'] == 'A2')}  {txt}")
print("w30 twin: same keys", all(r['key'] for r in rows))
