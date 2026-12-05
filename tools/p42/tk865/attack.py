#!/usr/bin/env python3
"""TK-865 attack on the engine batch (п. 45): where the Δ comes from, static (tape) vs engine by half, concentration.

  python3 attack.py [batch_root] [dis_dir] > attack.md
Engine = trades of every cell matched to the base by (window, coin, signal ms); static = farsim grids 1 / 2 (far part 50 %), months 01–06 = A1, 07–12 = A2.
"""
import os
import sys
from collections import defaultdict

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import eval as E  # noqa: E402  (loads trades per cell, same ownership as the evaluation)

ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/tk865/batch"
DIS = sys.argv[2] if len(sys.argv) > 2 else "/data/tk865/dis"
E.ROOT = ROOT
CELLS = [c for fam in E.FAM.values() for c in fam]
STATIC = {"t10": ("grid2", "rt off trail a2 rr3 X10"), "t15": ("grid2", "rt off trail a2 rr3 X15"), "t20": ("grid2", "rt off trail a2 rr3 X20"),
          "m10": ("grid2", "rt off time 60m X10"), "m15": ("grid2", "rt off time 60m X15"), "m20": ("grid2", "rt off time 60m X20"),
          "h10": ("grid", "hold X10 rfoff"), "h15": ("grid", "hold X15 rfoff"), "h20": ("grid", "hold X20 rfoff")}


def half(w):
    return "A1" if w in E.A1 else ("A2" if w in E.A2 else "FWD")


def static_by_half(sfx, name):
    r = pd.read_csv(f"{DIS}/far_{sfx}.csv")
    g = pd.read_csv(f"{DIS}/grid_{sfx}.csv")
    ci = g[g["name"] == name].cfg.iloc[0]
    r = r[r.cfg == ci].copy()
    f = np.minimum(0.5 * r.N, r.exit_sz)
    fee_far = np.where(r.kind_far == "x", 1.4e-4, 3.5e-4)
    r["dl"] = f * ((r.exit_px - r.far_px) / r.e_px + 0.9 * (3.5e-4 - fee_far)) * 5.0
    r["h"] = np.where(r.month <= "2026-06", "A1", "A2")
    return r.groupby("h").dl.sum().to_dict()


def main():
    out = []
    P = out.append
    base = E.load_cell(E.BASE)
    bk = {r["key"]: r for r in base}
    P("## Engine vs static (tape) Δ$ by half, far part 50 % of the lot, lev 5\n")
    P("| cell | static A1 | static A2 | engine A1 (matched + portfolio) | engine A2 | engine fwd (9 trades) |")
    P("|---|---|---|---|---|---|")
    rows = {}
    for c in CELLS:
        cr = E.load_cell(c)
        rows[c] = cr
        ck = {r["key"]: r for r in cr}
        eng = defaultdict(float)
        for k in set(ck) | set(bk):
            h = half((ck.get(k) or bk[k])["w"])
            eng[h] += (ck[k]["net"] if k in ck else 0.0) - (bk[k]["net"] if k in bk else 0.0)
        sa = static_by_half(*STATIC[c])
        P(f"| {c} | {sa.get('A1', 0):+.1f} | {sa.get('A2', 0):+.1f} | {eng['A1']:+.1f} | {eng['A2']:+.1f} | {eng['FWD']:+.1f} |")
    P("")
    P("## Portfolio effect: base trades the cell did not take, trades only the cell took (Σ $ lev 5)\n")
    P("| cell | base-only n · base Σ | cell-only n · cell Σ | matched n · Σ Δ |")
    P("|---|---|---|---|")
    for c in CELLS:
        ck = {r["key"]: r for r in rows[c]}
        lost = [bk[k]["net"] for k in bk if k not in ck]
        new = [ck[k]["net"] for k in ck if k not in bk]
        md = [ck[k]["net"] - bk[k]["net"] for k in ck if k in bk]
        P(f"| {c} | {len(lost)} · {sum(lost):+.1f} | {len(new)} · {sum(new):+.1f} | {len(md)} · {sum(md):+.1f} |")
    P("")
    P("## Δ$ of matched trades by base trade class and half\n")
    P("| cell | half | base stop (n · Δ) | base win (n · Δ) | base loss (n · Δ) | base-win → cell stop (n · Δ) | base-rt → cell stop (n · Δ) |")
    P("|---|---|---|---|---|---|---|")
    for c in CELLS:
        ck = {r["key"]: r for r in rows[c]}
        for h in ("A1", "A2"):
            cls = defaultdict(list)
            conv_w, conv_r = [], []
            for k, b in bk.items():
                if k not in ck or half(b["w"]) != h:
                    continue
                d = ck[k]["net"] - b["net"]
                cl = "stop" if b["kind"] == "stop" else ("win" if b["net"] > 0 else "loss")
                cls[cl].append(d)
                if b["kind"] != "stop" and ck[k]["kind"] == "stop":
                    (conv_w if b["net"] > 0 else conv_r).append(d)
            fm = lambda v: f"{len(v)} · {sum(v):+.1f}"
            P(f"| {c} | {h} | {fm(cls['stop'])} | {fm(cls['win'])} | {fm(cls['loss'])} | {fm(conv_w)} | {fm(conv_r)} |")
    P("")
    P("## Concentration of ΔΣ (paired by day): share of the ten best days, ΔΣ without the best ten days, ΔΣ without January\n")
    P("| cell | ΔΣ A1 | top-10 days | ΔΣ A1 w/o top 10 | ΔΣ A1 w/o Jan | ΔΣ A2 | worst-10 days A2 | ΔΣ A2 w/o worst 10 |")
    P("|---|---|---|---|---|---|---|---|")
    for c in CELLS:
        res = []
        for h, wins in (("A1", E.A1), ("A2", E.A2)):
            rs, bs = E.pick(rows[c], wins), E.pick(base, wins)
            xa, xb = E.series(rs, *E.HALF_RANGE[h]), E.series(bs, *E.HALF_RANGE[h])
            n = max(len(xa), len(xb))
            d = np.pad(xa, (0, n - len(xa))) - np.pad(xb, (0, n - len(xb)))
            res.append((d, E.HALF_RANGE[h][0]))
        d1, d2 = res[0][0], res[1][0]
        jan = d1[:31].sum()
        P(f"| {c} | {d1.sum():+.1f} | {np.sort(d1)[-10:].sum():+.1f} | {d1.sum() - np.sort(d1)[-10:].sum():+.1f} | {d1.sum() - jan:+.1f} | {d2.sum():+.1f} | {np.sort(d2)[:10].sum():+.1f} | {d2.sum() - np.sort(d2)[:10].sum():+.1f} |")
    P("")
    P("## Worst / best days of ΔΣ (cell − base, by exit day, whole period): date · ΔΣ · cell stops that day (coins)\n")
    for c in ("t10", "m10", "h10"):
        dd = defaultdict(float)
        stp = defaultdict(list)
        for r in rows[c]:
            dd[r["xdate"]] += r["net"]
            if r["kind"] == "stop":
                stp[r["xdate"]].append(r["sym"].replace("USDT", ""))
        for r in base:
            dd[r["xdate"]] -= r["net"]
        srt = sorted(dd.items(), key=lambda kv: kv[1])
        fmt = lambda kv: f"{kv[0]} {kv[1]:+.0f} ({len(stp[kv[0]])}: {','.join(stp[kv[0]][:6])})"
        P(f"- {c} worst 6: " + "; ".join(fmt(kv) for kv in srt[:6]))
        P(f"- {c} best 6: " + "; ".join(fmt(kv) for kv in srt[-6:][::-1]))
    P("")
    P("## Trade-level exit kind of the last leg (the far part ends last in the far cells): n · Σ $ · hold min (median / p90), entry → last exit\n")
    P("| cell | stop | rt | trail | tx | other kinds (name n · Σ) |")
    P("|---|---|---|---|---|---|")
    for c in [E.BASE] + CELLS:
        rs = base if c == E.BASE else rows[c]
        cells_ = []
        known = ("stop", "rt", "trail", "tx")
        for k in known:
            xs = [r for r in rs if r["kind"] == k]
            h = [(r["ext"] - r["ent"]) / 60000.0 for r in xs]
            cells_.append(f"{len(xs)} · {sum(r['net'] for r in xs):+.0f} · {np.median(h):.0f} / {np.percentile(h, 90):.0f}" if xs else "0")
        oth = defaultdict(list)
        for r in rs:
            if r["kind"] not in known:
                oth[r["kind"]].append(r["net"])
        P(f"| {c} | " + " | ".join(cells_) + " | " + ", ".join(f"{k} {len(v)} · {sum(v):+.0f}" for k, v in sorted(oth.items())) + " |")
    print("\n".join(out))


if __name__ == "__main__":
    main()
