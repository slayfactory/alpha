#!/usr/bin/env python3
"""TK-956 step 2: a synthetic batch to exercise build_sig.py + read_sig.py end to end (coordinator 09.12) — no market data.

Planted cases:
  wf low tail (xk711 / 712)  WORKS: candidates with a low s_wf are mostly stops (P(stop) 0,45 vs 0,05) → the skip removes stops
  wf high tail (xk721 / 722) NULL-LIKE: s_wf carries nothing about the high tail beyond the planted low tail
  rule (xk731 … 742)         DEGENERATE: s_rule is a constant (−1) → every candidate ties at θ → realised flagged share ≈ 100 % ≠ q
  xk722                      OUT-OF-SET: one extra traded key that is not a candidate → STOP
Engine stand-in: a cell's trades = the base trades minus the cell's xk rows (no knock-on); gap-clean: 30 % of coin-days get an unrepaired gap at 12:00.

  python3 synth_sig.py <out dir> [draws=50]   → <out>/{cands.csv, sigscores.csv, meta.jsonl, b/…}; then build_sig.py and read_sig.py are run on it
"""
import csv
import json
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tk906"))
from affected import day_of, ms  # noqa: E402
from causes import W25, W26  # noqa: E402

WINS = [w for w in W25 if w[3] >= "2025-09-01"] + [w for w in W26 if w[0] != "fwd"]
SYMS = [f"S{i:02d}USDT" for i in range(12)]
DAY = 86_400_000


def main(out, draws=50):
    rnd = random.Random(956)
    os.makedirs(out, exist_ok=True)
    cands, base = [], {}
    for w, t0, lo, hi in WINS:
        d0, d1 = ms(lo), ms(hi) + DAY
        n = 60 * max(1, (d1 - d0) // (30 * DAY))
        for i in range(n):
            sym = rnd.choice(SYMS)
            sig = rnd.randrange(d0 + 3 * 3_600_000, d1 - 3_600_000)
            lv = rnd.randrange(0, 40)  # level id → chains (same w + sym + level)
            s_wf = rnd.random()
            p_stop = 0.45 if s_wf < 0.25 else 0.05
            u = rnd.random()
            kind, net = ("stop", -7.2) if u < p_stop else (("rt", -0.6) if u < p_stop + 0.35 else ("rt", 2.4))
            k = (sym, sig)
            if k in base:
                continue
            base[k] = dict(w=w, t0=ms(t0), ent=sig + 4, ext=sig + rnd.randrange(60_000, 3_600_000), net=net, kind=kind)
            cands.append(dict(sym=sym, sig_abs=sig, L_e8=100_000_000, w=w, level=lv, day=day_of(sig + 4), month=day_of(sig + 4)[:7], s_wf=s_wf))
    with open(f"{out}/cands.csv", "w", newline="") as f:
        wr = csv.DictWriter(f, ["sym", "sig_abs", "L_e8", "w", "level", "day", "month"], extrasaction="ignore")
        wr.writeheader()
        wr.writerows(cands)
    with open(f"{out}/sigscores.csv", "w", newline="") as f:
        wr = csv.writer(f)
        wr.writerow(["sym", "sig_abs", "month", "status", "t_frame", "age_ms", "dist_bps", "dist_ticks", "P_norm", "s_wf", "s_rule"])
        for c in cands:
            if rnd.random() < 0.03:
                wr.writerow([c["sym"], c["sig_abs"], c["month"], "no frame", "", "", "", "", "", "", ""])
            else:
                wr.writerow([c["sym"], c["sig_abs"], c["month"], "ok", c["sig_abs"] - 1000, 1000, 28.0, 3, 2.5, f"{c['s_wf']:.5f}", "-1.0"])
    with open(f"{out}/meta.jsonl", "w") as f:
        for sym, day in sorted({(c["sym"], day_of(c["sig_abs"])) for c in cands}):
            g = ms(day) + 12 * 3_600_000
            gap = rnd.random() < 0.3
            f.write(json.dumps(dict(sym=sym, day=day, status="ok", cov=dict(gaps=[g] if gap else [], unv=[[g, g + 1_800_000]] if gap else []))) + "\n")
    py = sys.executable
    subprocess.run([py, f"{HERE}/build_sig.py", f"{out}/cands.csv", f"{out}/sigscores.csv", f"{out}/b", str(draws)], check=True)
    cells = [l.split()[0] for l in open(f"{out}/b/cells.txt")]
    xk_of = {}
    for l in open(f"{out}/b/cells.txt"):
        nm, *kv = l.split()
        xk_of[nm] = next((int(x[3:]) for x in kv if x.startswith("xk=")), None)
    skip = {}
    for r in csv.DictReader(open(f"{out}/b/xe.csv")):
        skip.setdefault(int(r["cell"]), set()).add((r["sym"], int(r["sig_ms"])))
    for cell in cells:
        sk = skip.get(xk_of[cell], set())
        rows = {w: [] for w, _, _, _ in WINS}
        for k, v in base.items():
            if k not in sk:
                rows[v["w"]].append((k, v))
        if cell == "xk722":  # planted out-of-set key
            w, t0 = WINS[-1][0], ms(WINS[-1][1])
            rows[w].append((("ZZZUSDT", ms("2026-11-20") + 1000), dict(t0=t0, ent=ms("2026-11-20") + 1004, ext=ms("2026-11-20") + 9000, net=1.0, kind="rt")))
        for w, _, _, _ in WINS:
            d = f"{out}/b/{'y25' if w.startswith('y') else 'y26'}/{w}/{cell}"
            os.makedirs(d, exist_ok=True)
            with open(f"{d}/short-trades.csv", "w") as f:
                f.write("sym,sig_ms,entry_ms,exit_ms,net,kind\n")
                for (sym, sig), v in rows[w]:
                    t0 = v["t0"]
                    f.write(f"{sym},{sig - t0},{v['ent'] - t0},{v['ext'] - t0},{v['net']},{v['kind']}\n")
    print("synthetic batch:", len(cands), "candidates,", len(cells), "cells")


if __name__ == "__main__":
    main(sys.argv[1], *(int(a) for a in sys.argv[2:3]))
