#!/usr/bin/env python3
"""TK-944 (PS-1216 c): microscope of chosen candidates on the causal-rank cells — per base and year: three lines (stops / small / wins, n · $),
Σ, random percentile, dd, new P&L highs, longest days w/o a new high; per month base → variant; example trades.

  TK944_RANK=1 python3 micro.py <features.csv> <out.md> <cell> [<cell> …]      cell = e.g. cs_1|skip_bot10, vov_30|size_lo
"""
import collections
import datetime as dt
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cells as C  # noqa: E402

DAY = 86400000


def fm(x):
    return f"{x:+,.0f}".replace(",", " ").replace("-", "−")


def curve(t, p, t_end, t_start):
    """new-high flags per trade, longest days w/o a new high (year curve, closes), per-month max days under water."""
    o = np.argsort(t, kind="stable")
    eq = hi = 0.0
    flags = np.zeros(len(p), bool)
    highs = [t_start]
    for i in o:
        eq += p[i]
        if eq > hi + 1e-9:
            hi = eq
            flags[i] = True
            highs.append(t[i])
    highs = np.array(highs)
    gaps = np.diff(np.concatenate([highs, [t_end]]))
    longest = float(gaps.max()) / DAY
    under = {}
    months = sorted({dt.datetime.fromtimestamp(v / 1000, dt.timezone.utc).strftime("%Y-%m") for v in t})
    for m in months:
        y, mo = map(int, m.split("-"))
        ms = dt.datetime(y, mo, 1, tzinfo=dt.timezone.utc).timestamp() * 1000
        me = min(dt.datetime(y + (mo == 12), mo % 12 + 1, 1, tzinfo=dt.timezone.utc).timestamp() * 1000, t_end)
        # under water at time τ = τ − last high ≤ τ; max over [ms, me] is reached just before a new high or at me
        pts = [x for x in highs if ms < x <= me] + [me]
        best = 0.0
        for x in pts:
            prev = highs[highs < x]
            last = prev.max() if len(prev) else t_start
            best = max(best, x - last)
        under[m] = best / DAY
    return flags, longest, under


def dd(t, p):
    o = np.argsort(t, kind="stable")
    eq = np.concatenate([[0.0], np.cumsum(p[o])])
    return float(np.max(np.maximum.accumulate(eq) - eq))


def main():
    fp, outp = sys.argv[1], sys.argv[2]
    cells = sys.argv[3:]
    D = C.load(fp)
    L = []
    summary = []
    for cell in cells:
        col, kind = cell.split("|")
        j = C.COLS.index(col)
        L.append(f"\n### {cell}\n")
        for b in C.BASES:
            for y in C.YEARS:
                d = D[(b, y)]
                tr = d["tr"]
                x = d["X"][:, j]
                f = np.isfinite(x)
                t = np.array([e["ext"] for e in tr])
                t_start = int(dt.datetime(int(y), 1, 1, tzinfo=dt.timezone.utc).timestamp() * 1000)
                t_end = max(t)
                p0 = d["pnl"]
                rng = np.random.default_rng(944)
                if kind.startswith("skip"):
                    q = int(kind[-2:]) / 100
                    m = f & (x >= 1 - q) if "top" in kind else f & (x <= q)
                    s = np.where(m, 0.0, 1.0)
                    k = int(m.sum())
                    idx = np.argsort(rng.random((2000, len(p0))), axis=1)[:, :k]
                    nullV = -p0[idx].sum(1)
                    V = float(-p0[m].sum())
                else:
                    hi, lo = f & (x >= 2 / 3), f & (x <= 1 / 3)
                    s = np.ones(len(x))
                    if kind == "size_hi":
                        s[hi], s[lo] = 1.5, 0.5
                    else:
                        s[hi], s[lo] = 0.5, 1.5
                    s = s / s.mean()
                    m = s != 1
                    V = float(((s - 1) * p0).sum())
                    nullV = np.array([((rng.permutation(s) - 1) * p0).sum() for _ in range(2000)])
                    k = int((s > 1).sum())
                p1 = s * p0
                pct = float(np.mean(nullV < V))
                f0, l0, u0 = curve(t, p0, t_end, t_start)
                keep = s > 0
                f1, l1, u1 = curve(t[keep], p1[keep], t_end, t_start)
                st, sm, wn = d["stop"], d["small"], d["win"]
                line = dict(base=b, year=y, cell=cell, k=k, V=V, pct=pct,
                            st0=(int(st.sum()), p0[st].sum()), st1=(int((st & keep).sum()), p1[st].sum()),
                            sm0=(int(sm.sum()), p0[sm].sum()), sm1=(int((sm & keep).sum()), p1[sm].sum()),
                            w0=(int(wn.sum()), p0[wn].sum()), w1=(int((wn & keep).sum()), p1[wn].sum()),
                            dd0=dd(t, p0), dd1=dd(t, p1), nh0=int(f0.sum()), nh1=int(f1.sum()), lg0=l0, lg1=l1)
                summary.append(line)
                L.append(f"**{b} {y}** — {'skipped' if kind.startswith('skip') else 'resized (×1,5 n = ' + str(k) + ')'} {k if kind.startswith('skip') else ''}; "
                         f"ΔΣ {fm(V)} $ (random pct {pct:.2f}); stops {line['st0'][0]}·{fm(line['st0'][1])} → {line['st1'][0]}·{fm(line['st1'][1])}; "
                         f"small {line['sm0'][0]}·{fm(line['sm0'][1])} → {line['sm1'][0]}·{fm(line['sm1'][1])}; wins {line['w0'][0]}·{fm(line['w0'][1])} → "
                         f"{line['w1'][0]}·{fm(line['w1'][1])}; Σ {fm(p0.sum())} → {fm(p1.sum())}; dd {line['dd0']:.0f} → {line['dd1']:.0f} $; "
                         f"new highs {line['nh0']} → {line['nh1']}; longest w/o high {l0:.0f} → {l1:.0f} d\n")
                L.append("| month | stops | small | wins | new highs | max days under water | $ |\n|---|---|---|---|---|---|---|")
                mon = np.array([dt.datetime.fromtimestamp(v / 1000, dt.timezone.utc).strftime("%Y-%m") for v in t])
                for mo in sorted(set(mon)):
                    q_ = mon == mo
                    qk = q_ & keep
                    L.append(f"| {mo} | {int((q_ & st).sum())}→{int((qk & st).sum())} | {int((q_ & sm).sum())}→{int((qk & sm).sum())} | "
                             f"{int((q_ & wn).sum())}→{int((qk & wn).sum())} | {int(f0[q_].sum())}→{int(f1[q_[keep]].sum())} | "
                             f"{u0.get(mo, 0):.0f}→{u1.get(mo, 0):.0f} | {fm(p0[q_].sum())}→{fm(p1[q_].sum())} |")
                # examples: largest |Δ| trades
                dlt = p1 - p0
                ex = np.argsort(-np.abs(dlt))[:5]
                L.append("\nExamples (largest change): " + "; ".join(
                    f"{tr[i]['sym'][:-4]} {dt.datetime.fromtimestamp(tr[i]['sig'] / 1000, dt.timezone.utc).strftime('%d.%m.%y %H:%M')} UTC {tr[i]['kind']} "
                    f"{fm(p0[i])} → {fm(p1[i])} (measure {d['X'][i, j]:.2f})" for i in ex) + "\n")
    with open(outp, "w", encoding="utf-8") as fo:
        fo.write("| cell | base | year | n | ΔΣ $ | random pct | stops n·$ base → var | small n·$ | wins n·$ | dd $ | new highs | longest d |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n")
        for s_ in summary:
            fo.write(f"| {s_['cell']} | {s_['base']} | {s_['year']} | {s_['k']} | {fm(s_['V'])} | {s_['pct']:.2f} | {s_['st0'][0]}·{fm(s_['st0'][1])} → "
                     f"{s_['st1'][0]}·{fm(s_['st1'][1])} | {s_['sm0'][0]}·{fm(s_['sm0'][1])} → {s_['sm1'][0]}·{fm(s_['sm1'][1])} | {s_['w0'][0]}·{fm(s_['w0'][1])} → "
                     f"{s_['w1'][0]}·{fm(s_['w1'][1])} | {s_['dd0']:.0f} → {s_['dd1']:.0f} | {s_['nh0']} → {s_['nh1']} | {s_['lg0']:.0f} → {s_['lg1']:.0f} |\n")
        fo.write("\n".join(L))


if __name__ == "__main__":
    main()
