"""TK-873: evaluation of the engine batch (cells of variants.txt) by the rule written in the prereg (Chronicle PS-1163).

  python3 eval.py [batch_root] > report.md

Money: engine net x 5 (lev 5; % of the 500 $ margin = $ / 5). Daily P&L by UTC exit day of the trade, owned entry days of each window (= tk856_build.WIN),
every calendar day of the period incl. zeros. Halves: A1 = m01-m06 (01.01-30.06), A2 = wa wb wc n1 (01.07-24.11); the forward window F (25.11-D) is an observation.
Decision rule per cell: (a) paired-by-day dSum > 0 in A1 AND A2; (b) max drawdown $ <= 1.2 x base in A1, in A2 and over the archive period.
"""
import csv
import datetime as dt
import math
import os
import sys
from collections import defaultdict

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
try:
    import lib  # tools/p42/lib.py: drawdown_kpi
except ImportError:  # pragma: no cover
    lib = None

ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/tk873/batch"
LEV, MARGIN = 5.0, 500.0
WIN = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24")]
FWD = ("fwd", "2026-11-05", "2026-11-25", "2026-12-03")
A1 = ["m01", "m02", "m03", "m04", "m05", "m06"]
A2 = ["wa", "wb", "wc", "n1"]
HALF_RANGE = {"A1": ("2026-01-01", "2026-06-30"), "A2": ("2026-07-01", "2026-11-24"), "HIST": ("2026-01-01", "2026-11-24"), "ARCH": ("2026-01-01", "2026-12-03")}
FAM = {"BE": ["bm0", "bm2", "bm3"]}
BASE = "b25"


def day_ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).date().isoformat()


def load_cell(cell):
    """rows of the cell: owned entry days of all windows; field w = window id."""
    rows = []
    for w, t0, lo, hi in WIN + [FWD]:
        d = os.path.join(ROOT, "fwd/w-" + FWD[3] if w == "fwd" else "hist/" + w, cell)
        f = os.path.join(d, "short-trades.csv")
        if not os.path.exists(f):
            return None
        base = day_ms(t0)
        for r in csv.DictReader(open(f)):
            ent, ext = base + int(r["entry_ms"]), base + int(r["exit_ms"])
            if not (lo <= day_of(ent) <= hi):
                continue
            rows.append(dict(w=w, sym=r["sym"], sig=int(r["sig_ms"]) + base, ent=ent, ext=ext, edate=day_of(ent), xdate=day_of(ext), kind=r["kind"],
                             takes=int(r["takes"]), net=float(r["net"]) * LEV, key=(w, r["sym"], r["sig_ms"])))
        rj = os.path.join(d, "short-entryrej.csv")
        cell_rej[(cell, w)] = defaultdict(int)
        for r in csv.DictReader(open(rj)):
            cell_rej[(cell, w)][r["why"]] += 1
    return rows


cell_rej = {}


def series(rows, lo, hi):
    """daily P&L list over lo..max(hi, last exit day)."""
    d0 = dt.date.fromisoformat(lo)
    last = max([dt.date.fromisoformat(r["xdate"]) for r in rows] + [dt.date.fromisoformat(hi)])
    n = (last - d0).days + 1
    x = np.zeros(n)
    for r in rows:
        x[(dt.date.fromisoformat(r["xdate"]) - d0).days] += r["net"]
    return x


def dd_kpi(x):
    if lib is not None:
        k = lib.drawdown_kpi(x)
    else:
        cum, peak, since, under, longest = np.cumsum(x), -1e18, 0, [], 0
        for v in cum:
            if v > peak:
                peak, since = v, 0
            else:
                since += 1
            under.append(since)
            longest = max(longest, since)
        k = dict(longest=longest, p90=float(np.percentile(under, 90)), tail=under[-1])
    cum, peak, under, since = np.cumsum(x), -1e18, [], 0
    for v in cum:
        if v > peak:
            peak, since = v, 0
        else:
            since += 1
        under.append(since)
    k["mean"] = float(np.mean(under))
    eq = np.concatenate([[0.0], np.cumsum(x)])
    k["dd"] = float(np.max(np.maximum.accumulate(eq) - eq))
    return k


def sharpe(x):
    s = float(np.std(x, ddof=1))
    return float(np.mean(x) / s * math.sqrt(365)) if s > 0 else 0.0


def pick(rows, wins):
    return [r for r in rows if r["w"] in wins]


def stats(rows, rng):
    x = series(rows, *rng)
    k = dd_kpi(x)
    net = [r["net"] for r in rows]
    st = [r["net"] for r in rows if r["kind"] == "stop"]
    wn = [r["net"] for r in rows if r["kind"] != "stop" and r["net"] > 0]
    ls = [r["net"] for r in rows if r["kind"] != "stop" and r["net"] <= 0]
    kinds = defaultdict(int)
    for r in rows:
        kinds[r["kind"]] += 1
    best = max(net) if net else 0.0
    return dict(n=len(rows), sum=sum(net), pct=sum(net) / MARGIN * 100, sharpe=sharpe(x), dd=k["dd"], ddp=k["dd"] / MARGIN * 100, longest=k["longest"], mean=k["mean"],
                tail=k["tail"], p90=k["p90"], stops=(len(st), sum(st), sum(st) / len(st) if st else 0), wins=(len(wn), sum(wn) / len(wn) if wn else 0),
                losses=(len(ls), sum(ls) / len(ls) if ls else 0), kinds=dict(kinds), be=(sum(1 for r in rows if r['kind'] == 'be'), sum(r['net'] for r in rows if r['kind'] == 'be')), wo_best=sum(net) - best, best=best, x=x)


def paired(rows, base, rng):
    xa, xb = series(rows, *rng), series(base, *rng)
    n = max(len(xa), len(xb))
    xa, xb = np.pad(xa, (0, n - len(xa))), np.pad(xb, (0, n - len(xb)))
    d = xa - xb
    return float(d.sum()), int((d > 1e-9).sum()), int((d < -1e-9).sum()), (float(d.mean() / (d.std(ddof=1) / math.sqrt(n))) if d.std(ddof=1) > 0 else 0.0)


def month_tab(rows):
    m = defaultdict(float)
    for r in rows:
        m[r["edate"][:7]] += r["net"]
    return m


def f(v, d=1, sign=False):
    return (f"{v:+.{d}f}" if sign else f"{v:.{d}f}")


def main():
    cells = [BASE] + [c for fam in FAM.values() for c in fam]
    data = {c: load_cell(c) for c in cells}
    for c in cells:
        if data[c] is None:
            sys.exit("missing cell " + c)
    p1 = {c: load_cell(c + "p1") for c in cells}
    base = data[BASE]
    out = []
    P = out.append
    # ---------- gate
    arch = lambda rows: [r for r in rows if r["w"] != "fwd"] + [r for r in rows if r["w"] == "fwd"]
    sb = stats(base, HALF_RANGE["ARCH"])
    P("## Gate\n")
    P(f"Cell b25: byte-equal to /data/tk861/b25 in 11 / 11 windows (run.sh). Base archive trades {sb['n']} (hist {len(pick(base, A1 + A2))} + forward {len(pick(base, ['fwd']))}), Σ engine×5 = {sb['sum']:+.2f} $; "
      f"page Σ +762.88 $ = this + the 5 live trades ({762.88 - sb['sum']:+.2f} $ live).\n")
    # ---------- headline table
    P("## Cells vs base (lev 5; 431 archive trades = hist 422 + forward 9; period 01.01–03.12)\n")
    P("| cell | n | Σ $ | % margin | Sharpe | max dd $ | dd % | re-high longest / mean / tail d | stops n · Σ · avg | wins n · avg | losses n · avg | Σ w/o best | best | p=1 Σ $ | p=1 dd $ |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    S = {}
    for c in cells:
        s = stats(data[c], HALF_RANGE["ARCH"])
        S[c] = s
        q = stats(p1[c], HALF_RANGE["ARCH"]) if p1[c] else None
        P(f"| {c} | {s['n']} | {s['sum']:+.1f} | {s['pct']:+.1f} | {s['sharpe']:.2f} | {s['dd']:.1f} | {s['ddp']:.1f} | {s['longest']} / {s['mean']:.1f} / {s['tail']} | "
          f"{s['stops'][0]} · {s['stops'][1]:+.1f} · {s['stops'][2]:+.1f} | {s['wins'][0]} · {s['wins'][1]:+.2f} | {s['losses'][0]} · {s['losses'][1]:+.2f} | {s['wo_best']:+.1f} | {s['best']:+.1f} | "
          f"{q['sum']:+.1f} | {q['dd']:.1f} |" if q else f"| {c} | {s['n']} | {s['sum']:+.1f} | {s['pct']:+.1f} | {s['sharpe']:.2f} | {s['dd']:.1f} | {s['ddp']:.1f} | {s['longest']} / {s['mean']:.1f} / {s['tail']} | - | - | - | - | - | - | - |")
    P("")
    # ---------- halves
    P("## Halves (A1 = m01–m06 01.01–30.06, A2 = wa wb wc n1 01.07–24.11): Σ, paired-by-day ΔΣ vs base, days better / worse, t, longest re-high, max dd\n")
    P("| cell | A1 Σ | A1 Δ | A1 d+/d− | A1 t | A1 re-high | A1 dd | A2 Σ | A2 Δ | A2 d+/d− | A2 t | A2 re-high | A2 dd |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    H = {}
    for c in cells:
        row = [c]
        for hn, wins in (("A1", A1), ("A2", A2)):
            rs, bs = pick(data[c], wins), pick(base, wins)
            s = stats(rs, HALF_RANGE[hn])
            d = paired(rs, bs, HALF_RANGE[hn]) if c != BASE else (0.0, 0, 0, 0.0)
            H[(c, hn)] = (s, d)
            row += [f"{s['sum']:+.1f}", f"{d[0]:+.1f}", f"{d[1]}/{d[2]}", f"{d[3]:+.2f}", str(s["longest"]), f"{s['dd']:.1f}"]
        P("| " + " | ".join(row) + " |")
    P("")
    # ---------- rule
    P("## Outcome rule (prereg PS-1163)\n")
    P("| cell | (a) ΔΣ A1 > 0 | (a) ΔΣ A2 > 0 | (b) dd ≤ 1.2×base A1 | A2 | archive | all |")
    P("|---|---|---|---|---|---|---|")
    verdict = {}
    for fam, cs in FAM.items():
        for c in cs:
            a1, a2 = H[(c, "A1")][1][0] > 0, H[(c, "A2")][1][0] > 0
            b1 = H[(c, "A1")][0]["dd"] <= 1.2 * H[(BASE, "A1")][0]["dd"]
            b2 = H[(c, "A2")][0]["dd"] <= 1.2 * H[(BASE, "A2")][0]["dd"]
            b3 = S[c]["dd"] <= 1.2 * S[BASE]["dd"]
            ok = a1 and a2 and b1 and b2 and b3
            verdict[c] = ok
            P(f"| {c} | {a1} ({H[(c, 'A1')][1][0]:+.1f}) | {a2} ({H[(c, 'A2')][1][0]:+.1f}) | {b1} ({H[(c, 'A1')][0]['dd']:.0f} vs {H[(BASE, 'A1')][0]['dd']:.0f}) | "
              f"{b2} ({H[(c, 'A2')][0]['dd']:.0f} vs {H[(BASE, 'A2')][0]['dd']:.0f}) | {b3} ({S[c]['dd']:.0f} vs {S[BASE]['dd']:.0f}) | {ok} |")
    P("")
    P("Verdict: " + "; ".join(f"{c} {'ACCEPTED (candidate for the forward line)' if v else 'no'}" for c, v in verdict.items()))
    P("")
    P("## Breakeven exits (trade kind `be`), stops, forward observation F\n")
    P("| cell | be exits n · Σ $ | stops n · Σ $ | F Σ $ (9 trades) | F Δ vs base |")
    P("|---|---|---|---|---|")
    fb = sum(r["net"] for r in pick(base, ["fwd"]))
    for c in cells:
        fw = sum(r["net"] for r in pick(data[c], ["fwd"]))
        P(f"| {c} | {S[c]['be'][0]} · {S[c]['be'][1]:+.1f} | {S[c]['stops'][0]} · {S[c]['stops'][1]:+.1f} | {fw:+.1f} | {fw - fb:+.1f} |")
    P("")
    # ---------- kinds (trade level) and portfolio
    P("## Trade-level exit kinds, portfolio effect (rejected signals: engine entryrej) and forward observation\n")
    P("| cell | kinds (stop / rt / trail / tx / be / other) | rejected signals by reason (hist, vs base) | forward 9 trades Σ | forward Σ vs base |")
    P("|---|---|---|---|---|")
    rej_base = defaultdict(int)
    for w, *_ in WIN:
        for k, v in cell_rej[(BASE, w)].items():
            rej_base[k] += v
    fb = sum(r["net"] for r in pick(base, ["fwd"]))
    for c in cells:
        k = S[c]["kinds"]
        oth = sum(v for kk, v in k.items() if kk not in ("stop", "rt", "trail", "tx", "be"))
        rj = defaultdict(int)
        for w, *_ in WIN:
            for kk, v in cell_rej[(c, w)].items():
                rj[kk] += v
        keys = sorted(set(rj) | set(rej_base))
        fw = sum(r["net"] for r in pick(data[c], ["fwd"]))
        P(f"| {c} | {k.get('stop', 0)} / {k.get('rt', 0)} / {k.get('trail', 0)} / {k.get('tx', 0)} / {k.get('be', 0)} / {oth} | " + ", ".join(f"{kk} {rj[kk]} ({rj[kk] - rej_base[kk]:+d})" for kk in keys) + f" | {fw:+.1f} | {fw - fb:+.1f} |")
    P("")
    # ---------- per month vs base
    P("## Per month (entry month, Σ $ lev 5) vs base; months better / worse\n")
    months = sorted(month_tab(base))
    mt = {c: month_tab(data[c]) for c in cells}
    P("| month | base | " + " | ".join(cells[1:]) + " |")
    P("|---|---|" + "---|" * len(cells[1:]))
    for m in months:
        P(f"| {m} | {mt[BASE].get(m, 0):+.1f} | " + " | ".join(f"{mt[c].get(m, 0):+.1f} ({mt[c].get(m, 0) - mt[BASE].get(m, 0):+.0f})" for c in cells[1:]) + " |")
    P("| better / worse | | " + " | ".join(f"{sum(1 for m in months if mt[c].get(m, 0) > mt[BASE].get(m, 0) + 1e-9)} / {sum(1 for m in months if mt[c].get(m, 0) < mt[BASE].get(m, 0) - 1e-9)}" for c in cells[1:]) + " |")
    P("")
    P("Trial counter: 7 static rule sets + 3 engine cells = 10; all «найдено на этих данных».")
    print("\n".join(out))


if __name__ == "__main__":
    main()
