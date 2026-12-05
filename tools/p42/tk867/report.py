#!/usr/bin/env python3
"""TK-867: report of the pre-registered cells C0–C4 (Chronicle PS-1162) — lev 5 money, A1 / A2 rule, what the run must show, per coin and per trade lists.

  python3 report.py /data/tk867/cells > report.md            (srv; venv python with numpy; imports cells_report.py / t60_report.py of TK-863 from the same directory)

Cells: C0 base, C1 q1, C2 q2, C3 q3, C4 q4 (`ftab.py`), engine runs hist/<w>/<cell>, fwd/<cell>. Halves: A1 = m01–m06 (entry days 01.01–30.06), A2 = wa wb wc n1 (01.07–24.11), F = 25.11–04.12 (observation only).
Rule per cell in BOTH A1 and A2: (a) paired-by-day ΔΣ > 0, (b) Holm (4 cells, α 0.05, per half) one-sided block bootstrap of H0 «ΔΣ ≤ −20 $» rejected (circular blocks ⌈n^{1/3}⌉ days, 10 000, seed 867),
(c) longest re-high ≤ C0 + 3 d, (d) max drawdown ≤ C0 (1e-6 $ tolerance). N1 = C1 passes and (C2 or C3 passes); only C1 → «не ясно». BTC kept only if ΔΣ(C4) ≥ ΔΣ(C1) in A1 and A2.
"""
import csv
import datetime as dt
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
ARGV = sys.argv[:]
import cells_report as C  # noqa: E402  (TK-863; reads ROOT from argv[1])

T = C.T
P1 = os.environ.get("P1") == "1"  # reference run with one position at a time (Chronicle n. 44): cells d0..d4 = the same cells with p=1 (descriptive, outside the rule); gate cell c0 is the p = 3 base
PF = "d" if P1 else "c"
CELLS = [f"{PF}{i}" for i in range(5)]
B = CELLS[0]
_N = ["base", "NATR30 ≤ 3 & coin_n > −0,417", "NATR30 ≤ 2,5 & coin_n > −0,2", "NATR30 ≤ 3 & coin_n > −0,8", "NATR30 ≤ 3 & res_n > −0,417 (BTC)"]
NAMES = {f"{PF}{i}": (f"{'D' if P1 else 'C'}{i} " + ("p=1 " if P1 else "") + _N[i]) for i in range(5)}
FLAG = {f"{PF}{i}": f"q{i}" for i in range(1, 5)}
CRIT_STATIC = {f"{PF}1": (72, -204.3, -55.2), f"{PF}2": (33, -218.9, -26.7), f"{PF}3": (116, -168.0, -48.5), f"{PF}4": (89, -143.3, -29.0)}
ROOT = C.ROOT
HALF, EPS, DAY = C.HALF, C.EPS, C.DAY
SEED = 867
TZ = dt.timezone(dt.timedelta(hours=4))


def when(ms):
    return dt.datetime.fromtimestamp(ms / 1000, TZ).strftime("%d.%m %H:%M")


def row(r):
    return f"{r['sym'][:-4]} {when(r['ent'])} {r['half']} {r['kind']} {r['pnl']:+.1f}"


def main():
    rows = {c: C.load_cell(c) for c in CELLS + (["c0"] if P1 else [])}
    ft = C.ftab_rows()
    idx = json.load(open(T.IDX))
    cc = {k: i for i, k in enumerate(idx["cols"])}
    page = {(t[cc["sym"]], t[cc["entry_ms"]]): t[cc["pnl"]] * T.SCALE for t in idx["trades"]}
    mine = {(r["sym"], r["ent"]): r["pnl"] for r in rows["c0" if P1 else B]}
    miss, extra = [k for k in page if k not in mine], [k for k in mine if k not in page]
    md = max((abs(mine[k] - page[k]) for k in page if k in mine), default=0)
    print(f"Gate C0 vs page «База 2,5 % · плечо 5»: page {len(page)} trades, C0 {len(mine)}, missing {len(miss)}, extra {len(extra)}, max |Δ$| {md:.2e}, Σ page {sum(page.values()):+.3f}, Σ C0 {sum(mine.values()):+.3f}\n")
    print("Filter statistics [candidates, dropped, no_key, no_value] (no_key must be 0; no_value = candidates without a defined feature, they pass):")
    for c in CELLS[1:]:
        print(f"- {c}: {C.meta_filter(c)}")
    print()
    for h, (s, e) in HALF.items():
        print(f"\n### {h} ({s} … {e})\n")
        for c in CELLS:
            print(f"- **{NAMES[c]}**: " + C.fmt(C.stats([r for r in rows[c] if h == "ALL" or r["half"] == h], s, e)))
    # acceptance
    ps = {}
    for h in ("A1", "A2"):
        s, e = HALF[h]
        d0 = C.daily([r for r in rows[B] if r["half"] == h], s, e)
        ps[h] = {c: C.boot_p(C.daily([r for r in rows[c] if r["half"] == h], s, e) - d0, seed=SEED) for c in CELLS[1:]}
    hol = {h: C.holm({c: p for c, (p, _) in ps[h].items()}) for h in ps}
    st = {(c, h): C.stats([r for r in rows[c] if r["half"] == h], *HALF[h]) for c in CELLS for h in ("A1", "A2")}
    print("\n### Acceptance (Chronicle PS-1162)\n\n| cell | half | (a) ΔΣ $ | (b) boot p (block) / Holm | (c) re-high max d (C0 +3) | (d) max dd $ (C0) | pass |\n|---|---|---|---|---|---|---|")
    acc, dsum = {}, {}
    for c in CELLS[1:]:
        res = []
        for h in ("A1", "A2"):
            s0, sc = st[(B, h)], st[(c, h)]
            a = sc["tot"] - s0["tot"]
            dsum[(c, h)] = a
            okb = hol[h][c]
            okc = sc["gmax"] <= s0["gmax"] + 3 + EPS
            okd = sc["dd"] <= s0["dd"] + EPS
            ok = a > 0 and okb and okc and okd
            res.append(ok)
            print(f"| {NAMES[c]} | {h} | {a:+.1f} | p {ps[h][c][0]:.4f} (block {ps[h][c][1]}) / {'ok' if okb else 'no'} | {sc['gmax']:.0f} ({s0['gmax']:.0f}) {'ok' if okc else 'no'} | "
                  f"{sc['dd']:.3f} ({s0['dd']:.3f}) {'ok' if okd else 'no'} | {'yes' if ok else 'no'} |")
        acc[c] = all(res)
    passed = [c for c in CELLS[1:] if acc[c]]
    n1 = acc[PF + "1"] and (acc[PF + "2"] or acc[PF + "3"])
    verdict = "работает (N1 accepted)" if n1 else ("не ясно (only C1 passes, no plateau)" if acc[PF + "1"] and not (acc[PF + "2"] or acc[PF + "3"]) else "не работает (C1 fails)")
    btc = all(dsum[(PF + "4", h)] >= dsum[(PF + "1", h)] for h in ("A1", "A2"))
    print(f"\nCells that pass (both halves, (a)–(d)): {', '.join(NAMES[c] for c in passed) or 'none'}")
    print(f"N1 verdict: {verdict}")
    print(f"BTC: ΔΣ C4 vs C1 — A1 {dsum[(PF + '4', 'A1')]:+.1f} vs {dsum[(PF + '1', 'A1')]:+.1f}, A2 {dsum[(PF + '4', 'A2')]:+.1f} vs {dsum[(PF + '1', 'A2')]:+.1f} → "
          + ("C4 ≥ C1 in both halves: BTC is kept in the rule" if btc else "C4 < C1 in at least one half: BTC is not needed, it is the coin's own 4 h move"))
    # what the run must show
    k0 = {r["key"]: r for r in rows[B]}
    print("\n### Removed / new trades against C0 (A + F)\n\n| cell | static cut set (q = 1 among C0 trades) | critic static (n · A1 / A2) | removed in the cell | overlap | removed outside the static set | new trades n · Σ $ |\n|---|---|---|---|---|---|---|")
    rem_set, new_set = {}, {}
    for c in CELLS[1:]:
        kc = {r["key"] for r in rows[c]}
        stat = {k for k, r in k0.items() if k in ft and C.num(ft[k][FLAG[c]]) == 1}
        rem = {k for k in k0 if k not in kc}
        new = [r for r in rows[c] if r["key"] not in k0]
        rem_set[c], new_set[c] = rem, new
        sa = {h: sum(k0[k]["pnl"] for k in stat if k0[k]["half"] == h) for h in ("A1", "A2", "F")}
        print(f"| {NAMES[c]} | {len(stat)} (A1 {sa['A1']:+.1f} / A2 {sa['A2']:+.1f} / F {sa['F']:+.1f}) | {CRIT_STATIC[c][0]} · {CRIT_STATIC[c][1]:+.1f} / {CRIT_STATIC[c][2]:+.1f} | {len(rem)} (Σ {sum(k0[k]['pnl'] for k in rem):+.1f}) | "
              f"{len(stat & rem)}/{len(stat)} = {len(stat & rem) / max(len(stat), 1) * 100:.0f} % | {len(rem - stat)} | {len(new)} · {sum(r['pnl'] for r in new):+.1f} |")
    # stops, Δ without stops, Δ without the worst 3 days, by half
    print("\n### Stops, Δ without stops, Δ without the worst 3 days (per half)\n\n| cell | half | ΔΣ $ | removed n · Σ $ · stops (rate) | rest of C0 stops (rate) | Δ without stops | Δ without the 3 best days (of the Δ) | those days |\n|---|---|---|---|---|---|---|---|")
    for c in CELLS[1:]:
        for h in ("A1", "A2", "F"):
            s, e = HALF[h]
            r0 = [r for r in rows[B] if r["half"] == h]
            rc = [r for r in rows[c] if r["half"] == h]
            remh = [k0[k] for k in rem_set[c] if k0[k]["half"] == h]
            keep = [r for r in r0 if r["key"] not in rem_set[c]]
            d0, dc = C.daily(r0, s, e), C.daily(rc, s, e)
            dd = dc - d0
            top = np.argsort(-dd)[:3]
            dsd = [(dt.date.fromisoformat(s) + dt.timedelta(days=int(i))).strftime("%d.%m") + f" {dd[i]:+.1f}" for i in top]
            ns = lambda xs: sum(r["pnl"] for r in xs if r["kind"] != "stop")  # noqa: E731
            rs = sum(1 for r in remh if r["kind"] == "stop")
            ks = sum(1 for r in keep if r["kind"] == "stop")
            print(f"| {NAMES[c]} | {h} | {dd.sum():+.1f} | {len(remh)} · {sum(r['pnl'] for r in remh):+.1f} · {rs} ({rs / max(len(remh), 1) * 100:.0f} %) | {ks}/{len(keep)} ({ks / max(len(keep), 1) * 100:.0f} %) | "
                  f"{ns(rc) - ns(r0):+.1f} | {dd.sum() - dd[top].sum():+.1f} | {', '.join(dsd)} |")
    # re-entries: the filter drops ONE candidate (one signal minute) and does not consume the level; the same coin can signal again a minute later with a feature value on the other side of the cut
    print("\n### Freed-slot trades that are the same coin within 60 min after a removed trade (re-entry) — DESCRIPTIVE, not part of the rule\n")
    re_set = {}
    for c in CELLS[1:]:
        rem = [k0[k] for k in rem_set[c]]
        re_set[c], oth = [], []
        for r in new_set[c]:
            prev = [x for x in rem if x["sym"] == r["sym"] and 0 <= r["ent"] - x["ent"] <= 3_600_000]
            (re_set[c] if prev else oth).append((r, max(prev, key=lambda x: x["ent"]) if prev else None))
        print(f"- **{NAMES[c]}**: {len(re_set[c])} of {len(new_set[c])} new trades are re-entries (Σ {sum(r['pnl'] for r, _ in re_set[c]):+.1f}; their removed twins Σ {sum(x['pnl'] for _, x in re_set[c]):+.1f}); "
              f"other coins {len(oth)} (Σ {sum(r['pnl'] for r, _ in oth):+.1f})")
        for r, x in re_set[c]:
            print(f"    - {r['sym'][:-4]} removed {when(x['ent'])} {x['kind']} {x['pnl']:+.1f} → re-entered {when(r['ent'])} (+{(r['ent'] - x['ent']) / 60000:.0f} min) {r['kind']} {r['pnl']:+.1f}")
    print("\nIf the re-entries were ALSO removed (a model: the removed set + nothing else changes; the filter would have to consume the level — NOT a pre-registered cell): ΔΣ per half and the same bootstrap (Holm over 4)\n")
    print("| cell | A1 ΔΣ (model) | A1 p / Holm | A2 ΔΣ (model) | A2 p / Holm |\n|---|---|---|---|---|")
    mp = {}
    for h in ("A1", "A2"):
        s0, e0 = HALF[h]
        d0 = C.daily([r for r in rows[B] if r["half"] == h], s0, e0)
        mp[h] = {}
        for c in CELLS[1:]:
            reks = {r["key"] for r, _ in re_set[c]}
            dm = C.daily([r for r in rows[c] if r["half"] == h and r["key"] not in reks], s0, e0)
            mp[h][c] = (dm.sum() - d0.sum(), C.boot_p(dm - d0, seed=SEED)[0])
    mh = {h: C.holm({c: v[1] for c, v in mp[h].items()}) for h in mp}
    for c in CELLS[1:]:
        print(f"| {NAMES[c]} | {mp['A1'][c][0]:+.1f} | {mp['A1'][c][1]:.4f} / {'ok' if mh['A1'][c] else 'no'} | {mp['A2'][c][0]:+.1f} | {mp['A2'][c][1]:.4f} / {'ok' if mh['A2'][c] else 'no'} |")
    # per month
    print("\n### Per month Σ $ (entry UTC day), Δ vs C0\n\n| month | " + " | ".join(f"{c} n · Σ" for c in CELLS) + " |\n|---|" + "---|" * len(CELLS))
    for m in range(1, 13):
        key = f"2026-{m:02d}"
        cells = []
        for c in CELLS:
            x = [r["pnl"] for r in rows[c] if r["day"].startswith(key)]
            d = sum(x) - sum(r["pnl"] for r in rows[B] if r["day"].startswith(key))
            cells.append(f"{len(x)} · {sum(x):+.0f}" + ("" if c == B else f" ({d:+.0f})"))
        print(f"| {key} | " + " | ".join(cells) + " |")
    # per coin and per trade
    print("\n### Removed trades by coin (A + F; n · Σ $ · stops; entry GMT+4 in the lists below)\n")
    for c in CELLS[1:]:
        by = {}
        for k in rem_set[c]:
            r = k0[k]
            b = by.setdefault(r["sym"][:-4], [0, 0.0, 0, 0.0])
            b[0] += 1
            b[1] += r["pnl"]
            if r["kind"] == "stop":
                b[2] += 1
                b[3] += r["pnl"]
        print(f"- **{NAMES[c]}** — {len(by)} coins: " + "; ".join(f"{s} {b[0]}·{b[1]:+.1f}" + (f" (stop {b[2]}·{b[3]:+.1f})" if b[2] else "") for s, b in sorted(by.items(), key=lambda x: x[1][1])))
    print("\n### Every removed trade and every freed-slot trade, per cell (coin · entry GMT+4 · half · kind · $)\n")
    for c in CELLS[1:]:
        rem = sorted([k0[k] for k in rem_set[c]], key=lambda r: r["ent"])
        new = sorted(new_set[c], key=lambda r: r["ent"])
        print(f"- **{NAMES[c]} — removed ({len(rem)}, Σ {sum(r['pnl'] for r in rem):+.1f})**: " + "; ".join(row(r) for r in rem))
        print(f"- **{NAMES[c]} — new through freed slots ({len(new)}, Σ {sum(r['pnl'] for r in new):+.1f})**: " + ("; ".join(row(r) for r in new) or "none"))
    # csv of every trade that differs
    with open(os.path.join(ROOT, "diff-trades-p1.csv" if P1 else "diff-trades.csv"), "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["cell", "what", "sym", "entry_gmt+4", "half", "kind", "usd"])
        for c in CELLS[1:]:
            for k in sorted(rem_set[c], key=lambda k: k0[k]["ent"]):
                r = k0[k]
                w.writerow([c, "removed", r["sym"], when(r["ent"]), r["half"], r["kind"], f"{r['pnl']:.2f}"])
            for r in sorted(new_set[c], key=lambda r: r["ent"]):
                w.writerow([c, "new", r["sym"], when(r["ent"]), r["half"], r["kind"], f"{r['pnl']:.2f}"])
    print("\n### The five owner examples (entry GMT+4)\n")
    ex = {"USELESSUSDT": "USELESS 04.12 22:02 stop / 05.12 00:03", "ENAUSDT": "ENA 04.12 18:47", "AGTUSDT": "AGT 04.12 09:34", "BULLAUSDT": "BULLA 04.12 06:49"}
    for sym, nm in ex.items():
        for c in CELLS:
            xs = [r for r in rows[c] if r["sym"] == sym and r["day"] >= "2026-12-04"]
            print(f"- {nm} · {c}: " + ("; ".join(f"{when(r['ent'])} {r['kind']} {r['pnl']:+.2f} $" for r in xs) or "no trade"))
    print("\nTrial counter: ≈ 465 (TK-866 ≈ 394 + critic ≈ 70) + 4 engine cells = ≈ 469 (found on this data).")


if __name__ == "__main__":
    main()
