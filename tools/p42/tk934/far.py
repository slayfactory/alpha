#!/usr/bin/env python3
"""TK-934 item 3 report: far part of H10 exiting on market short-liquidation spikes (engine cells <base>z of /data/tk934/run/<series>) vs H10 and base (TK-918 run),
TK-929 Y2 beside.   python far.py <out dir>"""
import math
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib as L  # noqa: E402

OUT = sys.argv[1]
SER = ["W5Xp90", "W5Xp97", "W60Xp90", "W60Xp97"]
PER = {"2025H2": ("2025-06-28", "2025-12-31"), "2026": ("2026-01-01", "2026-12-06")}
rng = np.random.default_rng(9341)
present, ok_all, _, first = L.coverage(extra=["/data/tk934/liq/log.csv"])


def load_dir(root, cell):
    """trades of a cell from a run root laid out <root>/<w>/<cell> (TK-934) or /data/tk9xx/run/{hist/<w>,fwd}/<cell>."""
    save = L.RUN
    rows = []
    for w, t0, lo, hi, d in L.windows():
        if w[0] == "y" and w < "y06":
            continue
        dd = f"{root}/{w}" if "tk934" in root else d.replace(L.RUN, root)
        if not os.path.exists(f"{dd}/{cell}/short-trades.csv"):
            return None
        b = L.ms(t0)
        for r in pd.read_csv(f"{dd}/{cell}/short-trades.csv").itertuples():
            ent = b + int(r.entry_ms)
            day = L.dstr(ent)
            if not lo <= day <= hi or (w == "fwd" and day > L.FWD_D and r.kind == "forced") or b + int(r.sig_ms) - 60 * L.MIN < first:
                continue
            rows.append(dict(w=w, sym=r.sym, sig=b + int(r.sig_ms), ent=ent, ext=b + int(r.exit_ms), kind=r.kind, takes=int(r.takes), usd=float(r.net) * L.USD,
                             period="2026" if ent >= L.P26 else "2025H2", xday=L.dstr(b + int(r.exit_ms))))
    L.RUN = save
    return pd.DataFrame(rows)


def daily(s, per):
    lo, hi = PER[per]
    ix = pd.date_range(lo, hi).strftime("%Y-%m-%d")
    return s[s.period == per].groupby("xday").usd.sum().reindex(ix, fill_value=0.0).to_numpy()


def stats(x):
    eq = np.cumsum(x)
    peak = np.maximum.accumulate(np.concatenate([[0.0], eq]))[1:]
    hi, last, longest = 0.0, 0, 0
    for i, v in enumerate(eq):
        if v > hi + 1e-9:
            hi, last = v, i
        longest = max(longest, i - last)
    return float(eq[-1]), float(x.mean() / x.std() * math.sqrt(365)) if x.std() > 0 else 0.0, float((peak - eq).max()), longest


def boot(x, nb=10000):
    n = len(x)
    b = max(1, math.ceil(n ** (1 / 3)))
    k = math.ceil(n / b)
    st = rng.integers(0, n - b + 1, size=(nb, k))
    ix = (st[:, :, None] + np.arange(b)[None, None, :]).reshape(nb, -1)[:, :n]
    s = x[ix].sum(axis=1)
    return np.quantile(s, 0.025), np.quantile(s, 0.975), min(1.0, 2 * min((s <= 0).mean(), (s >= 0).mean()))


def f(v, k=1):
    return f"{v:+,.{k}f}".replace(",", " ").replace(".", ",")


def g(v, k=1):
    return f"{v:,.{k}f}".replace(",", " ").replace(".", ",")


md = []
p = md.append
p("# TK-934 item 3 — far part of H10 exits on a market short-liquidation spike (PS-1205)\n")
p("Money = engine net × 5. Δ vs H10 = cell − H10 by exit day; interval day-block bootstrap 95 %; Holm over 4 cells per base. Y2 = TK-929 alt-bounce 2 % (beside).\n")
res = []
for name, cell in L.BASES:
    base = load_dir("/data/tk918/run", cell)
    h10 = load_dir("/data/tk918/run", cell + "f50s25t24")
    y2 = load_dir("/data/tk929/run", cell + "Y2")
    p(f"\n## {name}\n")
    p("| variant | period | n | Σ $ (% of 500) | Sharpe | dd $ (%) | re-high d | Δ vs H10 $ [95 %] | far exits changed n: H10 far hits → $ · H10 new stops → $ · other → $ |")
    p("|---|---|---|---|---|---|---|---|---|")
    var = [("base", base), ("H10", h10), ("Y2 (TK-929)", y2)] + [(s, load_dir(f"/data/tk934/run/{s}", cell + "z")) for s in SER]
    bk = base.set_index(["w", "sym", "sig"])
    hk = h10.set_index(["w", "sym", "sig"])
    for vn, v in var:
        if v is None:
            p(f"| {vn} | – | not run |")
            continue
        r = dict(base=name, v=vn)
        pooled = []
        for per in PER:
            x = daily(v, per)
            xh = daily(h10, per)
            S, sh, dd, rh = stats(x)
            lo, hi, pv = boot(x - xh)
            pooled.append(x - xh)
            r[per] = dict(D=float((x - xh).sum()), dd=dd, dd_h=stats(xh)[2])
            ch = ""
            if vn not in ("base", "H10"):
                vk = v[v.period == per].set_index(["w", "sym", "sig"])
                j = vk.join(hk, rsuffix="_h", how="inner").join(bk[["takes", "kind"]].rename(columns={"takes": "takes_b", "kind": "kind_b"}), how="left")
                j = j[(j.usd - j.usd_h).abs() > 1e-6]
                hit = j.takes_h > j.takes_b
                ns = (j.kind_h == "stop") & (j.kind_b != "stop")
                oth = ~hit & ~ns
                ch = " · ".join(f"{int(m.sum())} · {f(j.usd_h[m].sum(), 0)} → {f(j.usd[m].sum(), 0)}" for m in (hit, ns, oth))
            p(f"| {vn} | {per} | {int((v.period == per).sum())} | {f(S)} ({f(S / 5, 0)} %) | {g(sh, 2)} | {g(dd)} ({g(dd / 5, 0)} %) | {rh} | "
              f"{f(r[per]['D'])} [{f(lo, 0)}; {f(hi, 0)}] | {ch} |")
        lo, hi, pv = boot(np.concatenate(pooled))
        r["pool"] = dict(D=float(np.concatenate(pooled).sum()), lo=lo, hi=hi, p=pv)
        res.append(r)
for name, _ in L.BASES:
    rs = [r for r in res if r["base"] == name and r["v"] in SER]
    order = sorted(range(len(rs)), key=lambda i: rs[i]["pool"]["p"])
    run = 0.0
    for k, i in enumerate(order):
        run = max(run, min(1.0, (len(rs) - k) * rs[i]["pool"]["p"]))
        rs[i]["pool"]["holm"] = run
p("\n## Reading (PS-1205: Δ vs H10 > 0 in both periods AND dd ≤ H10 dd in each, on K0 and K5N; Holm over 4)\n")
p("| base | cell | Δ 2025 H2 | Δ 2026 | dd 2025 H2 vs H10 | dd 2026 vs H10 | pooled Δ [95 %] · Holm p | reading |")
p("|---|---|---|---|---|---|---|---|")
for r in res:
    if r["v"] not in SER:
        continue
    a, b = r["2025H2"], r["2026"]
    ok = a["D"] > 0 and b["D"] > 0 and a["dd"] <= a["dd_h"] and b["dd"] <= b["dd_h"]
    rd = "pass" if ok else ("same sign, dd fails" if a["D"] > 0 and b["D"] > 0 else ("costs" if a["D"] < 0 and b["D"] < 0 else "flips"))
    pl = r["pool"]
    p(f"| {r['base']} | {r['v']} | {f(a['D'])} | {f(b['D'])} | {g(a['dd'])} vs {g(a['dd_h'])} | {g(b['dd'])} vs {g(b['dd_h'])} | "
      f"{f(pl['D'])} [{f(pl['lo'], 0)}; {f(pl['hi'], 0)}] · {g(pl['holm'], 3)} | {rd} |")
os.makedirs(OUT, exist_ok=True)
open(f"{OUT}/far.md", "w").write("\n".join(md) + "\n")
print("\n".join(md[-16:]))
