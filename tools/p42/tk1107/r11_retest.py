#!/usr/bin/env python3
"""TK-1107 R11: the retest family (extra entries on the broken level: re-sell loops B1-B6; the window from the dip D03) read from the STORED TK-1042 tables.

  r11_retest.py <TK-1042 data dir> <out.md>        stdlib only

Sources: `monthly-robust-l1.md` (per cell and month: P&L %, Δ vs base, n, stops n, small minuses n; L1 = stop 2.5 %, 16 buckets 01.08.2025-13.11.2026) and `tables-s2.md` §1 (vessels by year) and §5
(re-entries, E per fill, stop-first n).  No engine run, no cell trade file read.  Wins = n - stops - small minuses (a small win is a win here: the stored table does not split them).
"""
import re
import sys

CELLS = ["d03_l1", "b1_l1", "b5_l1", "b3_l1", "b2_l1", "b6_l1"]
NAMES = {"d03_l1": "D03 window from the dip (rw 15, rwd 0.3), not an extra entry", "b1_l1": "B1 re-sell, maker L × 0.997, stop L × 1.005", "b2_l1": "B2 re-sell, stop L + 1 NATR",
         "b3_l1": "B3 re-sell, limit at the level, stop L × 1.005", "b5_l1": "B5 re-sell (fewer fills)", "b6_l1": "B6 re-sell, stop L × 1.01"}
MONTHS_N = {"2025": 5, "2026": 11}


def monthly(path):
    txt = open(path, encoding="utf-8").read()
    out = {}
    for m in re.finditer(r"^## (?:`(\w+)`|base L1 \(`x_e25_cn`\)|A8 L1)[^\n]*by month[^\n]*\n\n\|[^\n]*\n\|[^\n]*\n((?:\|[^\n]*\n)+)", txt, re.M):
        name = m.group(1) or ("x_e25_cn" if "base L1" in m.group(0) else "a8_l1")
        rows = {}
        for ln in m.group(2).strip().split("\n"):
            c = [x.strip() for x in ln.strip("|").split("|")]
            rows[c[0]] = dict(pnl=float(c[1].replace("+", "")), dlt=None if c[2] == "—" else float(c[2].replace("+", "")), n=int(c[4]), stops=int(c[5]), small=int(c[6]))
        out[name] = rows
    return out


def vessels(path):
    res = {}
    for ln in open(path, encoding="utf-8"):
        if ln.startswith("| ") and "|" in ln:
            c = [x.strip() for x in ln.strip().strip("|").split("|")]
            if len(c) >= 16 and re.match(r"^[a-z0-9_]+$", c[0]) and ";" in c[12]:
                res[c[0]] = dict(long=c[12], smallwin=c[13], smallmin=c[14], stops=c[15], delta=c[4], d25=c[5], d26=c[6])
    return res


def reentries(path):
    res = {}
    txt = open(path, encoding="utf-8").read()
    sec = txt[txt.index("## 5. Re-sell cells B"):]
    for ln in sec.split("\n"):
        c = [x.strip() for x in ln.strip().strip("|").split("|")]
        if len(c) >= 12 and re.match(r"^b\d", c[0]) and c[1] in ("2025", "2026"):
            res.setdefault(c[0], {})[c[1]] = dict(pool=c[2], b_a8=c[3], n=c[6], e_fill=c[7], stop_first=c[8])
    return res


def main(d, out):
    M = monthly(f"{d}/monthly-robust-l1.md")
    V = vessels(f"{d}/tables-s2.md")
    R = reentries(f"{d}/tables-s2.md")
    base = M["x_e25_cn"]
    L = []
    P = L.append
    P("# TK-1107 R11 — more entries on the same level: the retest family, read from the stored TK-1042 tables (no engine run)\n")
    P("Seen data (16 buckets 01.08.2025–13.11.2026, line L1: stop 2.5 %, engine ladder + trail), stored by TK-1042; nothing re-run here, nothing pre-registered: a direction. % of the deposit (500 $, no leverage). "
      "The re-sell loops are the extra-entry form of the row (B1–B6); D03 is the window from the dip inside the exit (it adds no entry; it is the stored near-neighbour the plan points to). "
      "Wins = n − stops − small minuses. The 27 unseen days 14.11–10.12 were not read by TK-1042: «не посчитано» (an engine batch, wave 1C's). The fixed family's trade-level rows (which re-entry won) sit in the cells' trade files on srv and were not read: a never-errs bound (take only the winning re-entries) is «не посчитано».\n")
    P("## 1. What the cells did by year: vessels with counts (stored `tables-s2.md` §1; 2025 ; 2026; each «n / pp a month»), and the Δ against the control\n")
    P("| cell | what | Δ pooled [90 %] | Δ 2025 | Δ 2026 | long wins | small wins | small minuses | stops |")
    P("|---|---|---|---|---|---|---|---|---|")
    for c in CELLS:
        v = V.get(c)
        if v:
            P(f"| {c} | {NAMES[c]} | {v['delta']} | {v['d25']} | {v['d26']} | {v['long']} | {v['smallwin']} | {v['smallmin']} | {v['stops']} |")
    P("\n## 2. Re-entries (the extra fills of the re-sell cells; `tables-s2.md` §5, R-pool = setups whose control exit is a return exit)\n")
    P("| cell | year | R-pool setups | B − A8 pp a month [90 %] | re-entries (fills) n | E per fill pp | stop-first n |")
    P("|---|---|---|---|---|---|---|")
    for c in ("b1_l1", "b2_l1", "b3_l1", "b5_l1", "b6_l1"):
        for y in ("2025", "2026"):
            r = R.get(c, {}).get(y)
            if r:
                P(f"| {c} | {y} | {r['pool']} | {r['b_a8']} | {r['n']} | {r['e_fill']} | {r['stop_first']} |")
    for c in ("b1_l1", "b5_l1", "d03_l1"):
        cell = M[c]
        P(f"\n## 3. {c} — {NAMES[c]}: month by month against the base `x_e25_cn` (entry month)\n")
        P("| month | base n (stops · small · wins) | cell n (stops · small · wins) | extra entries n | stops added | small minuses added | wins added | cell P&L % | base P&L % | Δ pp |")
        P("|---|---|---|---|---|---|---|---|---|---|")
        tot = {"2025": [0, 0, 0, 0, 0.0, 0.0], "2026": [0, 0, 0, 0, 0.0, 0.0]}
        for mo in base:
            b, x = base[mo], cell[mo]
            bw, xw = b["n"] - b["stops"] - b["small"], x["n"] - x["stops"] - x["small"]
            y = mo[:4]
            P(f"| {mo} | {b['n']} ({b['stops']}·{b['small']}·{bw}) | {x['n']} ({x['stops']}·{x['small']}·{xw}) | {x['n'] - b['n']:+d} | {x['stops'] - b['stops']:+d} | {x['small'] - b['small']:+d} | {xw - bw:+d} | {x['pnl']:+.1f} | {b['pnl']:+.1f} | {x['pnl'] - b['pnl']:+.2f} |")
            t = tot[y]
            t[0] += x["n"] - b["n"]
            t[1] += x["stops"] - b["stops"]
            t[2] += x["small"] - b["small"]
            t[3] += xw - bw
            t[4] += x["pnl"] - b["pnl"]
            t[5] += b["pnl"]
        for y, t in tot.items():
            P(f"| **{y}** (Σ of {MONTHS_N[y]} months) | | | {t[0]:+d} | {t[1]:+d} | {t[2]:+d} | {t[3]:+d} | | | Σ {t[4]:+.1f} → {t[4] / MONTHS_N[y]:+.2f} pp a month of the year |")
        s16 = tot["2025"][4] + tot["2026"][4]
        P(f"\n16 buckets: Σ Δ {s16:+.1f} % → {s16 / 16:+.2f} pp a month (÷ 16, the plan's unit; the stored TK-1042 line reads the same cell as {V.get(c, {}).get('delta', 'n/a')}). "
          f"Months with Δ > 0: {sum(1 for mo in base if cell[mo]['pnl'] - base[mo]['pnl'] > 0)} of 16; worst month Δ {min(cell[mo]['pnl'] - base[mo]['pnl'] for mo in base):+.2f} pp.")
    for c in ("b2_l1", "b6_l1", "b3_l1"):
        cell = M[c]
        s = {"2025": 0.0, "2026": 0.0}
        pos = 0
        for mo in base:
            dv = cell[mo]["pnl"] - base[mo]["pnl"]
            s[mo[:4]] += dv
            pos += dv > 0
        P(f"\n{c} ({NAMES[c]}): Σ Δ 2025 {s['2025']:+.1f} % (÷ 5 = {s['2025'] / 5:+.2f}), 2026 {s['2026']:+.1f} % (÷ 11 = {s['2026'] / 11:+.2f}); 16 buckets {(s['2025'] + s['2026']) / 16:+.2f} pp a month; months with Δ > 0: {pos} of 16; extra entries n: "
          f"{sum(cell[mo]['n'] - base[mo]['n'] for mo in base):+d} (stops {sum(cell[mo]['stops'] - base[mo]['stops'] for mo in base):+d}).")
    open(out, "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main(*sys.argv[1:3])
