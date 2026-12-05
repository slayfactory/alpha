#!/usr/bin/env python3
"""TK-884: the candidate line K5 + night skip N + size ×1.5 of the 3-day-rise set S1 (+ repeat-coin R as an info cell), derived from the TK-878 / TK-881 / TK-882 trade files (Chronicle PS-1172, written before the cells).

  python3 report.py /data/tk878/batch /data/tk881/ctx /data/tk884/out/equity.csv > report.md        (srv; venv python with numpy; imports cells_report.py / t60_report.py of TK-863 and lib882.py of TK-882)

Cells: K0 (reference), K5 (TK-878 C5), K5+N, K5+S1, K5+N+S1 (the candidate line), K5+N+S1+R (info). No engine process: a cell is the K5 trade list with the night trades removed and the net of S1 / R trades × 1.5.
N = SIGNAL hour GMT+4 in 0..3 (the `s0004` column of TK-879). S1 = 13.5 <= m3 <= 33.8 (TK-881 ctx files). R = repeat coin, 30 d, on the line's own list incl. the 12.12.2025 warm-up trades (TK-882 R30). Size factor = 1.5 if S1 or R (no stacking).
Halves: A1 = 01.01-30.06, A2 = 01.07-24.11, F = 25.11-04.12 (observation), DEC = entry days 01.12-04.12. Money = engine net × 5 (500 $ margin). Rule: the line passes if in BOTH A1 and A2 ΔΣ > 0 vs K5 and dd(half) <= 1.2 × K5's.
"""
import csv
import datetime as dt
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
sys.path.insert(0, os.path.join(HERE, "..", "tk882"))
import cells_report as C  # noqa: E402  (ROOT from argv[1])
import lib882 as L  # noqa: E402

T = C.T
ROOT = C.ROOT
HALF = dict(C.HALF)
HALF["DEC"] = ("2026-12-01", "2026-12-04")
CTX = C.ARGV[2] if len(C.ARGV) > 2 else "/data/tk881/ctx"
EQ = C.ARGV[3] if len(C.ARGV) > 3 else ""
SIZE = 1.5
HOUR = 3_600_000
SEED = 884
TZ = dt.timezone(dt.timedelta(hours=4))
BASEW = [w for w, *_ in T.WIN]
MARGIN = 500.0


def when(ms):
    return dt.datetime.fromtimestamp(ms / 1000, TZ).strftime("%d.%m %H:%M")


def month(ms):
    return dt.datetime.fromtimestamp(ms / 1000, TZ).strftime("%Y-%m")


def ctx_rows():
    t = {}
    for w in BASEW + ["fwd"]:
        for r in csv.DictReader(open(f"{CTX}/ctx_{w}.csv")):
            t[(w, r["sym"], int(r["sig_ms"]))] = r
    return t


def night(r):
    """signal hour GMT+4 in 0..3 (= `s0004`); the absolute signal = window T0 + relative sig_ms."""
    sig = C.BASE[r["w"]] + r["sig"]
    return int(((sig + 4 * HOUR) // HOUR) % 24 < 4)


def night_entry(r):
    return int(((r["ent"] + 4 * HOUR) // HOUR) % 24 < 4)


def mk(rows, drop_night=False, s1=False, rep=False):
    out = []
    for r in rows:
        if drop_night and r["night"]:
            continue
        f = SIZE if ((s1 and r["s1"]) or (rep and r.get("rep"))) else 1.0
        out.append(dict(r, pnl=r["pnl"] * f, fac=f))
    return out


def pick(rows, h):
    if h == "DEC":
        return [r for r in rows if r["day"] >= "2026-12-01"]
    return [r for r in rows if h == "ALL" or r["half"] == h]


def st(rows, h):
    s, e = HALF[h]
    return C.stats(pick(rows, h), s, e)


def tot(rows, h="ALL"):
    return sum(r["pnl"] for r in pick(rows, h))


def short(s):
    return (f"{s['n']} | {s['tot']:+.1f} ({s['pct']:+.1f} %) | {s['sharpe']:.2f} | {s['dd']:.1f} ({s['dd'] / 5:.1f} %) | {s['win']}·{s['aw']:+.2f} | {s['nl']}·{s['al']:+.2f} | "
            f"{s['ns']}·{s['ss']:+.1f} | {s['gmax']:.0f}/{s['gmean']:.1f}/{s['gp90']:.0f} | {s['under']:.0f} % | {s['minday']:+.1f}")


def hyper_cdf(k, N, K, n):
    """P(X <= k): N trades, K stops among them, n drawn at random without replacement."""
    if n == 0:
        return 1.0
    return sum(math.comb(K, i) * math.comb(N - K, n - i) for i in range(0, min(k, K, n) + 1) if n - i <= N - K) / math.comb(N, n)


def boot_ci(delta, B=10000):
    n = len(delta)
    b = max(1, math.ceil(n ** (1 / 3)))
    k = math.ceil(n / b)
    rng = np.random.default_rng(SEED)
    st_ = rng.integers(0, n, size=(B, k))
    idx = (st_[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = delta[idx.reshape(B, -1)[:, :n]].sum(axis=1)
    lo, hi = np.percentile(sums, [2.5, 97.5])
    return lo, hi, b


def daily_exit(rows, start, end):
    """P&L by UTC EXIT day (the account changes when the trade closes), for the equity curve."""
    n = (T.ms(end) - T.ms(start)) // C.DAY + 1
    v = np.zeros(n)
    for r in rows:
        k = (r["ext"] - T.ms(start)) // C.DAY
        v[min(max(int(k), 0), n - 1)] += r["pnl"]
    return v


def compound(v):
    acc = MARGIN * np.cumprod(1.0 + v / MARGIN)
    peak = np.maximum.accumulate(np.concatenate([[MARGIN], acc]))[1:]
    return acc, float(((peak - acc) / peak).max() * 100), float(((peak - acc)).max())


def orders(cell):
    """stop distance per lot: stop fill vs lot entry fill (short-orders.csv of the cell), keyed (w, sym, sig_ms) -> list of (lot, nominal %, realised %)."""
    out = {}
    for w in BASEW + ["fwd"]:
        run = f"{ROOT}/{'fwd' if w == 'fwd' else 'hist/' + w}/{cell}"
        p = os.path.join(run, "short-orders.csv")
        if not os.path.exists(p):
            continue
        ent, sp, sf = {}, {}, {}
        for r in csv.DictReader(open(p)):
            k = (w, r["sym"], int(r["sig_ms"]))
            lot = int(r["lot"])
            if r["role"] in ("e1", "e2") and r["event"] == "fill":
                ent[(k, lot)] = int(r["px_e8"])
            elif r["role"] == "stop" and r["event"] == "place" and (k, lot) not in sp:
                sp[(k, lot)] = int(r["px_e8"])
            elif r["role"] == "stop" and r["event"] == "fill":
                sf[(k, lot)] = int(r["px_e8"])
        for (k, lot), fp in sf.items():
            if (k, lot) in ent:
                out.setdefault(k, []).append((lot, (sp.get((k, lot), 0) / ent[(k, lot)] - 1) * 100, (fp / ent[(k, lot)] - 1) * 100))
    return out


def peak_exposure(rows):
    ev = []
    for r in rows:
        f = r.get("fac", 1.0)
        ev.append((r["ent"], 1, f))
        ev.append((r["ext"], 0, -f))
    ev.sort()
    cur = peak = 0.0
    for _t, _, d in ev:
        cur += d
        peak = max(peak, cur)
    return peak


def open_count(rows, r):
    """max number of trades of `rows` open at the same time at any moment of r's life (r included)."""
    pts = sorted({r["ent"]} | {x["ent"] for x in rows if r["ent"] <= x["ent"] <= r["ext"]})
    return max(sum(1 for x in rows if x["ent"] <= t <= x["ext"]) for t in pts)


def main():
    ctx = ctx_rows()
    k0 = C.load_cell("c0")
    main5, warm5 = L.cell_rows("c5")
    k5 = main5
    for rows in (k0, main5, warm5):
        for r in rows:
            r["night"] = night(r)
            r["s1"] = int(ctx.get(r["key"], {}).get("s1", "") == "1")
    # R on the line's own list (after N)
    ln_main = [dict(r) for r in k5 if not r["night"]]
    ln_warm = [dict(r) for r in warm5 if not r["night"]]
    L.add_flags(ln_main, ln_warm)
    rep = {r["key"]: not r["first_30"] for r in ln_main}
    for r in k5:
        r["rep"] = rep.get(r["key"], False)
    k5d = {r["key"]: r for r in k5}
    k0d = {r["key"]: r for r in k0}

    cells = {
        "K0": mk(k0),
        "K5": mk(k5),
        "K5+N": mk(k5, drop_night=True),
        "K5+S1": mk(k5, s1=True),
        "K5+N+S1 (line)": mk(k5, drop_night=True, s1=True),
        "K5+N+S1+R (info)": mk(k5, drop_night=True, s1=True, rep=True),
    }
    LINE, RINFO = "K5+N+S1 (line)", "K5+N+S1+R (info)"
    print("# TK-884 run report (derived cells, PS-1172)\n")

    # ---------- gates
    print("## Gates\n")
    idx = __import__("json").load(open(T.IDX))
    cc = {k: i for i, k in enumerate(idx["cols"])}
    page = {(t[cc["sym"]], t[cc["entry_ms"]]): t[cc["pnl"]] * T.SCALE for t in idx["trades"]}
    page = {k: v for k, v in page.items() if T.day_of(k[1]) <= C.LAST}
    mine = {(r["sym"], r["ent"]): r["pnl"] for r in k0}
    md = max((abs(mine[k] - page[k]) for k in page if k in mine), default=0)
    print(f"- K0 vs the page «База 2,5 % · плечо 5»: page {len(page)}, K0 {len(mine)}, missing {sum(k not in mine for k in page)}, extra {sum(k not in page for k in mine)}, max |Δ$| {md:.2e}, Σ K0 {sum(mine.values()):+.3f}")
    sub = all(k in k0d for k in k5d)
    same = all(abs(k5d[k]["pnl"] - k0d[k]["pnl"]) < 1e-9 for k in k5d if k in k0d)
    print(f"- K5 = TK-878 C5: {len(k5)} trades, Σ {sum(r['pnl'] for r in k5):+.3f} $ (TK-878: 360, +1 087,8); every K5 trade is a K0 trade: {sub}; the same net in both: {same}")
    n0 = sum(r["night"] for r in k0)
    n0e = sum(night_entry(r) for r in k0)
    n5 = sum(r["night"] for r in k5)
    n5e = sum(night_entry(r) for r in k5)
    both0 = sum(r["night"] and night_entry(r) for r in k0)
    print(f"- N set: signal hour GMT+4 in 0..3 → K0 {n0} trades (TK-879: 37), K5 {n5}; by ENTRY hour (descriptive): K0 {n0e} (both definitions {both0}), K5 {n5e}")
    for nm, ref, key in (("K0", k0, "c0"), ("K5", k5, "c5")):
        dd = tot([r for r in ref if r["night"]], "ALL")
        print(f"- N on {nm}: Σ of the night trades {dd:+.1f} $ ({sum(r['night'] for r in ref)} trades)")
    # exactness of the removal: no cell Σ identity violated, and slot gate
    ok = True
    s5 = sum(r["pnl"] for r in k5)
    sn = sum(r["pnl"] for r in k5 if r["night"])
    s1n = sum(r["pnl"] for r in k5 if r["s1"] and not r["night"])
    s1a = sum(r["pnl"] for r in k5 if r["s1"])
    got = {c: sum(r["pnl"] for r in cells[c]) for c in cells}
    exp = {"K5+N": s5 - sn, "K5+S1": s5 + 0.5 * s1a, LINE: s5 - sn + 0.5 * s1n}
    for c, e in exp.items():
        ok = ok and abs(got[c] - e) < 1e-6
        print(f"- cell Σ identity {c}: {got[c]:+.6f} vs {e:+.6f} (|Δ| {abs(got[c] - e):.1e})")
    nz = [(r, open_count(k5, r)) for r in k5 if r["night"]]
    full = [(r, c) for r, c in nz if c >= 3]
    print(f"- slot gate (p = 3): K5 night trades {len(nz)}, max trades open at once during their life (incl. itself): " + ", ".join(f"{c}×{sum(1 for _, x in nz if x == c)}" for c in sorted({x for _, x in nz})))
    print("  trades that saw all 3 slots in use (removal could have let another candidate in): " + (", ".join(f"{r['sym'][:-4]} {when(r['ent'])} {r['pnl']:+.1f}" for r, c in full) if full else "none"))
    print(f"- features: K5 trades with undefined m3 (never sized): {sum(not ctx.get(r['key'], {}).get('m3') for r in k5)}")

    # ---------- sets
    print("\n## Sets and overlap\n")
    s1k5 = [r for r in k5 if r["s1"]]
    s1k0 = [r for r in k0 if r["s1"]]
    for nm, ref in (("K0", k0), ("K5", k5)):
        n_ = [r for r in ref if r["night"]]
        s_ = [r for r in ref if r["s1"]]
        ov = [r for r in ref if r["night"] and r["s1"]]
        print(f"- {nm}: N {len(n_)} trades (Σ {sum(r['pnl'] for r in n_):+.1f}), S1 {len(s_)} (Σ {sum(r['pnl'] for r in s_):+.1f}), N ∩ S1 {len(ov)} trades (Σ ×1 {sum(r['pnl'] for r in ov):+.1f}, stops {sum(r['kind'] == 'stop' for r in ov)}): "
              + (", ".join(f"{r['sym'][:-4]} {when(r['ent'])} {r['kind']} {r['pnl']:+.1f}" for r in ov) if ov else "none")
              + f"; S1 set after N: {len(s_) - len(ov)} trades")
    rr = [r for r in k5 if r["rep"]]
    print(f"- R (30 d, the line's own list after N): {len(rr)} trades on K5 (TK-882 on the K5 list: 99); R ∩ S1 {sum(r['s1'] for r in rr)}; sized by S1 or R {sum(1 for r in k5 if not r['night'] and (r['s1'] or r['rep']))}")

    # ---------- cells
    print("\n## Cells (lev 5; % of the 500 $ margin; dd = max drawdown of the closed-trade curve; re-high max/mean/p90 days; worst day $)\n")
    stt = {}
    for h in ("A1", "A2", "F", "ALL", "DEC"):
        print(f"\n### {h} ({HALF[h][0]} … {HALF[h][1]})\n\n| cell | n | Σ $ (% of 500 $ margin) | Sharpe | dd $ (% of 500 $ margin) | wins n·avg | losses n·avg | stops n·Σ | re-high max/mean/p90 | under water | worst day |\n|---|---|---|---|---|---|---|---|---|---|---|")
        for c in cells:
            stt[(c, h)] = st(cells[c], h)
            print(f"| {c} | {short(stt[(c, h)])} |")
    print("\n### Compounding (100 % reinvest, by exit day; account 500 $, ALL 01.01–04.12)\n\n| cell | final account $ | return % | max dd % of the account | max dd $ of the account |\n|---|---|---|---|---|")
    comp = {}
    for c in cells:
        v = daily_exit(cells[c], HALF["ALL"][0], HALF["ALL"][1])
        acc, ddp, ddd = compound(v)
        comp[c] = acc
        print(f"| {c} | {acc[-1]:.0f} | {(acc[-1] / MARGIN - 1) * 100:+.0f} % | {ddp:.1f} % | {ddd:.0f} |")

    # ---------- rule + increments
    print("\n## Rule (PS-1172: in BOTH A1 and A2: ΔΣ > 0 vs the reference AND dd of the half ≤ 1,2 × the reference's; only the line vs K5 is the verdict, the rest are increments)\n")
    print("| cell | reference | half | ΔΣ $ | day-block 95 % CI of ΔΣ | dd $ cell (ref) | dd limit | pass | F ΔΣ | Dec ΔΣ |\n|---|---|---|---|---|---|---|---|---|---|")
    pairs = [(LINE, "K5", "VERDICT"), ("K5+N", "K5", "N on K5"), ("K5+S1", "K5", "S1 on K5"), (LINE, "K5+S1", "N on top of K5+S1"),
             (LINE, "K5+N", "S1 on top of K5+N"), (RINFO, LINE, "R on top of the line (info)"), (LINE, "K0", "line vs K0 (reference)")]
    verdict = {}
    for c, ref, tag in pairs:
        ok = True
        for h in ("A1", "A2"):
            a = stt[(c, h)]["tot"] - stt[(ref, h)]["tot"]
            lim = 1.2 * stt[(ref, h)]["dd"]
            o = a > 0 and stt[(c, h)]["dd"] <= lim + C.EPS
            ok = ok and o
            f = stt[(c, "F")]["tot"] - stt[(ref, "F")]["tot"]
            d = stt[(c, "DEC")]["tot"] - stt[(ref, "DEC")]["tot"]
            s0, e0 = HALF[h]
            d1 = C.daily(pick(cells[c], h), s0, e0) - C.daily(pick(cells[ref], h), s0, e0)
            lo, hi, b = boot_ci(d1)
            print(f"| {c} [{tag}] | {ref} | {h} | {a:+.1f} | [{lo:+.1f}; {hi:+.1f}] | {stt[(c, h)]['dd']:.1f} ({stt[(ref, h)]['dd']:.1f}) | {lim:.1f} | {'yes' if o else 'no'} | {f:+.1f} | {d:+.1f} |")
        verdict[(c, ref)] = ok
        d_all = stt[(c, "ALL")]["tot"] - stt[(ref, "ALL")]["tot"]
        print(f"| {c} [{tag}] | {ref} | ALL | {d_all:+.1f} | | {stt[(c, 'ALL')]['dd']:.1f} ({stt[(ref, 'ALL')]['dd']:.1f}) | | **{'PASS' if ok else 'FAIL'}** | | |")
    print("\nVerdict by the rule — the candidate line K5+N+S1 vs K5: **" + ("PASS" if verdict[(LINE, "K5")] else "FAIL") + "**")

    # ---------- N: stop enrichment (owner 05.12)
    print("\n## N: stop enrichment (stops cut as % of all stops vs trades cut as % of all trades; non-stop trades removed)\n")
    print("| ref | scope | trades n | cut n (%) | stops K | stops cut k (% of stops) | enrichment | P(X ≥ k) | non-stop removed n · Σ $ · mean | non-stop kept mean | win rate cut / kept |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for nm, ref in (("K0", k0), ("K5", k5)):
        for h in ("A1", "A2", "ALL"):
            sub_ = [r for r in ref if h == "ALL" or r["half"] == h]
            cut = [r for r in sub_ if r["night"]]
            keep = [r for r in sub_ if not r["night"]]
            N_, K_ = len(sub_), sum(r["kind"] == "stop" for r in sub_)
            n_, k_ = len(cut), sum(r["kind"] == "stop" for r in cut)
            pge = 1 - hyper_cdf(k_ - 1, N_, K_, n_) if k_ > 0 else 1.0
            ns_c = [r["pnl"] for r in cut if r["kind"] != "stop"]
            ns_k = [r["pnl"] for r in keep if r["kind"] != "stop"]
            wr_c = sum(r["pnl"] > 0 for r in cut) / len(cut) * 100 if cut else float("nan")
            wr_k = sum(r["pnl"] > 0 for r in keep) / len(keep) * 100 if keep else float("nan")
            enr = (k_ / K_) / (n_ / N_) if K_ and n_ else float("nan")
            print(f"| {nm} | {h} | {N_} | {n_} ({n_ / N_ * 100:.1f} %) | {K_} | {k_} ({k_ / K_ * 100:.1f} %) | {enr:.2f}× | {pge:.3f} | {len(ns_c)} · {sum(ns_c):+.1f} · {np.mean(ns_c) if ns_c else float('nan'):+.2f} | {np.mean(ns_k):+.2f} | {wr_c:.0f} % / {wr_k:.0f} % |")
    cutk5 = sorted((r for r in k5 if r["night"]), key=lambda r: -abs(r["pnl"]))[:6]
    print("\n- Largest K5 night trades removed (Σ of N on K5 " + f"{sum(r['pnl'] for r in k5 if r['night']):+.1f}" + "): " + ", ".join(f"{r['sym'][:-4]} {when(r['ent'])} {r['half']} {r['kind']} {r['pnl']:+.1f}" for r in cutk5))
    by = {}
    for r in k5:
        if r["night"]:
            by[month(r["ent"])] = by.get(month(r["ent"]), 0.0) + r["pnl"]
    print("- K5 night Σ by month: " + ", ".join(f"{m} {v:+.1f}" for m, v in sorted(by.items())))

    # ---------- risk
    print("\n## Risk of the ×1,5 trades in the line (owner: risk first)\n")
    od = orders("c0")
    line = cells[LINE]
    sized = [r for r in line if r["fac"] > 1]
    stp = [r for r in sized if r["kind"] == "stop"]
    los = [r for r in sized if r["pnl"] < 0]
    print(f"- ×1,5 trades in the line: {len(sized)} (S1 after N), stops {len(stp)}: " + (", ".join(f"{r['sym'][:-4]} {when(r['ent'])} {r['half']} {r['pnl']:+.1f} $ ({r['pnl'] / 5:+.1f} %)" for r in stp) if stp else "none"))
    if stp:
        m = [r["pnl"] for r in stp]
        print(f"- loss per stop at ×1,5: mean {np.mean(m):+.1f} $ ({np.mean(m) / 5:+.1f} % of 500 $), worst {min(m):+.1f} $ ({min(m) / 5:+.1f} %); the same trades at ×1: mean {np.mean(m) / SIZE:+.1f}, worst {min(m) / SIZE:+.1f} $")
    if los:
        print(f"- worst loss of ANY ×1,5 trade (stop or not): {min(r['pnl'] for r in los):+.1f} $ ({min(r['pnl'] for r in los) / 5:+.1f} %); losing ×1,5 trades {len(los)}, mean {np.mean([r['pnl'] for r in los]):+.1f} $")
    allstops = [r for r in line if r["kind"] == "stop"]
    print(f"- all stops of the line: {len(allstops)}, Σ {sum(r['pnl'] for r in allstops):+.1f} $, worst {min(r['pnl'] for r in allstops):+.1f} $ ({min(r['pnl'] for r in allstops) / 5:+.1f} %) = {min(allstops, key=lambda r: r['pnl'])['sym'][:-4]} {when(min(allstops, key=lambda r: r['pnl'])['ent'])}")
    dist = [(d, nm) for r in sized for (_, nm, d) in od.get(r["key"], [])]
    nom = [nm for _d, nm in dist]
    dd_ = [d for d, _ in dist]
    print(f"- realised stop distance per STOPPED lot of the ×1,5 trades: {len(dd_)} lots, max {max(dd_) if dd_ else float('nan'):.2f} % (nominal {max(nom) if nom else float('nan'):.2f} %), lots above the 3 % cap of TK-858: {sum(d > 3 for d in dd_)}")
    allst = [d for r in k0 if r["kind"] == "stop" for (_, _, d) in od.get(r["key"], [])]
    print(f"- reference: all {sum(r['kind'] == 'stop' for r in k0)} stop trades of K0 ({len(allst)} stopped lots): max {max(allst):.2f} %, above the cap {sum(d > 3 for d in allst)}")
    print(f"- peak simultaneous exposure (Σ size × 500 $ margin, p = 3): line {peak_exposure(line) * 500:.0f} $, K5 {peak_exposure(cells['K5']) * 500:.0f} $, K0 {peak_exposure(cells['K0']) * 500:.0f} $; worst day line {stt[(LINE, 'ALL')]['minday']:+.1f} $, K5 {stt[('K5', 'ALL')]['minday']:+.1f}, K0 {stt[('K0', 'ALL')]['minday']:+.1f}")
    print(f"- liquidation (TK-860): ×1,5 with the margin held at 500 $ → lev_eff 7,5 → ≈ 12,8 % / 10,8 % (MMR 0,5 / 2,5 %) against a 2,5 % stop; scaled to 750 $ → lev 5 → 20 % − MMR")
    print("\n## Σ without the best trade (ALL)\n")
    print("- " + "; ".join(f"{c} {sum(r['pnl'] for r in cells[c]) - max(r['pnl'] for r in cells[c]):+.1f}" for c in cells))
    print("\n## By month: line vs K5 vs K0 (Σ $)\n\n| month | K0 | K5 | K5+N | K5+S1 | line | line − K5 |\n|---|---|---|---|---|---|---|")
    months = sorted({month(r["ent"]) for r in k0})
    for m in months:
        vals = {c: sum(r["pnl"] for r in cells[c] if month(r["ent"]) == m) for c in ("K0", "K5", "K5+N", "K5+S1", LINE)}
        print(f"| {m} | {vals['K0']:+.1f} | {vals['K5']:+.1f} | {vals['K5+N']:+.1f} | {vals['K5+S1']:+.1f} | {vals[LINE]:+.1f} | {vals[LINE] - vals['K5']:+.1f} |")
    print("\n## Worst days and trades (ALL)\n")
    for c in ("K0", "K5", LINE):
        by_ = {}
        for r in cells[c]:
            by_[r["day"]] = by_.get(r["day"], 0.0) + r["pnl"]
        wd = sorted(by_.items(), key=lambda kv: kv[1])[:5]
        wt = sorted(cells[c], key=lambda r: r["pnl"])[:5]
        print(f"- **{c}** worst days: " + ", ".join(f"{d[5:]} {v:+.1f}" for d, v in wd) + "; worst trades: " + ", ".join(f"{r['sym'][:-4]} {when(r['ent'])} {r['kind']} {r['pnl']:+.1f}" for r in wt))
    # p = 1 reference (п. 44; not part of the rule): D5 = TK-878 one position at a time. S1 is exact (size does not change entries); N by removal is a MODEL here (a freed slot could admit a later candidate).
    if os.path.isdir(f"{ROOT}/fwd/d5"):
        d5 = C.load_cell("d5")
        for r in d5:
            r["night"] = night(r)
            r["s1"] = int(ctx.get(r["key"], {}).get("s1", "") == "1")
        dc = {"D5": mk(d5), "D5+N (removal, model)": mk(d5, drop_night=True), "D5+S1": mk(d5, s1=True), "D5+N+S1 (model)": mk(d5, drop_night=True, s1=True)}
        print("\n## Reference p = 1 (п. 44, not part of the rule): TK-878 D5 = K5 with one position at a time\n\n| cell | n | Σ $ | Sharpe | dd $ | ΔΣ A1 / A2 vs D5 | dd A1 / A2 |\n|---|---|---|---|---|---|---|")
        for c, rr_ in dc.items():
            sa = st(rr_, "ALL")
            print(f"| {c} | {sa['n']} | {sa['tot']:+.1f} | {sa['sharpe']:.2f} | {sa['dd']:.1f} | " + " / ".join(f"{st(rr_, h)['tot'] - st(dc['D5'], h)['tot']:+.1f}" for h in ("A1", "A2"))
                  + f" | {st(rr_, 'A1')['dd']:.1f} / {st(rr_, 'A2')['dd']:.1f} |")
    print("\nTrial counter: ≈ 497 looked at before + 4 new cells (K5+N, K5+S1, K5+N+S1, K5+N+S1+R); every piece was found on these months.")
    # ---------- equity series
    if EQ:
        os.makedirs(os.path.dirname(EQ), exist_ok=True)
        s0, e0 = HALF["ALL"]
        days = [(dt.date.fromisoformat(s0) + dt.timedelta(days=i)).isoformat() for i in range((T.ms(e0) - T.ms(s0)) // C.DAY + 1)]
        cols = {c: daily_exit(cells[c], s0, e0) for c in cells}
        with open(EQ, "w", newline="") as fh:
            w = csv.writer(fh)
            w.writerow(["day"] + list(cells))
            for i, d in enumerate(days):
                w.writerow([d] + [f"{cols[c][i]:.6f}" for c in cells])


if __name__ == "__main__":
    main()
