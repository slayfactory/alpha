#!/usr/bin/env python3
"""TK-881: report of the pre-registered size-up cells (Chronicle PS-1170): size ×1.5 of S1 (3-day rise band), S2 (3-day range top 15 %), S3 (TK-866 H4) on K0 = TK-878 C0 and K5 = TK-878 C5 (H3 + fu).

  python3 report.py /data/tk878/batch /data/tk881/ctx [critic rg3.csv] > report.md            (srv; venv python with numpy; imports cells_report.py / t60_report.py of TK-863)

A size cell = the K0 / K5 trade list with the net of the flagged trades × 1.5 (derived exactly, no engine process: a size-up does not change entries or exits). Halves: A1 = m01–m06 (01.01–30.06), A2 = wa wb wc n1 (01.07–24.11), F = 25.11–04.12
(observation only); December = entry days 01.12–04.12. Money = engine net × 5 (500 $ margin, 2 500 $ position).
Rule (PS-1170): a size cell passes against its reference only if, in BOTH A1 and A2: ΔΣ $ > 0 AND max drawdown $ of the half ≤ 1.2 × the reference's of the same half.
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
import cells_report as C  # noqa: E402  (ROOT from argv[1])

T = C.T
ROOT = C.ROOT
HALF = dict(C.HALF)
CTX = sys.argv[2] if len(sys.argv) > 2 else "/data/tk881/ctx"
CRIT = sys.argv[3] if len(sys.argv) > 3 else "/tmp/tk880b/rg3.csv"
HALF["DEC"] = ("2026-12-01", "2026-12-04")
SIZE = 1.5
SD = {"S1": "S1 m3 13,5…33,8 %", "S2": "S2 rg3 ≥ 83,4 %", "S3": "S3 H4 calm coin lagging BTC"}
SK = {"S1": "s1", "S2": "s2", "S3": "s3"}
TZ = dt.timezone(dt.timedelta(hours=4))
SEED = 881


def when(ms):
    return dt.datetime.fromtimestamp(ms / 1000, TZ).strftime("%d.%m %H:%M")


def month(ms):
    return dt.datetime.fromtimestamp(ms / 1000, TZ).strftime("%Y-%m")


def ctx_rows():
    t = {}
    for w in BASEW + ["fwd"]:
        p = f"{CTX}/ctx_{w}.csv"
        for r in csv.DictReader(open(p)):
            t[(w, r["sym"], int(r["sig_ms"]))] = r
    return t


BASEW = [w for w, *_ in T.WIN]


def flag(ctx, r, s):
    f = ctx.get(r["key"], {}).get(SK[s], "")
    return f == "1"


def sized(rows, ctx, s):
    return [dict(r, pnl=r["pnl"] * (SIZE if flag(ctx, r, s) else 1.0), fac=SIZE if flag(ctx, r, s) else 1.0) for r in rows]


def pick(rows, h):
    if h == "DEC":
        return [r for r in rows if r["day"] >= "2026-12-01"]
    return [r for r in rows if h == "ALL" or r["half"] == h]


def st(rows, h):
    s, e = HALF[h]
    return C.stats(pick(rows, h), s, e)


def short(s):
    return (f"{s['n']} | {s['tot']:+.1f} ({s['pct']:+.1f} %) | {s['sharpe']:.2f} | {s['dd']:.1f} ({s['dd'] / 5:.1f} %) | {s['win']}·{s['aw']:+.2f} | {s['nl']}·{s['al']:+.2f} | "
            f"{s['ns']}·{s['ss']:+.1f} | {s['gmax']:.0f}/{s['gmean']:.1f}/{s['gp90']:.0f} | {s['under']:.0f} % | {s['minday']:+.1f}")


def hyper_cdf(k, N, K, n):
    """P(X <= k): N trades, K stops among them, n drawn at random without replacement."""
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


def perm_p(ref, set_sum, n, B=20000):
    """P(random n-subset of the reference trades has a Σ ≥ the set's Σ)."""
    rng = np.random.default_rng(SEED)
    a = np.array(ref)
    if n == 0 or n > len(a):
        return float("nan")
    cnt = 0
    for _ in range(B):
        if a[rng.choice(len(a), n, replace=False)].sum() >= set_sum:
            cnt += 1
    return (cnt + 1) / (B + 1)


def mech(rr):
    n = len(rr)
    if n == 0:
        return None
    stops = [r for r in rr if r["kind"] == "stop"]
    ns = [r for r in rr if r["kind"] != "stop"]
    wins = [r for r in rr if r["pnl"] > 0]
    p = len(stops) / n
    ms = sum(r["pnl"] for r in stops) / len(stops) if stops else 0.0
    mn = sum(r["pnl"] for r in ns) / len(ns) if ns else 0.0
    return dict(n=n, ns=len(stops), p=p, ms=ms, mn=mn, mean=sum(r["pnl"] for r in rr) / n, nw=len(wins), aw=sum(r["pnl"] for r in wins) / len(wins) if wins else 0.0, tot=sum(r["pnl"] for r in rr))


def decomp(s, r):
    """exact split of mean_set − mean_rest: stop-rate, stop-size, non-stop effects."""
    a = (s["p"] - r["p"]) * (r["ms"] - r["mn"])
    b = s["p"] * (s["ms"] - r["ms"])
    c = (1 - s["p"]) * (s["mn"] - r["mn"])
    return a, b, c


def orders(cell):
    """stop distance per lot: stop fill vs lot entry fill (short-orders.csv of the cell), keyed (w, sym, level, sig_ms) -> list of (lot, nominal %, realised %)."""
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
    at = 0
    for t, _, d in ev:
        cur += d
        if cur > peak + 1e-9:
            peak, at = cur, t
    return peak, at


def main():
    ctx = ctx_rows()
    rows = {c: C.load_cell(c) for c in ("c0", "c5")}
    k0 = {r["key"]: r for r in rows["c0"]}
    k5 = {r["key"]: r for r in rows["c5"]}
    print("# TK-881 run report (derived size cells, PS-1170)\n")
    # ---------- gates
    print("## Gates\n")
    bad = []
    for w, *_ in T.WIN:
        a, b = f"{ROOT}/hist/{w}/c0/short-trades.csv", f"/data/tk861/b25/hist/{w}/b25/short-trades.csv"
        if open(a, "rb").read() != open(b, "rb").read():
            bad.append(w)
    print(f"- K0 = `/data/tk861/b25` byte-equal: {len(T.WIN) - len(bad)} of {len(T.WIN)} hist windows" + (f" (DIFFER: {bad})" if bad else ""))
    idx = __import__("json").load(open(T.IDX))
    cc = {k: i for i, k in enumerate(idx["cols"])}
    page = {(t[cc["sym"]], t[cc["entry_ms"]]): t[cc["pnl"]] * T.SCALE for t in idx["trades"]}
    page = {k: v for k, v in page.items() if T.day_of(k[1]) <= C.LAST}
    mine = {(r["sym"], r["ent"]): r["pnl"] for r in rows["c0"]}
    md = max((abs(mine[k] - page[k]) for k in page if k in mine), default=0)
    print(f"- K0 vs the page «База 2,5 % · плечо 5»: page {len(page)}, K0 {len(mine)}, missing {sum(k not in mine for k in page)}, extra {sum(k not in page for k in mine)}, max |Δ$| {md:.2e}, Σ K0 {sum(mine.values()):+.3f}")
    s5 = sum(r["pnl"] for r in rows["c5"])
    sub = all(k in k0 for k in k5)
    same = all(abs(k5[k]["pnl"] - k0[k]["pnl"]) < 1e-9 for k in k5 if k in k0)
    print(f"- K5 = TK-878 C5: {len(k5)} trades, Σ {s5:+.1f} $ (TK-878: 360, +1 087,8); every K5 trade is a K0 trade: {sub}; the same net in both: {same}; K5 trades not in K0: {sum(k not in k0 for k in k5)}")
    print(f"- features: candidates with undefined m3 / rg3 among K0 trades: {sum(not ctx.get(k, {}).get('m3') for k in k0)}; among K5: {sum(not ctx.get(k, {}).get('m3') for k in k5)}; undefined natr30 / res_n: {sum(not (ctx.get(k, {}).get('natr30') and ctx.get(k, {}).get('res_n')) for k in k0)}; look-ahead gate (`Bars.cut`): see ctx.log (0 mismatches expected)")
    crit = {}
    if os.path.exists(CRIT):
        for r in csv.DictReader(open(CRIT)):
            if r["m3"] and r["rg3"]:
                crit[(r["sym"], int(float(r["sig"])))] = (float(r["m3"]), float(r["rg3"]))
        base = {w: int(dt.datetime.fromisoformat(t0).replace(tzinfo=dt.timezone.utc).timestamp() * 1000) for w, t0, *_ in T.WIN}
        base["fwd"] = int(dt.datetime.fromisoformat(T.FWD_T0).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
        for nm, ref in (("K0", k0), ("K5", k5)):
            for s, fn in (("S1", lambda m3, rg: 13.5 <= m3 <= 33.8), ("S2", lambda m3, rg: rg >= 83.4)):
                mi = {k for k in ref if flag(ctx, ref[k], s)}
                ci = {k for k in ref if (k[1], base[k[0]] + k[2]) in crit and fn(*crit[(k[1], base[k[0]] + k[2])])}
                print(f"- flagged set {s} on {nm}: cache features {len(mi)} trades, critic's chart features {len(ci)}, both {len(mi & ci)}, only cache {len(mi - ci)}, only critic {len(ci - mi)}")
    for nm, ref in (("K0", k0), ("K5", k5)):
        print(f"- S3 on {nm}: {sum(flag(ctx, ref[k], 'S3') for k in ref)} trades (critic on K5: 43)")
    sets = {}
    cells = {"K0": rows["c0"], "K5": rows["c5"]}
    for ref in ("K0", "K5"):
        for s in SD:
            cells[f"{ref}·{s}"] = sized(rows["c0" if ref == "K0" else "c5"], ctx, s)
    for ref in ("K0", "K5"):
        for s in SD:
            d = sum(r["pnl"] for r in cells[f"{ref}·{s}"]) - sum(r["pnl"] for r in cells[ref])
            ss = sum(r["pnl"] for r in cells[ref] if flag(ctx, r, s))
            assert abs(d - 0.5 * ss) < 1e-6, (ref, s, d, ss)
    print("- size cell Σ = K Σ + 0,5 × Σ of the flagged set, to 1e-6 $: OK for all six cells\n")

    # ---------- cell table
    print("## Cells (lev 5; % of the 500 $ margin; dd = max drawdown of the closed-trade curve; re-high max/mean/p90 days; worst day $)\n")
    stt = {}
    for h in ("A1", "A2", "F", "ALL", "DEC"):
        print(f"\n### {h} ({HALF[h][0]} … {HALF[h][1]})\n\n| cell | n | Σ $ (% of 500 $ margin) | Sharpe | dd $ (% of 500 $ margin) | wins n·avg | losses n·avg | stops n·Σ | re-high | under water | worst day |\n|---|---|---|---|---|---|---|---|---|---|---|")
        for c in cells:
            stt[(c, h)] = st(cells[c], h)
            print(f"| {c} | {short(stt[(c, h)])} |")
    # ---------- rule
    print("\n## Rule (PS-1170: in BOTH A1 and A2: ΔΣ > 0 AND dd of the half ≤ 1,2 × the reference's)\n\n| size cell | reference | half | ΔΣ $ | dd $ (ref) | pass | F ΔΣ | Dec ΔΣ |\n|---|---|---|---|---|---|---|---|")
    verdict = {}
    for ref in ("K0", "K5"):
        for s in SD:
            c = f"{ref}·{s}"
            ok = True
            for h in ("A1", "A2"):
                a = stt[(c, h)]["tot"] - stt[(ref, h)]["tot"]
                o = a > 0 and stt[(c, h)]["dd"] <= 1.2 * stt[(ref, h)]["dd"] + C.EPS
                ok = ok and o
                f = stt[(c, "F")]["tot"] - stt[(ref, "F")]["tot"]
                d = stt[(c, "DEC")]["tot"] - stt[(ref, "DEC")]["tot"]
                print(f"| {c} | {ref} | {h} | {a:+.1f} | {stt[(c, h)]['dd']:.1f} ({stt[(ref, h)]['dd']:.1f}) | {'yes' if o else 'no'} | {f:+.1f} | {d:+.1f} |")
            verdict[c] = ok
    print("\nVerdict by the rule: " + "; ".join(f"{c} {'PASS' if v else 'FAIL'}" for c, v in verdict.items()))

    # ---------- sets, mechanism
    print("\n## The sized sets: set vs the rest of the reference (per half; stop = kind stop; $ at ×1)\n")
    print("| size-up | ref | scope | set n | set stops | set Σ $ | set $/trade | rest n | rest stops | rest $/trade | set wins n·avg | rest wins n·avg | win rate set / rest | set stop rate / rest | mean stop set / rest | mean non-stop set / rest | Δ$/trade = stop-rate + stop-size + non-stop effect |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for ref in ("K0", "K5"):
        base = rows["c0" if ref == "K0" else "c5"]
        for s in SD:
            for h in ("A1", "A2", "F", "ALL"):
                sub_ = [r for r in base if h == "ALL" or r["half"] == h]
                ss = [r for r in sub_ if flag(ctx, r, s)]
                rr = [r for r in sub_ if not flag(ctx, r, s)]
                a, b = mech(ss), mech(rr)
                if not a or not b:
                    print(f"| {s} | {ref} | {h} | {len(ss)} | | | | {len(rr)} | | | | | | | | | |")
                    continue
                e = decomp(a, b)
                print(f"| {s} | {ref} | {h} | {a['n']} | {a['ns']} | {a['tot']:+.1f} | {a['mean']:+.2f} | {b['n']} | {b['ns']} | {b['mean']:+.2f} | {a['nw']}·{a['aw']:+.2f} | {b['nw']}·{b['aw']:+.2f} | {a['nw'] / a['n'] * 100:.0f} % / {b['nw'] / b['n'] * 100:.0f} % | "
                      f"{a['p'] * 100:.1f} % / {b['p'] * 100:.1f} % | {a['ms']:+.1f} / {b['ms']:+.1f} | {a['mn']:+.2f} / {b['mn']:+.2f} | {a['mean'] - b['mean']:+.2f} = {e[0]:+.2f} + {e[1]:+.2f} + {e[2]:+.2f} |")
    print("\n## Yardstick: excess over random sizing, permutation p, stop enrichment (hypergeometric P(X ≤ k)), day-block CI of ΔΣ\n")
    print("| size-up | ref | scope | ΔΣ $ (= 0,5 × set Σ) | random expectation 0,5·n·mean_ref | excess over random | permutation p (Σ_set) | stops in set k of K, P(X ≤ k) | ΔΣ day-block 95 % CI |\n|---|---|---|---|---|---|---|---|---|")
    for ref in ("K0", "K5"):
        base = rows["c0" if ref == "K0" else "c5"]
        for s in SD:
            for h in ("A1", "A2", "ALL"):
                sub_ = [r for r in base if h == "ALL" or r["half"] == h]
                ss = [r for r in sub_ if flag(ctx, r, s)]
                n = len(ss)
                tot = sum(r["pnl"] for r in ss)
                mean = sum(r["pnl"] for r in sub_) / len(sub_)
                N, K = len(sub_), sum(r["kind"] == "stop" for r in sub_)
                k = sum(r["kind"] == "stop" for r in ss)
                p = perm_p([r["pnl"] for r in sub_], tot, n)
                hp = hyper_cdf(k, N, K, n) if n else float("nan")
                if h == "ALL":
                    ci = "—"
                else:
                    s0, e0 = HALF[h]
                    d1 = C.daily(sized(sub_, ctx, s), s0, e0) - C.daily(sub_, s0, e0)
                    lo, hi, b = boot_ci(d1)
                    ci = f"[{lo:+.1f}; {hi:+.1f}] (block {b})"
                print(f"| {s} | {ref} | {h} | {0.5 * tot:+.1f} | {0.5 * n * mean:+.1f} | {0.5 * tot - 0.5 * n * mean:+.1f} | {p:.4f} | {k} of {K}, {hp:.4f} | {ci} |")
    print("\n### Set by coin and by month (K5, ×1 $; coin share of the set Σ)\n")
    for s in SD:
        ss = [r for r in rows["c5"] if flag(ctx, r, s)]
        tot = sum(r["pnl"] for r in ss)
        by = {}
        for r in ss:
            b = by.setdefault(r["sym"][:-4], [0, 0.0, 0])
            b[0] += 1
            b[1] += r["pnl"]
            b[2] += r["kind"] == "stop"
        top = sorted(by.items(), key=lambda kv: -kv[1][1])[:5]
        mon = {}
        for r in ss:
            mon[month(r["ent"])] = mon.get(month(r["ent"]), 0.0) + r["pnl"]
        print(f"- **{s}** {len(ss)} trades, {len(by)} coins, Σ {tot:+.1f}; top coins (n·Σ·stops, share of Σ): " + ", ".join(f"{k} {v[0]}·{v[1]:+.1f}·{v[2]} ({v[1] / tot * 100:.0f} %)" for k, v in top)
              + f"; Σ without the best coin {tot - top[0][1][1]:+.1f}; by month: " + ", ".join(f"{m} {v:+.1f}" for m, v in sorted(mon.items())))
    # ---------- risk
    print("\n## Risk of the ×1,5 trades (owner: risk first)\n")
    od = orders("c0")
    ft = C.ftab_rows()
    print("| size-up | ref | set n | stops n (×1,5) | loss per stop $ (% of 500 $ margin): mean / worst, ×1,5 | the same at ×1 | max dd $ (%) cell vs ref | worst day $ cell vs ref | peak simultaneous exposure (Σ size × 500 $ margin) cell vs ref | worst stop fill distance per lot % (nominal) | smallest qv60 of the set, sized notional / qv60 max |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for ref in ("K0", "K5"):
        base = rows["c0" if ref == "K0" else "c5"]
        for s in SD:
            c = f"{ref}·{s}"
            ss = [r for r in base if flag(ctx, r, s)]
            stp = [r for r in ss if r["kind"] == "stop"]
            m1 = [r["pnl"] for r in stp]
            mean1 = sum(m1) / len(m1) if m1 else float("nan")
            w1 = min(m1) if m1 else float("nan")
            dist = [d for r in ss for (_, nom, d) in od.get(r["key"], [])]
            nom = [nm for r in ss for (_, nm, _) in od.get(r["key"], [])]
            qv = [(num(ft[r["key"]]["qv60"]), num(ft[r["key"]]["qv24"])) for r in ss if r["key"] in ft]
            qv = [q for q in qv if q[0] == q[0] and q[0] > 0]
            q60 = min((q[0] for q in qv), default=float("nan"))
            ratio = max((2500 * SIZE / q[0] * 100 for q in qv), default=float("nan"))
            pk_c, at_c = peak_exposure(sized(base, ctx, s))
            pk_r, _ = peak_exposure(base)
            print(f"| {s} | {ref} | {len(ss)} | {len(stp)} | " + (f"{mean1 * SIZE:+.1f} ({mean1 * SIZE / 5:+.1f} %) / {w1 * SIZE:+.1f} ({w1 * SIZE / 5:+.1f} %)" if m1 else "—") + " | "
                  + (f"{mean1:+.1f} ({mean1 / 5:+.1f} %) / {w1:+.1f} ({w1 / 5:+.1f} %)" if m1 else "—") + f" | {stt[(c, 'ALL')]['dd']:.1f} ({stt[(c, 'ALL')]['dd'] / 5:.1f} %) vs {stt[(ref, 'ALL')]['dd']:.1f} ({stt[(ref, 'ALL')]['dd'] / 5:.1f} %) | "
                  f"{stt[(c, 'ALL')]['minday']:+.1f} vs {stt[(ref, 'ALL')]['minday']:+.1f} | {pk_c * 500:.0f} $ vs {pk_r * 500:.0f} $ | " + (f"{max(dist):.2f} ({max(nom):.2f})" if dist else "—") + f" | {q60:,.0f} $ / {ratio:.3f} % |")
    allstop = [d for r in rows["c0"] if r["kind"] == "stop" for (_, _, d) in od.get(r["key"], [])]
    print(f"\n- Realised stop distance per lot over ALL {sum(r['kind'] == 'stop' for r in rows['c0'])} stop trades of K0 ({len(allstop)} stopped lots): mean {np.mean(allstop):.2f} %, max {max(allstop):.2f} %, lots above the 3 % cap of TK-858: {sum(d > 3 for d in allstop)}; nominal stop 2,50 %.")
    print("- Liquidation distance (TK-860: ≈ 1 / lev − MMR of the coin's tier, isolated, last price): lev 5 → 20,0 % − MMR; ×1,5 with the margin held at 500 $ → lev 7,5 → 13,3 % − MMR (MMR 0,5 % / 2,5 % → 12,8 % / 10,8 %); ×1,5 with the margin scaled to 750 $ → lev 5 as the base. The worst realised stop distance above is the largest adverse move any stopped lot reached (the stop is live from the lot's fill).")
    print("\n## Sized stops named (×1,5 loss $ and % of the 500 $ margin)\n")
    for ref in ("K0", "K5"):
        base = rows["c0" if ref == "K0" else "c5"]
        for s in SD:
            stp = sorted((r for r in base if flag(ctx, r, s) and r["kind"] == "stop"), key=lambda r: r["ent"])
            print(f"- **{ref}·{s}** " + (", ".join(f"{r['sym'][:-4]} {when(r['ent'])} {r['half']} {r['pnl'] * SIZE:+.1f} ({r['pnl'] * SIZE / 5:+.1f} %)" for r in stp) if stp else "no stop in the set"))
    print("\n## Σ without the best trade (ALL)\n")
    print("- " + "; ".join(f"{c} {sum(r['pnl'] for r in cells[c]) - max(r['pnl'] for r in cells[c]):+.1f}" for c in cells))
    # p = 1 reference (п. 44)
    if os.path.isdir(f"{ROOT}/fwd/d0") and os.path.isdir(f"{ROOT}/fwd/d5"):
        d = {"D0": C.load_cell("d0"), "D5": C.load_cell("d5")}
        print("\n## Reference p = 1 (п. 44, not part of the rule): the same size cells on the TK-878 D0 / D5 (one position at a time)\n\n| cell | n | Σ $ | Sharpe | dd $ | ΔΣ A1 / A2 / F vs its D reference | dd A1 / A2 |\n|---|---|---|---|---|---|---|")
        for ref in ("D0", "D5"):
            sa = st(d[ref], "ALL")
            print(f"| {ref} | {sa['n']} | {sa['tot']:+.1f} | {sa['sharpe']:.2f} | {sa['dd']:.1f} | — | {st(d[ref], 'A1')['dd']:.1f} / {st(d[ref], 'A2')['dd']:.1f} |")
            for s in SD:
                rr = sized(d[ref], ctx, s)
                sa = st(rr, "ALL")
                print(f"| {ref}·{s} | {sa['n']} | {sa['tot']:+.1f} | {sa['sharpe']:.2f} | {sa['dd']:.1f} | " + " / ".join(f"{st(rr, h)['tot'] - st(d[ref], h)['tot']:+.1f}" for h in ("A1", "A2", "F"))
                      + f" | {st(rr, 'A1')['dd']:.1f} / {st(rr, 'A2')['dd']:.1f} |")
    # plateau of the fixed thresholds (post-hoc, descriptive, NOT part of the rule)
    print("\n## Plateau of the fixed thresholds on K5 (post-hoc, descriptive, not part of the rule; ΔΣ of ×1,5 in A1 / A2 / ALL with the excess over random sizing in brackets, set n, set stops)\n")
    kf = {k: (num(ctx[k]["m3"]), num(ctx[k]["rg3"]), num(ctx[k]["natr30"]), num(ctx[k]["res_n"])) for k in k5 if k in ctx}

    mref = {h: sum(r["pnl"] for r in k5.values() if h == "ALL" or r["half"] == h) / sum(1 for r in k5.values() if h == "ALL" or r["half"] == h) for h in ("A1", "A2", "ALL")}

    def plate(name, fn):
        out = {"A1": 0.0, "A2": 0.0, "ALL": 0.0}
        cnt = {"A1": 0, "A2": 0, "ALL": 0}
        n = ns = 0
        for k, r in k5.items():
            f = kf.get(k)
            if f and fn(*f):
                n += 1
                ns += r["kind"] == "stop"
                out["ALL"] += 0.5 * r["pnl"]
                cnt["ALL"] += 1
                if r["half"] in out:
                    out[r["half"]] += 0.5 * r["pnl"]
                    cnt[r["half"]] += 1
        ex = {h: out[h] - 0.5 * cnt[h] * mref[h] for h in out}
        print(f"| {name} | {n} | {ns} | {out['A1']:+.1f} ({ex['A1']:+.1f}) | {out['A2']:+.1f} ({ex['A2']:+.1f}) | {out['ALL']:+.1f} ({ex['ALL']:+.1f}) |")

    print("| cell | set n | stops | ΔΣ A1 (excess over random) | ΔΣ A2 (excess) | ΔΣ ALL (excess) |\n|---|---|---|---|---|---|")
    for lo in (10.0, 13.5, 17.0):
        for hi in (30.0, 33.8, 38.0):
            plate(f"S1 m3 {lo}…{hi}" + (" (fixed)" if (lo, hi) == (13.5, 33.8) else ""), lambda m3, rg, na, rs, lo=lo, hi=hi: m3 == m3 and lo <= m3 <= hi)
    for t in (70.0, 75.0, 80.0, 83.4, 90.0, 100.0):
        plate(f"S2 rg3 ≥ {t}" + (" (fixed)" if t == 83.4 else ""), lambda m3, rg, na, rs, t=t: rg == rg and rg >= t)
    for nmax in (2.5, 3.0, 3.5):
        for rc in (-0.8, -1.111, -1.4):
            plate(f"S3 natr30 ≤ {nmax} & res_n ≤ {rc}" + (" (fixed)" if (nmax, rc) == (3.0, -1.111) else ""), lambda m3, rg, na, rs, nmax=nmax, rc=rc: na == na and rs == rs and na <= nmax and rs <= rc)
    print("\nPlateau looks add 21 post-hoc cells to the trial counter.")
    print("\n## Per cell ALL: the five worst days and the five worst trades\n")
    for c in cells:
        by = {}
        for r in cells[c]:
            by[r["day"]] = by.get(r["day"], 0.0) + r["pnl"]
        wd = sorted(by.items(), key=lambda kv: kv[1])[:5]
        wt = sorted(cells[c], key=lambda r: r["pnl"])[:5]
        print(f"- **{c}** worst days: " + ", ".join(f"{d[5:]} {v:+.1f}" for d, v in wd) + "; worst trades: " + ", ".join(f"{r['sym'][:-4]} {when(r['ent'])} {r['kind']} {r['pnl']:+.1f}" for r in wt))
    print("\nTrial counter: ≈ 476 looked at before + the 6 size cells of this run; found on these data (S1 / S2 from TK-807 on the same months).")


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return float("nan")


if __name__ == "__main__":
    main()
