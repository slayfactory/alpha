#!/usr/bin/env python3
"""TK-928 (PS-1199): e 0,25 first-lot zone under the microscope — K0 / K0N / K5N × 2025 / 2026 (srv, venv python with numpy; causes.py beside it).

  micro.py <tk928 root> <out dir>      → <out>/micro.md + <out>/trades-<base>-<year>.csv (every base / cell setup with its twin)

Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L, day = UTC entry day. Three lines: stops (kind stop), small minuses (non-stop $ ≤ 0), wins (non-stop $ > 0).
Setup twin base ↔ cell: same coin and level price (short-setup role «level»), nearest signal within 24 h.
Entry Δ bp = 1e4 · (cell entry px / base entry px − 1): + = the cell sold higher (better for the short).
"""
import collections
import csv
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import causes  # noqa: E402

NB = 10_000
DAY = 86_400_000
BASES = (("K0", "c0"), ("K0N", "cn"), ("K5N", "c5n"))
YR = {"2025": ("2025-01-01", "2025-12-31"), "2026": ("2026-01-01", "2026-12-04")}
NOV = {"2025": "2025-11", "2026": "2026-11"}


def days(lo, hi):
    a, b = causes.ms(lo), causes.ms(hi)
    return [causes.day_of(t) for t in range(a, b + 1, DAY)]


DAYS = {y: days(*YR[y]) for y in YR}


def f1(v):
    return f"{v:+,.1f}".replace(",", " ").replace(".", ",")


def fp(p):
    return f"{p:.0e}".replace("e-0", "·10⁻").replace("e-", "·10⁻") if p < 0.001 else f"{p:.3f}".replace(".", ",")


def load(root, year, cell):
    wins = causes.W25 if year == "2025" else causes.W26
    sub = "y25" if year == "2025" else "y26"
    out = []
    for w, t0, lo, hi in wins:
        base = causes.ms(t0)
        d = f"{root}/{sub}/{w}/{cell}"
        lvl = {(r["sym"], r["sig_ms"]): int(r["px_e8"]) for r in csv.DictReader(open(f"{d}/short-setup.csv")) if r["role"] == "level"}
        lots = {(r["sym"], r["level"], r["sig_ms"]): r for r in csv.DictReader(open(f"{d}/short-lots.csv"))}
        for r in csv.DictReader(open(f"{d}/short-trades.csv")):
            ent = base + int(r["entry_ms"])
            day = causes.day_of(ent)
            if not (lo <= day <= hi) or (w == "fwd" and day > "2026-12-03" and r["kind"] == "forced"):
                continue
            lt = lots.get((r["sym"], r["level"], r["sig_ms"]), {})
            out.append(dict(sym=r["sym"], lpx=lvl[(r["sym"], r["sig_ms"])], sig=base + int(r["sig_ms"]), ent=ent, ext=base + int(r["exit_ms"]), day=day,
                            kind=r["kind"], takes=int(r["takes"]), pnl=float(r["net"]) * 5, epx=int(r["entry_px_e8"]), lot2=lt.get("lot2", ""),
                            k1=lt.get("kind1", ""), k2=lt.get("kind2", "")))
    out.sort(key=lambda x: x["sig"])
    return out


def cls(x):
    return "stop" if x["kind"] == "stop" else "win" if x["pnl"] > 0 else "small"


def three(xs):
    c = {k: [0, 0.0] for k in ("stop", "small", "win")}
    for x in xs:
        c[cls(x)][0] += 1
        c[cls(x)][1] += x["pnl"]
    return c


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
    add = [c for j, c in enumerate(cell) if j not in used]
    return pairs, rem, add


def dser(xs, year):
    c = collections.Counter()
    for x in xs:
        c[x["day"]] += x["pnl"]
    return np.array([c.get(d, 0.0) for d in DAYS[year]])


def boot(dv, rng):
    n = len(dv)
    b = math.ceil(n ** (1 / 3))
    k = math.ceil(n / b)
    st = rng.integers(0, n, size=(NB, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    s = dv[idx].reshape(NB, -1)[:, :n].sum(axis=1)
    return float(np.percentile(s, 2.5)), float(np.percentile(s, 97.5))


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


def hyper_ge(N, K, n, k):
    tot = math.comb(N, n)
    return sum(math.comb(K, i) * math.comb(N - K, n - i) for i in range(k, min(K, n) + 1)) / tot if tot else float("nan")


def tr(x):
    return f"{x['sym'][:-4]} {x['day'][5:]} {x['kind']}{x['takes'] if x['kind'] != 'stop' else ''} {x['pnl']:+.1f}"


def main(root, out):
    rng = np.random.default_rng(928)
    o = ["# TK-928 — e 0,25 first-lot zone under the microscope (PS-1199)\n",
         "Cells: K0 `c0` / K0N `cn` / K5N `c5n` vs the same with e=0.25; 2025 = y01–y12, 2026 = 01.01–04.12 (m01…n1 + fwd). $ = engine net × 5. "
         "Stats line = Σ $ · Sharpe · dd $ · longest days to a new high · compounding % (500 × Π(1 + day $ / 500)). Three lines = stops / small minuses / wins as n·$.\n"]
    summ, mon, lists, kept, verdict = [], [], [], [], {}
    pooled = collections.defaultdict(list)
    for bn, bc in BASES:
        for y in ("2025", "2026"):
            B, C = load(root, y, bc), load(root, y, bc + "e25")
            pairs, rem, add = match(B, C)
            vb, vc = dser(B, y), dser(C, y)
            dv = vc - vb
            pooled[bn].append(dv)
            lo, hi = boot(dv, rng)
            nov = np.array([d[:7] != NOV[y] for d in DAYS[y]])
            srt = np.sort(dv)[::-1]
            lo_n, hi_n = boot(dv[nov], rng)
            K = sum(1 for x in B if x["kind"] == "stop")
            r3, b3, a3, c3 = three(rem), three(B), three(add), three(C)
            sh = len(rem) / len(B)
            P = hyper_ge(len(B), K, len(rem), r3["stop"][0])
            chg = [(b, c) for b, c in pairs if abs(b["pnl"] - c["pnl"]) > 0.005 or b["epx"] != c["epx"]]
            dk = sum(c["pnl"] - b["pnl"] for b, c in pairs)
            verdict[(bn, y)] = dict(d=dv.sum(), dn=dv[nov].sum(), lo=lo, hi=hi)
            summ.append(f"| {bn} {y} | {len(B)} · {sline(vb)} | {len(C)} · {sline(vc)} | **{f1(dv.sum())}** [{f1(lo)}; {f1(hi)}] | **{f1(dv[nov].sum())}** [{f1(lo_n)}; {f1(hi_n)}] | "
                        f"{f1(dv.sum() - srt[:3].sum())} / {f1(dv.sum() - srt[:5].sum())} | {len(rem)} ({sh * 100:.1f} %) · {r3['stop'][0]} of {K} (exp {sh * K:.1f}) · P {fp(P)} | "
                        f"{t3(r3)} (exp {f1(sh * b3['stop'][1])} / {f1(sh * b3['small'][1])} / {f1(sh * b3['win'][1])}) | {t3(a3)} | {len(pairs)} · {f1(dk)} |")
            summ.append(f"|  | w/o Nov: {sline(vb[nov])} | w/o Nov: {sline(vc[nov])} | | | | | | | |")
            # months
            mon.append(f"\n### {bn} {y}\n")
            mon.append("| month | base three lines | cell three lines | removed three lines (exp from base) | added | kept Δ (n changed) | ΔΣ |")
            mon.append("|---|---|---|---|---|---|---|")
            for m in sorted({d[:7] for d in DAYS[y]}):
                Bm = [x for x in B if x["day"][:7] == m]
                Cm = [x for x in C if x["day"][:7] == m]
                Rm = [x for x in rem if x["day"][:7] == m]
                Am = [x for x in add if x["day"][:7] == m]
                Pm = [(b, c) for b, c in pairs if b["day"][:7] == m]
                bm3 = three(Bm)
                e = sh
                mon.append(f"| {m[5:]} | {t3(bm3)} | {t3(three(Cm))} | {t3(three(Rm))} (exp {e * bm3['stop'][0]:.1f}·{f1(e * bm3['stop'][1])} / {e * bm3['small'][0]:.1f}·{f1(e * bm3['small'][1])} / "
                           f"{e * bm3['win'][0]:.1f}·{f1(e * bm3['win'][1])}) | {t3(three(Am))} | {f1(sum(c['pnl'] - b['pnl'] for b, c in Pm))} ({sum(1 for b, c in Pm if abs(b['pnl'] - c['pnl']) > 0.005)}) | "
                           f"**{f1(sum(x['pnl'] for x in Cm) - sum(x['pnl'] for x in Bm))}** |")
            # trade lists
            lists.append(f"\n### {bn} {y}\n")
            lists.append(f"- **Removed ({len(rem)}):** " + ", ".join(tr(x) for x in rem))
            lists.append(f"- **Added ({len(add)}):** " + (", ".join(tr(x) for x in add) or "none"))
            # kept decomposition
            same = [(b, c) for b, c in pairs if b["kind"] == c["kind"] and b["takes"] == c["takes"] and b["lot2"] == c["lot2"]]
            diff = [(b, c) for b, c in pairs if (b, c) not in same]
            def ebp(b, c):
                return 1e4 * (c["epx"] / b["epx"] - 1)
            eb = [ebp(b, c) for b, c in pairs]
            dn = sum(1 for v in eb if v < -0.05)
            up = sum(1 for v in eb if v > 0.05)
            kept.append(f"\n### {bn} {y} — kept setups {len(pairs)}, Δ {f1(dk)}\n")
            kept.append(f"- Entry Δ vs base: worse for the short (sold lower) {dn}, same {len(pairs) - dn - up}, better {up}; Σ entry Δ {sum(eb):+.0f} bp over the {len(pairs)} kept trades.")
            kept.append(f"- (a) same exit kind, takes and lot 2: {len(same)} · Δ {f1(sum(c['pnl'] - b['pnl'] for b, c in same))} "
                        f"(of them base stops {sum(1 for b, c in same if b['kind'] == 'stop')} · Δ {f1(sum(c['pnl'] - b['pnl'] for b, c in same if b['kind'] == 'stop'))}; "
                        f"non-stop {sum(1 for b, c in same if b['kind'] != 'stop')} · Δ {f1(sum(c['pnl'] - b['pnl'] for b, c in same if b['kind'] != 'stop'))})")
            tc = collections.defaultdict(list)
            for b, c in diff:
                tc[(f"{b['kind']}{b['takes']}{'+L2' if b['lot2'] == '1' else ''}", f"{c['kind']}{c['takes']}{'+L2' if c['lot2'] == '1' else ''}")].append(c["pnl"] - b["pnl"])
            kept.append(f"- (b) exit kind / takes / lot 2 changed: {len(diff)} · Δ {f1(sum(c['pnl'] - b['pnl'] for b, c in diff))}: "
                        + "; ".join(f"{k[0]} → {k[1]} {len(v)} · {f1(sum(v))}" for k, v in sorted(tc.items(), key=lambda kv: sum(kv[1]))))
            worst = sorted(pairs, key=lambda bc: bc[1]["pnl"] - bc[0]["pnl"])[:8]
            best = sorted(pairs, key=lambda bc: bc[1]["pnl"] - bc[0]["pnl"], reverse=True)[:5]
            kept.append("- Worst 8 kept: " + ", ".join(f"{b['sym'][:-4]} {b['day'][5:]} {b['kind']}{b['takes']}{'L2' if b['lot2'] == '1' else ''} {b['pnl']:+.1f} → {c['kind']}{c['takes']}{'L2' if c['lot2'] == '1' else ''} {c['pnl']:+.1f} ({ebp(b, c):+.0f} bp)" for b, c in worst))
            kept.append("- Best 5 kept: " + ", ".join(f"{b['sym'][:-4]} {b['day'][5:]} {b['kind']}{b['takes']}{'L2' if b['lot2'] == '1' else ''} {b['pnl']:+.1f} → {c['kind']}{c['takes']}{'L2' if c['lot2'] == '1' else ''} {c['pnl']:+.1f} ({ebp(b, c):+.0f} bp)" for b, c in best))
            with open(f"{out}/trades-{bn}-{y}.csv", "w", newline="") as f:
                w = csv.writer(f)
                w.writerow(["set", "sym", "day", "level_px_e8", "base_kind", "base_takes", "base_lot2", "base_usd", "base_entry_px_e8", "cell_kind", "cell_takes", "cell_lot2", "cell_usd", "cell_entry_px_e8", "entry_d_bp", "d_usd"])
                for x in rem:
                    w.writerow(["removed", x["sym"], x["day"], x["lpx"], x["kind"], x["takes"], x["lot2"], f"{x['pnl']:.2f}", x["epx"], "", "", "", "", "", "", f"{-x['pnl']:.2f}"])
                for x in add:
                    w.writerow(["added", x["sym"], x["day"], x["lpx"], "", "", "", "", "", x["kind"], x["takes"], x["lot2"], f"{x['pnl']:.2f}", x["epx"], "", f"{x['pnl']:.2f}"])
                for b, c in pairs:
                    w.writerow(["kept", b["sym"], b["day"], b["lpx"], b["kind"], b["takes"], b["lot2"], f"{b['pnl']:.2f}", b["epx"], c["kind"], c["takes"], c["lot2"], f"{c['pnl']:.2f}", c["epx"], f"{ebp(b, c):.1f}", f"{c['pnl'] - b['pnl']:.2f}"])
    o.append("## Stage 1 (В-261): the rule alone on K0, then on the current bases K0N / K5N\n")
    o.append("| base · year | base n · stats | e 0,25 n · stats | ΔΣ [95 %] | ΔΣ w/o November [95 %] | ΔΣ w/o best 3 / 5 days | removed setups (share) · stops removed (exp) · P | removed three lines (exp) | added three lines | kept n · Δ |")
    o.append("|---|---|---|---|---|---|---|---|---|---|")
    o.extend(summ)
    o.append("\n## Pooled two years per base (daily Δ 2025 + 2026)\n")
    o.append("| base | ΔΣ [95 %] | w/o Nov 2025 [95 %] |")
    o.append("|---|---|---|")
    pv = {}
    for bn, _ in BASES:
        v = np.concatenate(pooled[bn])
        lo, hi = boot(v, rng)
        nov25 = np.array([d[:7] != "2025-11" for d in DAYS["2025"]] + [True] * len(DAYS["2026"]))
        lo2, hi2 = boot(v[nov25], rng)
        pv[bn] = (v.sum(), lo, hi)
        o.append(f"| {bn} | {f1(v.sum())} [{f1(lo)}; {f1(hi)}] | {f1(v[nov25].sum())} [{f1(lo2)}; {f1(hi2)}] |")
    allpos = all(verdict[(b, y)]["d"] > 0 for b, _ in BASES for y in YR)
    nov_ok = sum(1 for b, _ in BASES if verdict[(b, "2025")]["dn"] > 0)
    if allpos and nov_ok == 3 and pv["K0"][1] > 0 and pv["K5N"][1] > 0:
        lab = "holds"
    elif nov_ok <= 1 or verdict[("K0", "2025")]["d"] <= 0 or verdict[("K0", "2026")]["d"] <= 0:
        lab = "фрейминг"
    else:
        lab = "не ясно"
    o.append(f"\n**Verdict by PS-1199: {lab}** (ΔΣ 2025 w/o November > 0 on {nov_ok} of 3 bases; ΔΣ > 0 in every base-year: {allpos}).\n")
    o.append("\n## Months (three lines base → cell, removed vs expected, kept Δ)\n")
    o.extend(mon)
    o.append("\n## Removed / added setups, trade by trade (coin, entry date, exit kind + takes, $)\n")
    o.extend(lists)
    o.append("\n## Kept setups: why the deeper fills lose\n")
    o.extend(kept)
    open(f"{out}/micro.md", "w").write("\n".join(o) + "\n")
    print("\n".join(o[:40]))


if __name__ == "__main__":
    main(*sys.argv[1:])
