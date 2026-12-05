#!/usr/bin/env python3
"""TK-863 phase 3: report of the pre-registered critic cells C0–C7 (Chronicle PS-1160) — lev 5 money, A1/A2 selection / confirmation, what the run must show.

  python3 cells_report.py /data/tk863/cells > report.md            (srv; venv python with numpy)

C0..C6 = engine cells (hist/<w>/<cell>, fwd/<cell>); C7 = the C0 trades with the size × 1.5 where span_min < 120 (derived exactly, no engine run).
Halves: A1 = m01–m06 (entry days 01.01–30.06), A2 = wa wb wc n1 (01.07–24.11), F = forward + live 25.11–04.12 (observation only). Money = engine net × 5; % of the 500 $ margin = $ / 5.
Acceptance per cell, in BOTH A1 and A2: (a) paired-by-day ΔΣ > 0; (b) Holm-adjusted (7 cells, α 0.05, per half) one-sided block bootstrap of H0 «ΔΣ ≤ −20 $» rejected (circular blocks ⌈n^{1/3}⌉ days, 10 000, seed 863);
(c) longest days to a new high ≤ C0 + 3; (d) max drawdown $ ≤ C0 (C7: ≤ 1.2 × C0 and no single day ≤ −150 $). fx rule: choose on one half, confirm on the other, cross; both directions must pick the same value.
"""
import csv
import datetime as dt
import json
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
ARGV = sys.argv[:]
sys.argv = [sys.argv[0]]
import t60_report as T  # noqa: E402

ROOT = ARGV[1] if len(ARGV) > 1 else "/data/tk863/cells"
CELLS = ["c0", "c1", "c2", "c3", "c4", "c5", "c6"]
NAMES = {"c0": "C0 base", "c1": "C1 fx=180", "c2": "C2 fx=120", "c3": "C3 NATR30 ≥ 3 %", "c4": "C4 n_mem ≤ 2", "c5": "C5 fx=120 + NATR30 ≥ 3 %", "c6": "C6 skip gap1 ≥ 2 d",
         "c7": "C7 size ×1.5 if span < 120 min (derived)"}
A1 = ["m01", "m02", "m03", "m04", "m05", "m06"]
A2 = ["wa", "wb", "wc", "n1"]
HALF = {"A1": ("2026-01-01", "2026-06-30"), "A2": ("2026-07-01", "2026-11-24"), "F": ("2026-11-25", "2026-12-04"), "ALL": ("2026-01-01", "2026-12-04")}
LAST = "2026-12-04"
DAY = T.DAY
EPS = 1e-6  # float tolerance for «≤ base» (the same drawdown episode summed in a different order differs by ~1e-13 $)
BASE = {w: T.ms(t0) for w, t0, *_ in T.WIN}
BASE["fwd"] = T.ms(T.FWD_T0)


def ld(run, w, t0, lo, hi, drop_forced_after=None):
    base = T.ms(t0)
    out = []
    for r in csv.DictReader(open(os.path.join(run, "short-trades.csv"))):
        ent = base + int(r["entry_ms"])
        d = T.day_of(ent)
        if not (lo <= d <= hi):
            continue
        if drop_forced_after and d > drop_forced_after and r["kind"] == "forced":
            continue
        out.append(dict(w=w, sym=r["sym"], sig=int(r["sig_ms"]), key=(w, r["sym"], int(r["sig_ms"])), ent=ent, ext=base + int(r["exit_ms"]), kind=r["kind"], pnl=float(r["net"]) * T.SCALE, day=d,
                        half="A1" if w in A1 else "A2" if w in A2 else "F"))
    return out


def load_cell(cell):
    rows = []
    for w, t0, lo, hi in T.WIN:
        rows += ld(f"{ROOT}/hist/{w}/{cell}", w, t0, lo, hi)
    rows += ld(f"{ROOT}/fwd/{cell}", "fwd", T.FWD_T0, T.FWD_LO, LAST, drop_forced_after=T.D)
    return rows


def daily(rows, start, end):
    n = (T.ms(end) - T.ms(start)) // DAY + 1
    v = np.zeros(n)
    for r in rows:
        k = (T.ms(r["day"]) - T.ms(start)) // DAY
        if 0 <= k < n:
            v[k] += r["pnl"]
    return v


def stats(rows, start, end):
    rows = sorted(rows, key=lambda r: r["ext"])
    v = daily(rows, start, end)
    n_days = len(v)
    sd = v.std(ddof=1)
    sharpe = v.mean() / sd * math.sqrt(365) if sd > 0 else float("nan")
    cum = peak = dd = dd_pct = 0.0
    last_hi = T.ms(start)
    gaps = []
    for r in rows:
        cum += r["pnl"]
        if cum > peak:
            gaps.append(r["ext"] - last_hi)
            peak, last_hi = cum, r["ext"]
        if peak - cum > dd:
            dd, dd_pct = peak - cum, (peak - cum) / (T.MARGIN + peak) * 100
    gaps.append(T.ms(end) + DAY - last_hi)
    g = np.array(gaps) / DAY
    # share of days under water: closed-trade curve at the end of each UTC day
    eq = np.zeros(n_days)
    for r in rows:
        k = min(max((r["ext"] - T.ms(start)) // DAY, 0), n_days - 1)
        eq[k] += r["pnl"]
    ce = np.cumsum(eq)
    under = float(np.mean(ce < np.maximum.accumulate(np.maximum(ce, 0)))) if n_days else 0.0
    wins = [r for r in rows if r["pnl"] > 0]
    stops = [r for r in rows if r["kind"] == "stop"]
    loss = [r for r in rows if r["pnl"] <= 0 and r["kind"] != "stop"]
    tot = sum(r["pnl"] for r in rows)
    return dict(n=len(rows), tot=tot, pct=tot / T.MARGIN * 100, win=len(wins), aw=float(np.mean([r["pnl"] for r in wins])) if wins else 0.0, nl=len(loss),
                al=float(np.mean([r["pnl"] for r in loss])) if loss else 0.0, ns=len(stops), ss=sum(r["pnl"] for r in stops), dd=dd, dd_pct=dd_pct, sharpe=sharpe,
                gmax=float(g.max()), gmean=float(g.mean()), gp90=float(np.percentile(g, 90)), under=under * 100, minday=float(v.min()) if n_days else 0.0, days=n_days)


def fmt(s):
    return (f"n {s['n']} · Σ {s['tot']:+.1f} $ ({s['pct']:+.1f} %) · wins {s['win']} avg {s['aw']:+.2f} · losses {s['nl']} avg {s['al']:+.2f} · stops {s['ns']} / {s['ss']:+.1f} $ · "
            f"max dd {s['dd']:.1f} $ ({s['dd_pct']:.1f} %) · Sharpe {s['sharpe']:.2f} · re-high max/mean/p90 {s['gmax']:.0f}/{s['gmean']:.1f}/{s['gp90']:.0f} d · under water {s['under']:.0f} % of days")


def boot_p(delta, thr=-20.0, B=10000, seed=863):
    n = len(delta)
    b = max(1, math.ceil(n ** (1 / 3)))
    k = math.ceil(n / b)
    rng = np.random.default_rng(seed)
    st = rng.integers(0, n, size=(B, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = delta[idx.reshape(B, -1)[:, :n]].sum(axis=1)
    return (int((sums <= thr).sum()) + 1) / (B + 1), b


def holm(ps, alpha=0.05):
    order = sorted(ps, key=lambda c: ps[c])
    m = len(order)
    ok = {}
    alive = True
    for i, c in enumerate(order):
        alive = alive and ps[c] <= alpha / (m - i)
        ok[c] = alive
    return ok


def ftab_rows():
    t = {}
    for w in BASE:
        p = f"{ROOT}/ftab_{w}.csv"
        if os.path.exists(p):
            for r in csv.DictReader(open(p)):
                t[(w, r["sym"], int(r["sig_ms"]))] = r
    return t


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return float("nan")


def cut(cell, f):
    al, nat, nm, g1 = num(f["age_last_min"]), num(f["natr30"]), num(f["n_mem"]), num(f["gap1_min"])
    return {"c1": al > 180, "c2": al > 120, "c3": nat < 3, "c4": nm > 2, "c5": al > 120 or nat < 3, "c6": g1 >= 2880}.get(cell, False)


def meta_filter(cell):
    tot = [0, 0, 0, 0]
    for w, *_ in T.WIN:
        p = f"{ROOT}/hist/{w}/{cell}/meta.json"
        if os.path.exists(p):
            tot = [a + b for a, b in zip(tot, json.load(open(p))["short"]["filter_[cands,dropped,no_key,no_value]"])]
    p = f"{ROOT}/fwd/{cell}/meta.json"
    if os.path.exists(p):
        tot = [a + b for a, b in zip(tot, json.load(open(p))["short"]["filter_[cands,dropped,no_key,no_value]"])]
    return tot


def main():
    rows = {c: load_cell(c) for c in CELLS}
    ft = ftab_rows()
    # gate: C0 = the page
    idx = json.load(open(T.IDX))
    cc = {k: i for i, k in enumerate(idx["cols"])}
    page = {(t[cc["sym"]], t[cc["entry_ms"]]): t[cc["pnl"]] * T.SCALE for t in idx["trades"]}
    mine = {(r["sym"], r["ent"]): r["pnl"] for r in rows["c0"]}
    miss, extra = [k for k in page if k not in mine], [k for k in mine if k not in page]
    md = max((abs(mine[k] - page[k]) for k in page if k in mine), default=0)
    print(f"Gate C0 vs page «База 2,5 % · плечо 5»: page {len(page)} trades, C0 {len(mine)}, missing {len(miss)}, extra {len(extra)}, max |Δ$| {md:.2e}, Σ page {sum(page.values()):+.3f}, Σ C0 {sum(mine.values()):+.3f}\n")
    # C7: exact derived from C0
    c7 = []
    for r in rows["c0"]:
        f = ft.get(r["key"])
        sp = num(f["span_min"]) if f else float("nan")
        c7.append(dict(r, pnl=r["pnl"] * (1.5 if sp < 120 else 1.0)))
    rows["c7"] = c7
    allc = CELLS + ["c7"]
    print("Filter statistics [candidates, dropped, no_key, no_value] (no_key and no_value must be 0):")
    for c in CELLS[1:]:
        if c in ("c3", "c4", "c5", "c6"):
            print(f"- {c}: {meta_filter(c)}")
    print()
    # per-cell statistics
    for h, (s, e) in HALF.items():
        print(f"\n### {h} ({s} … {e})\n")
        for c in allc:
            print(f"- **{NAMES[c]}**: " + fmt(stats([r for r in rows[c] if h == "ALL" or r["half"] == h], s, e)))
    # acceptance
    ps, acc = {}, {}
    for h in ("A1", "A2"):
        s, e = HALF[h]
        d0 = daily([r for r in rows["c0"] if r["half"] == h], s, e)
        ps[h] = {}
        for c in allc[1:]:
            dc = daily([r for r in rows[c] if r["half"] == h], s, e)
            ps[h][c] = boot_p(dc - d0)
    hol = {h: holm({c: p for c, (p, _) in ps[h].items()}) for h in ps}
    st = {(c, h): stats([r for r in rows[c] if r["half"] == h], *HALF[h]) for c in allc for h in ("A1", "A2")}
    print("\n### Acceptance (Chronicle PS-1160)\n\n| cell | half | (a) ΔΣ $ | (b) boot p (block) / Holm | (c) re-high max d (C0 +3) | (d) max dd $ (C0) | pass |\n|---|---|---|---|---|---|---|")
    for c in allc[1:]:
        res = []
        for h in ("A1", "A2"):
            s0, sc = st[("c0", h)], st[(c, h)]
            a = sc["tot"] - s0["tot"]
            okb = hol[h][c]
            okc = sc["gmax"] <= s0["gmax"] + 3 + EPS
            okd = sc["dd"] <= (1.2 * s0["dd"] if c == "c7" else s0["dd"]) + EPS and (sc["minday"] > -150 if c == "c7" else True)
            ok = a > 0 and okb and okc and okd
            res.append(ok)
            wd = ", worst day %+.1f" % sc["minday"] if c == "c7" else ""
            print(f"| {NAMES[c]} | {h} | {a:+.1f} | p {ps[h][c][0]:.4f} (block {ps[h][c][1]}) / {'ok' if okb else 'no'} | {sc['gmax']:.0f} ({s0['gmax']:.0f}) {'ok' if okc else 'no'} | {sc['dd']:.3f} ({s0['dd']:.3f}) {'ok' if okd else 'no'}{wd} | {'yes' if ok else 'no'} |")
        acc[c] = all(res)
    # fx rule
    def pick(h):
        best = [(st[(c, h)]["tot"] - st[("c0", h)]["tot"], c) for c in ("c1", "c2") if st[(c, h)]["tot"] - st[("c0", h)]["tot"] > 0]
        return max(best)[1] if best else None
    p1, p2 = pick("A1"), pick("A2")
    fx_ok = p1 is not None and p1 == p2 and acc[p1]
    print(f"\nfx rule: chosen on A1 = {p1}, chosen on A2 = {p2}; kept = {fx_ok} (needs the same value in both directions and (a)–(d) in both halves)")
    print("\nAccepted cells (both halves, (a)–(d)): " + (", ".join(NAMES[c] for c in allc[1:] if acc[c] and (c not in ("c1", "c2") or fx_ok)) or "none"))
    # static overlap, new trades
    print("\n### Removed / new trades against C0 (A + F)\n\n| cell | static cut set | removed in the cell | overlap (static ∩ removed / static) | removed, not in the static set | new trades n · Σ $ |\n|---|---|---|---|---|---|")
    k0 = {r["key"]: r for r in rows["c0"]}
    for c in CELLS[1:]:
        kc = {r["key"] for r in rows[c]}
        stat = {k for k, r in k0.items() if k in ft and cut(c, ft[k])}
        rem = {k for k in k0 if k not in kc}
        new = [r for r in rows[c] if r["key"] not in k0]
        print(f"| {NAMES[c]} | {len(stat)} (Σ {sum(k0[k]['pnl'] for k in stat):+.1f}) | {len(rem)} (Σ {sum(k0[k]['pnl'] for k in rem):+.1f}) | {len(stat & rem)}/{len(stat)} = {len(stat & rem) / max(len(stat), 1) * 100:.0f} % | {len(rem - stat)} | {len(new)} · {sum(r['pnl'] for r in new):+.1f} |")
    tz = dt.timezone(dt.timedelta(hours=4))
    print("\nRemoved trades of the small cut sets, entry GMT+4:")
    for c in ("c4", "c6"):
        kc = {r["key"] for r in rows[c]}
        rem = sorted([r for k, r in k0.items() if k not in kc], key=lambda r: r["ent"])
        print(f"- {c} ({len(rem)}): " + "; ".join(f"{r['sym']} {dt.datetime.fromtimestamp(r['ent'] / 1000, tz).strftime('%d.%m %H:%M')} {r['half']} {r['kind']} {r['pnl']:+.1f}" for r in rem))
    print("\nNew trades (entered through freed slots), per cell:")
    for c in CELLS[1:]:
        new = sorted([r for r in rows[c] if r["key"] not in k0], key=lambda r: r["ent"])
        print(f"- {c}: " + ("; ".join(f"{r['sym']} {dt.datetime.fromtimestamp(r['ent'] / 1000, tz).strftime('%d.%m %H:%M')} {r['kind']} {r['pnl']:+.1f}" for r in new[:40]) or "none") + (f" … (+{len(new) - 40})" if len(new) > 40 else ""))
    # per month
    print("\n### Per month Σ $ (entry UTC day), Δ vs C0\n\n| month | " + " | ".join(f"{c} n · Σ" for c in allc) + " |\n|---|" + "---|" * len(allc))
    for m in range(1, 13):
        key = f"2026-{m:02d}"
        cells = []
        for c in allc:
            x = [r["pnl"] for r in rows[c] if r["day"].startswith(key)]
            d = sum(x) - sum(r["pnl"] for r in rows["c0"] if r["day"].startswith(key))
            cells.append(f"{len(x)} · {sum(x):+.0f}" + ("" if c == "c0" else f" ({d:+.0f})"))
        print(f"| {key} | " + " | ".join(cells) + " |")
    # the five owner examples
    print("\n### The five owner examples (entry GMT+4)\n")
    ex = {"USELESSUSDT": "USELESS 04.12 22:02 stop / 05.12 00:03", "ENAUSDT": "ENA 04.12 18:47", "AGTUSDT": "AGT 04.12 09:34", "BULLAUSDT": "BULLA 04.12 06:49"}
    for sym, nm in ex.items():
        for c in allc:
            xs = [r for r in rows[c] if r["sym"] == sym and r["day"] >= "2026-12-04"]
            print(f"- {nm} · {c}: " + ("; ".join(f"{dt.datetime.fromtimestamp(r['ent'] / 1000, tz).strftime('%d.%m %H:%M')} {r['kind']} {r['pnl']:+.2f} $" for r in xs) or "no trade"))
    print("\nTrial counter: ≈ 220 (phase 1/2 + critic) + ≈ 20 static phase-3 cells + 7 engine cells = ≈ 247 (found on this data).")


if __name__ == "__main__":
    main()
