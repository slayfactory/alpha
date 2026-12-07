#!/usr/bin/env python3
"""TK-936 (PS-1207): the entry ladder `lq` on K0 / K5N × 2025 / 2026 — cells vs base, part decomposition, setups skipped, months, microscope (srv, python3 + numpy; causes.py beside it).

  micro.py <tk936 root> <out dir>   → <out>/micro.md, <out>/cells.csv (cell × year stats), <out>/parts.csv (cell × year × part), <out>/setups-<cell>-<year>.csv (best / worst cells)

Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L, day = UTC entry day. A ladder trade's $ = Σ of its filled parts (checked against short-trades net).
Three lines: stops (kind / part exit «stop»), small minuses (non-stop $ ≤ 0), wins (non-stop $ > 0).
Setup twin base ↔ cell: same coin and level price (short-setup role «level»), nearest signal within 24 h.
"""
import collections
import csv
import json
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import causes  # noqa: E402

NB = 10_000
DAY = 86_400_000
BASES = (("K0", "c0", "k0"), ("K5N", "c5n", "k5"))
CELLS = ["l3w0", "l3w1", "l3w2", "l5w0", "l5w1", "l5w2", "n2", "n3", "n5"] + [f"e{e}f{f}" for e in ("01", "10", "15", "20", "30") for f in (10, 25, 50)]
YR = {"2025": ("2025-01-01", "2025-12-31"), "2026": ("2026-01-01", "2026-12-04")}


def days(lo, hi):
    a, b = causes.ms(lo), causes.ms(hi)
    return [causes.day_of(t) for t in range(a, b + 1, DAY)]


DAYS = {y: days(*YR[y]) for y in YR}


def f1(v):
    return f"{v:+,.1f}".replace(",", " ").replace(".", ",")


def load(root, year, cell):
    """→ (trades, lq_none): every trade with its ladder parts (empty for the base)."""
    wins = causes.W25 if year == "2025" else causes.W26
    sub = "y25" if year == "2025" else "y26"
    out, none = [], 0
    for w, t0, lo, hi in wins:
        base = causes.ms(t0)
        d = f"{root}/{sub}/{w}/{cell}"
        none += int(json.load(open(f"{d}/meta.json")).get("short", {}).get("lq_no_part_filled", 0) or 0)  # whole window incl. T0 warm-up days
        lvl = {(r["sym"], r["sig_ms"]): int(r["px_e8"]) for r in csv.DictReader(open(f"{d}/short-setup.csv")) if r["role"] == "level"}
        parts = collections.defaultdict(list)
        if os.path.exists(f"{d}/short-ladder.csv"):
            for r in csv.DictReader(open(f"{d}/short-ladder.csv")):
                parts[(r["sym"], r["level"], r["sig_ms"])].append(dict(j=int(r["j"]), part=r["part"], d=int(r["d_pm"]), u=int(r["u"]), filled=r["filled"] == "1",
                                                                       imm=r["immediate"] == "1", exit=r["exit_kind"], takes=int(r["takes"] or 0), pnl=float(r["net"]) * 5,
                                                                       epx=int(r["entry_px_e8"] or 0)))
        for r in csv.DictReader(open(f"{d}/short-trades.csv")):
            ent = base + int(r["entry_ms"])
            day = causes.day_of(ent)
            if not (lo <= day <= hi) or (w == "fwd" and day > "2026-12-03" and r["kind"] == "forced"):
                continue
            ps = parts.get((r["sym"], r["level"], r["sig_ms"]), [])
            pnl = float(r["net"]) * 5
            if ps:
                sp = sum(p["pnl"] for p in ps if p["filled"])
                assert abs(sp - pnl) < 0.01, (cell, w, r["sym"], r["sig_ms"], sp, pnl)
            out.append(dict(sym=r["sym"], lpx=lvl[(r["sym"], r["sig_ms"])], sig=base + int(r["sig_ms"]), ent=ent, day=day, kind=r["kind"], takes=int(r["takes"]),
                            pnl=pnl, epx=int(r["entry_px_e8"]), parts=ps))
    out.sort(key=lambda x: x["sig"])
    return out, none


def cls(kind, pnl):
    return "stop" if kind == "stop" else "win" if pnl > 0 else "small"


def three(xs):
    c = {k: [0, 0.0] for k in ("stop", "small", "win")}
    for kind, pnl in xs:
        c[cls(kind, pnl)][0] += 1
        c[cls(kind, pnl)][1] += pnl
    return c


def tl(xs):
    return three([(x["kind"], x["pnl"]) for x in xs])


def t3(c):
    return f"{c['stop'][0]}·{f1(c['stop'][1])} / {c['small'][0]}·{f1(c['small'][1])} / {c['win'][0]}·{f1(c['win'][1])}"


def match(base, cell):
    by = collections.defaultdict(list)
    for j, c in enumerate(cell):
        by[(c["sym"], c["lpx"])].append(j)
    used, pairs, rem = set(), [], []
    for b in base:
        cand = [j for j in by[(b["sym"], b["lpx"])] if j not in used and abs(cell[j]["sig"] - b["sig"]) <= DAY]
        if cand:
            j = min(cand, key=lambda j: abs(cell[j]["sig"] - b["sig"]))
            used.add(j)
            pairs.append((b, cell[j]))
        else:
            rem.append(b)
    return pairs, rem, [c for j, c in enumerate(cell) if j not in used]


def dser(xs, year):
    c = collections.Counter()
    for x in xs:
        c[x["day"]] += x["pnl"]
    return np.array([c.get(d, 0.0) for d in DAYS[year]])


def boot_s(dv, rng):
    n = len(dv)
    b = math.ceil(n ** (1 / 3))
    k = math.ceil(n / b)
    st = rng.integers(0, n, size=(NB, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    return dv[idx].reshape(NB, -1)[:, :n].sum(axis=1)


def stats(v):
    s = float(v.sum())
    sd = v.std(ddof=1)
    sh = v.mean() / sd * math.sqrt(365) if sd > 0 else 0.0
    eq = np.cumsum(v)
    dd = float(np.max(np.maximum.accumulate(np.concatenate([[0.0], eq]))[1:] - eq))
    hi, last, gmax = 0.0, -1, 0
    for i, x in enumerate(eq):
        if x > hi + 1e-9:
            gmax = max(gmax, i - last)
            hi, last = x, i
    gmax = max(gmax, len(eq) - 1 - last)
    comp = 100 * (float(np.prod(1 + v / 500.0)) - 1)
    return s, sh, dd, gmax, comp


def sline(v):
    s, sh, dd, g, c = stats(v)
    return f"{f1(s)} · {sh:.2f} · {dd:.1f} · {g} · {c:+.1f} %".replace(".", ",")


def pstr(x):
    return "+".join(f"{p['part'][0]}{p['j']}" for p in x["parts"] if p["filled"]) or "base"


def tr(x):
    return f"{x['sym'][:-4]} {x['day'][5:]} {x['kind']}{x['takes'] if x['kind'] != 'stop' else ''} {x['pnl']:+.1f}"


def holm(ps, a=0.05):
    order = sorted(range(len(ps)), key=lambda i: ps[i])
    ok = [False] * len(ps)
    for r, i in enumerate(order):
        if ps[i] <= a / (len(ps) - r):
            ok[i] = True
        else:
            break
    return ok


def main(root, out):
    rng = np.random.default_rng(936)
    os.makedirs(out, exist_ok=True)
    o = ["# TK-936 — entry ladder `lq` vs base (PS-1207)\n",
         "Bases K0 `c0` / K5N `c5n` (lot 1 at e 0,30 + lot 2 e2 0,05); cells = base with e2=0 + ladder. 2025 = y01–y12, 2026 = 01.01–04.12 (m01…n1 + fwd). $ = engine net × 5. "
         "Stats = Σ $ · Sharpe · dd $ · longest days to a new high · compounding %. Three lines = stops / small minuses / wins as n·$. "
         "Cells: `l{3,5}w{0,1,2}` = lqt 0,3 (rungs from 0,3 % above L to L) + stop-entry 15 bp beyond the deepest pivot, weights equal / nearest-heavy / stop-heavy; "
         "`n2 n3 n5` = no early entry (all touch rungs at L + stop-entry); `eXXfYY` = n3 + an early part at 0,XX % with YY % of the stake.\n"]
    rows, prow, detail = [], [], {}
    for bn, bc, pre in BASES:
        B = {y: load(root, y, bc)[0] for y in YR}
        vb = {y: dser(B[y], y) for y in YR}
        o.append(f"\n## {bn}: 24 cells vs base\n")
        o.append(f"Base: 2025 {len(B['2025'])} · {sline(vb['2025'])} · lines {t3(tl(B['2025']))}; 2026 {len(B['2026'])} · {sline(vb['2026'])} · lines {t3(tl(B['2026']))}\n")
        o.append("| cell | 2025 n · stats | 2025 ΔΣ [95 %] | 2026 n · stats | 2026 ΔΣ [95 %] | pooled ΔΣ [95 %] · p | w/o best 3 / 5 Δ days | dd ≤ 1,2× | no part filled 25 / 26 | label |")
        o.append("|---|---|---|---|---|---|---|---|---|---|")
        res = []
        for c in CELLS:
            cn = pre + c
            r = dict(cell=cn)
            dvs = []
            for y in YR:
                C, none = load(root, y, cn)
                vc = dser(C, y)
                dv = vc - vb[y]
                dvs.append(dv)
                s = boot_s(dv, rng)
                r[y] = dict(C=C, none=none, vc=vc, dv=dv, lo=float(np.percentile(s, 2.5)), hi=float(np.percentile(s, 97.5)),
                            dd_ok=stats(vc)[2] <= 1.2 * stats(vb[y])[2])
                detail[(cn, y)] = (B[y], C)
            pv = np.concatenate(dvs)
            sp = boot_s(pv, rng)
            r["d"] = float(pv.sum())
            r["lo"], r["hi"] = float(np.percentile(sp, 2.5)), float(np.percentile(sp, 97.5))
            r["p"] = float((sp <= 0).mean())
            srt = np.sort(pv)[::-1]
            r["w3"], r["w5"] = float(pv.sum() - srt[:3].sum()), float(pv.sum() - srt[:5].sum())
            r["rule"] = all(r[y]["dv"].sum() > 0 and r[y]["dd_ok"] for y in YR)
            res.append(r)
        hk = holm([r["p"] for r in res])
        for r, h in zip(res, hk):
            r["label"] = "passes" if r["rule"] and h else "sign only" if r["rule"] else "fails"
        best = max(res, key=lambda r: r["d"])
        worst = min(res, key=lambda r: r["d"])
        for r in res:
            fl = " **best of 24**" if r is best else ""
            o.append(f"| `{r['cell']}`{fl} | {len(r['2025']['C'])} · {sline(r['2025']['vc'])} | {f1(r['2025']['dv'].sum())} [{f1(r['2025']['lo'])}; {f1(r['2025']['hi'])}] | "
                     f"{len(r['2026']['C'])} · {sline(r['2026']['vc'])} | {f1(r['2026']['dv'].sum())} [{f1(r['2026']['lo'])}; {f1(r['2026']['hi'])}] | "
                     f"**{f1(r['d'])}** [{f1(r['lo'])}; {f1(r['hi'])}] · {r['p']:.3f} | {f1(r['w3'])} / {f1(r['w5'])} | {'yes' if r['2025']['dd_ok'] and r['2026']['dd_ok'] else 'no'} | "
                     f"{r['2025']['none']} / {r['2026']['none']} | {r['label']} |")
            for y in YR:
                s, sh, dd, g, cp = stats(r[y]["vc"])
                rows.append([bn, r["cell"], y, len(r[y]["C"]), f"{s:.2f}", f"{sh:.3f}", f"{dd:.2f}", g, f"{cp:.2f}", f"{r[y]['dv'].sum():.2f}", f"{r[y]['lo']:.2f}", f"{r[y]['hi']:.2f}",
                             r[y]["none"], f"{r['d']:.2f}", f"{r['p']:.4f}", r["label"]])
        # setups: skipped / added / kept, per cell × year
        o.append(f"\n### {bn}: setups — base trades without a ladder trade (skipped), ladder trades without a base twin (added), kept Δ\n")
        o.append("| cell · year | skipped n · three lines | added · three lines | kept n · Δ $ | ladder three lines (trade level) |")
        o.append("|---|---|---|---|---|")
        for r in res:
            for y in YR:
                Bv, C = detail[(r["cell"], y)]
                pairs, rem, add = match(Bv, C)
                r[y]["pairs"], r[y]["rem"], r[y]["add"] = pairs, rem, add
                o.append(f"| `{r['cell']}` {y} | {len(rem)} · {t3(tl(rem))} | {len(add)} · {t3(tl(add))} | {len(pairs)} · {f1(sum(c['pnl'] - b['pnl'] for b, c in pairs))} | {t3(tl(C))} |")
        # parts
        o.append(f"\n### {bn}: parts — fills of setups with a trade, three lines per part (stop = part exit «stop»)\n")
        o.append("| cell · year | part (kind j · distance %) → fills n of setups · stops / small / wins n·$ · Σ $ |")
        o.append("|---|---|")
        for r in res:
            for y in YR:
                C = r[y]["C"]
                g = collections.defaultdict(list)
                tot = collections.Counter()
                for x in C:
                    for p in x["parts"]:
                        k = (p["j"], p["part"], p["d"])
                        tot[k] += 1
                        if p["filled"]:
                            g[k].append((p["exit"], p["pnl"]))
                cells = []
                for k in sorted(tot):
                    c3 = three(g[k])
                    sm = sum(v for _, v in g[k])
                    cells.append(f"**{k[1]} {k[0]} · {k[2] / 1000:.2f}** → {len(g[k])} of {tot[k]} · {t3(c3)} · Σ {f1(sm)}")
                    prow.append([bn, r["cell"], y, k[0], k[1], k[2], tot[k], len(g[k]), c3["stop"][0], f"{c3['stop'][1]:.2f}", c3["small"][0], f"{c3['small'][1]:.2f}",
                                 c3["win"][0], f"{c3['win'][1]:.2f}", f"{sm:.2f}"])
                o.append(f"| `{r['cell']}` {y} | " + "<br>".join(cells) + " |")
        # months for the best cell
        o.append(f"\n### {bn}: months of the best cell `{best['cell']}` (three lines base → cell, ΔΣ)\n")
        o.append("| month | base | cell | ΔΣ |")
        o.append("|---|---|---|---|")
        for y in YR:
            Bv, C = detail[(best["cell"], y)]
            for m in sorted({d[:7] for d in DAYS[y]}):
                Bm = [x for x in Bv if x["day"][:7] == m]
                Cm = [x for x in C if x["day"][:7] == m]
                o.append(f"| {m} | {t3(tl(Bm))} | {t3(tl(Cm))} | **{f1(sum(x['pnl'] for x in Cm) - sum(x['pnl'] for x in Bm))}** |")
        # microscope: best and worst cell
        for tag, r in (("best", best), ("worst", worst)):
            o.append(f"\n### {bn}: microscope of the {tag} cell `{r['cell']}`\n")
            for y in YR:
                pairs, rem, add = r[y]["pairs"], r[y]["rem"], r[y]["add"]
                srt = sorted(pairs, key=lambda bc: bc[1]["pnl"] - bc[0]["pnl"])
                o.append(f"- **{y} worst 8 kept Δ:** " + ", ".join(f"{tr(b)} → {pstr(c)} {c['kind']}{c['takes']} {c['pnl']:+.1f}" for b, c in srt[:8]))
                o.append(f"- **{y} best 8 kept Δ:** " + ", ".join(f"{tr(b)} → {pstr(c)} {c['kind']}{c['takes']} {c['pnl']:+.1f}" for b, c in srt[::-1][:8]))
                rs = sorted(rem, key=lambda x: x["pnl"])
                o.append(f"- **{y} skipped ({len(rem)}), the 8 largest |$|:** " + ", ".join(tr(x) for x in sorted(rem, key=lambda x: -abs(x["pnl"]))[:8]))
                o.append(f"- **{y} added ({len(add)}):** " + (", ".join(f"{tr(x)} {pstr(x)}" for x in add[:12]) or "none"))
                with open(f"{out}/setups-{r['cell']}-{y}.csv", "w", newline="") as f:
                    w = csv.writer(f)
                    w.writerow(["set", "sym", "day", "level_px_e8", "base_kind", "base_takes", "base_usd", "base_entry_px_e8", "cell_parts", "cell_kind", "cell_takes", "cell_usd", "cell_entry_px_e8", "d_usd"])
                    for x in rs:
                        w.writerow(["skipped", x["sym"], x["day"], x["lpx"], x["kind"], x["takes"], f"{x['pnl']:.2f}", x["epx"], "", "", "", "", "", f"{-x['pnl']:.2f}"])
                    for x in add:
                        w.writerow(["added", x["sym"], x["day"], x["lpx"], "", "", "", "", pstr(x), x["kind"], x["takes"], f"{x['pnl']:.2f}", x["epx"], f"{x['pnl']:.2f}"])
                    for b, c in pairs:
                        w.writerow(["kept", b["sym"], b["day"], b["lpx"], b["kind"], b["takes"], f"{b['pnl']:.2f}", b["epx"], pstr(c), c["kind"], c["takes"], f"{c['pnl']:.2f}", c["epx"], f"{c['pnl'] - b['pnl']:.2f}"])
    with open(f"{out}/cells.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["base", "cell", "year", "n", "sum_usd", "sharpe", "dd_usd", "longest_days_to_high", "compound_pct", "d_sum", "d_lo", "d_hi", "no_part_filled", "pooled_d", "pooled_p", "label"])
        w.writerows(rows)
    with open(f"{out}/parts.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["base", "cell", "year", "j", "part", "d_pm", "setups", "fills", "stops_n", "stops_usd", "small_n", "small_usd", "wins_n", "wins_usd", "sum_usd"])
        w.writerows(prow)
    open(f"{out}/micro.md", "w").write("\n".join(o) + "\n")
    print("\n".join(x for x in o if x.startswith("| `") and "·" in x and "[" in x))


if __name__ == "__main__":
    main(*sys.argv[1:])
