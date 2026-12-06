#!/usr/bin/env python3
"""TK-911 cross-table (coordinator 06.12, descriptive): SP12 perp-heavy third (24 h, PS-1188 cuts) × OI up 24 h (TK-894 O3 d24h ≥ 0) × the trade breaks
the previous UTC day's futures low itself (H18: |PDL / L − 1| ≤ 0,2 %, the TK-908 SAME band) — overlap counts, Σ $, stops; МПП beyond the last take.

  python3 cross.py <tickf.csv> <out.md> [months-done YYYY-MM]

OI: /data/tk904/run/oi.csv (2025), /data/tk903/oi/oi-all.csv (2026), keyed (sym, abs sig_ms). PDL from the trade window's futures minute cache.
"""
import collections
import csv
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tk908"))
import bars42 as B  # noqa: E402
import nested as N  # noqa: E402

CUT_T1 = 0.191973  # PS-1188 24 h tercile cut 1 (K0N 01–06.2025)
NEAR = 0.002


def main(inp, out, done=None):
    oi = {}
    for p in ("/data/tk904/run/oi.csv", "/data/tk903/oi/oi-all.csv"):
        for r in csv.DictReader(open(p)):
            oi[(r["sym"], int(r["sig_ms"]))] = float(r["d24h"]) if r["d24h"] not in ("", "nan") else float("nan")
    cache = {w: c for _, w, _, _, _, _, c in N.windows()}
    memo = {}
    rows = list(csv.DictReader(open(inp)))
    for r in rows:
        w, t, L = r["w"], int(r["sig_min"]), int(r["lvl_px"])
        k = (w, r["sym"])
        if k not in memo:
            memo[k] = B.load_full(f"{cache[w]}/{r['sym']}.b42")[1][2]
        lo = memo[k]
        d0 = (t // 1440) * 1440  # window grid starts at a UTC midnight
        prev = lo[max(d0 - 1440, 0):d0]
        prev = prev[prev > 0]
        r["h18"] = int(len(prev) > 0 and abs(prev.min() / L - 1) <= NEAR)
        v = oi.get((r["sym"], int(r["sig_abs"])), float("nan"))
        r["oiup"] = "" if v != v else int(v >= 0)
        s = r.get("sp12_24h", "")
        r["ph"] = "" if s == "" else int(float(s) < CUT_T1)
        r["pnl"] = float(r["pnl"])
        r["m4"] = float(r["mfe4"]) / float(r["natr"])
    o = []
    p = o.append
    p("# TK-911 cross-table: perp-heavy (SP12 24 h T1) × OI up 24 h × breaks previous-day low (H18) — descriptive, найдено на этих данных\n")
    p("H18 sanity (all trades, full years): " + "; ".join(f"{c} {y} {sum(r['h18'] for r in rows if r['cell'] == c and r['year'] == y)} of "
                                                       f"{sum(1 for r in rows if r['cell'] == c and r['year'] == y)}" for c in N.CELLS for y in ("2025", "2026")) + "\n")
    if done:
        rows = [r for r in rows if r["day"][:7] <= done]
        p(f"**Partial: entry months ≤ {done}.** Universe = trades with the 24 h ratio defined (spot pair listed, spot bars) and OI defined.\n")
    for c in N.CELLS:
        for y in ("2025", "2026"):
            xs = [r for r in rows if r["cell"] == c and r["year"] == y and r["ph"] != "" and r["oiup"] != ""]
            if not xs:
                continue
            p(f"## {c} {y} — {len(xs)} trades\n")
            p("| perp-heavy | OI up | breaks PDL | n | Σ $ | mean $ | stops | winrate |")
            p("|---|---|---|---|---|---|---|---|")
            g = collections.defaultdict(list)
            for r in xs:
                g[(r["ph"], r["oiup"], r["h18"])].append(r)
            for key in sorted(g, reverse=True):
                z = g[key]
                s = sum(r["pnl"] for r in z)
                p(f"| {'yes' if key[0] else 'no'} | {'yes' if key[1] else 'no'} | {'yes' if key[2] else 'no'} | {len(z)} | {N.fm(s)} | {N.fm(s / len(z), 2)} | "
                  f"{sum(r['kind'] == 'stop' for r in z)} | {N.pct(sum(r['pnl'] > 0 for r in z), len(z))} |")
            p("\n| marginal | n yes · Σ · mean · stops | n no · Σ · mean · stops |")
            p("|---|---|---|")
            for nm in ("ph", "oiup", "h18"):
                a = [r for r in xs if r[nm] == 1]
                b = [r for r in xs if r[nm] == 0]
                f = lambda z: f"{len(z)} · {N.fm(sum(r['pnl'] for r in z))} · {N.fm(np.mean([r['pnl'] for r in z]), 2) if z else '–'} · {sum(r['kind'] == 'stop' for r in z)}"  # noqa: E731
                p(f"| {nm} | {f(a)} | {f(b)} |")
            ph = [r for r in xs if r["ph"] == 1]
            ou = [r for r in xs if r["oiup"] == 1]
            both = [r for r in ph if r["oiup"] == 1]
            p(f"\nOverlap perp-heavy ∩ OI up: {len(both)} of {len(ph)} perp-heavy / {len(ou)} OI-up (independent expectation {len(ph) * len(ou) / len(xs):.1f}).\n")
            p("МПП beyond the last take (5 NATR), MFE_4h cut at the 2,5 % stop:\n")
            p("| group | n | mean MFE_4h NATR | ≥ 5 | ≥ 7 | ≥ 10 | mean beyond 5 NATR |")
            p("|---|---|---|---|---|---|---|")
            for nm, z in (("perp-heavy", ph), ("rest", [r for r in xs if r["ph"] == 0])):
                m = np.array([r["m4"] for r in z])
                if len(m):
                    p(f"| {nm} | {len(m)} | {m.mean():.2f} | {N.pct((m >= 5).sum(), len(m))} | {N.pct((m >= 7).sum(), len(m))} | {N.pct((m >= 10).sum(), len(m))} | "
                      f"{np.mean(np.maximum(m - 5, 0)):.2f} |".replace(".", ","))
            p("")
    open(out, "w", encoding="utf-8").write("\n".join(o) + "\n")
    print("ok", out)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
