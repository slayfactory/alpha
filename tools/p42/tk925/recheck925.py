#!/usr/bin/env python3
"""TK-925 (PS-1198): audit recheck — static parts and the read of the 2025 engine batch. srv, venv python with numpy; beside this file:
tk914_stats.py (tools/p42/tk914/stats.py, fixed), tk922_levers.py, tk921_recheck.py, causes.py (TK-906).

  recheck925.py far   <tk914 rows.csv> <tk914 run root> <tk911 tickf.csv> <out dir>     #2 far take H10
  recheck925.py h4    <rows-2025.csv> <rows-2026.csv> <out.md>                          #7 H4 ×1,5 vs random ×1,5
  recheck925.py night <tk921 run root> <out.md>                                         #8 night skip, 2026 halves
  recheck925.py cells <tk925 run root> <out.md>                                         #5 e 0,25 / #6 N1 + fu on 2025

Money = engine net × 5. Three lines: stops (kind stop), small minuses (non-stop, $ ≤ 0), wins (non-stop, $ > 0).
"""
import collections
import csv
import math
import os
import shutil
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import causes  # noqa: E402
import tk921_recheck as R  # noqa: E402
import tk922_levers as L  # noqa: E402

NB = 10_000
f1, f2 = R.f1, R.f2


def cls(kind, pnl):
    return "stop" if kind == "stop" else "win" if pnl > 0 else "small"


def three(xs, pk="pnl"):
    st = [x for x in xs if x["kind"] == "stop"]
    sm = [x for x in xs if x["kind"] != "stop" and x[pk] <= 0]
    wn = [x for x in xs if x["kind"] != "stop" and x[pk] > 0]
    return st, sm, wn


def nd(xs, pk="pnl"):
    return f"{len(xs)} · {f1(sum(x[pk] for x in xs))}"


def boot(dv, rng):
    n = len(dv)
    b = math.ceil(n ** (1 / 3))
    k = math.ceil(n / b)
    st = rng.integers(0, n, size=(NB, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    s = dv[idx].reshape(NB, -1)[:, :n].sum(axis=1)
    return float(np.percentile(s, 2.5)), float(np.percentile(s, 97.5)), float(s.std(ddof=1))


def dser(xs, year, pk):
    c = collections.Counter()
    for x in xs:
        c[x["day"]] += x[pk]
    return np.array([c.get(d, 0.0) for d in R.DAYS[year]])


def eq_stats(v):
    s, sh, dd = R.stats(v)
    eq = np.cumsum(v)
    hi, last, gmax = 0.0, -1, 0
    for i, x in enumerate(eq):
        if x > hi + 1e-9:
            gmax = max(gmax, i - last)
            hi, last = x, i
    gmax = max(gmax, len(eq) - 1 - last)
    return s, sh, dd, gmax


# ---------------------------------------------------------------- #2 far take
def far(rows_p, run, tickf, out):
    import tk914_stats as S
    os.makedirs(out, exist_ok=True)
    shutil.copy(rows_p, f"{out}/rows.csv")
    S.main(out, run, tickf)  # fixed stats.py → <out>/far-stats.md (gate vs TK-914 far-stats.md: Σ / Sharpe / dd)
    rows = [r for r in csv.DictReader(open(rows_p)) if r["idea"] == "far" and r["cell"] == "h10"]
    for r in rows:
        r["pnl"], r["cpnl"], r["d"] = float(r["pnl"]), float(r["cpnl"]), float(r["d"])
    rng = np.random.default_rng(925)
    o = ["# TK-925 #2 — far take H10 (TK-914 cell), recount with exclusive classes\n",
         "Base class: stop (kind stop) / small minus (non-stop ≤ 0) / win (non-stop > 0). H10 outcome = kind of the H10 trade: takes = far take reached, stop = the far part stopped "
         "(the near half may still have won), tx / forced = 24-h / window-end exit, gone = slot taken (p = 3). Δ = H10 − base per base trade.\n"]
    o.append("## Three lines, base vs H10 (trade level, exclusive)\n")
    o.append("| base · year | base: stops · small minuses · wins (n · $) | H10: far hits (takes) · far-part stops: net < 0 / net ≥ 0 · time / forced · gone (n · $) | ΣΔ |")
    o.append("|---|---|---|---|")
    for b in ("K0N", "K5N"):
        for y in ("2025", "2026"):
            xs = [r for r in rows if r["base"] == b and r["year"] == y]
            st, sm, wn = three(xs)
            hit = [r for r in xs if r["ckind"] == "takes"]
            fs = [r for r in xs if r["ckind"] == "stop"]
            fsn = [r for r in fs if r["cpnl"] < 0]
            fsp = [r for r in fs if r["cpnl"] >= 0]
            tx = [r for r in xs if r["ckind"] not in ("takes", "stop", "gone")]
            gone = [r for r in xs if r["ckind"] == "gone"]
            o.append(f"| {b} {y} | {nd(st)} · {nd(sm)} · {nd(wn)} | {nd(hit, 'cpnl')} · {nd(fsn, 'cpnl')} / {nd(fsp, 'cpnl')} · {nd(tx, 'cpnl')} · {len(gone)} | {f1(sum(r['d'] for r in xs))} |")
    o.append("\n## Where ΣΔ comes from: base class × H10 outcome (n · ΣΔ $)\n")
    oc = ("takes", "stop", "tx", "forced", "gone")
    o.append("| base · year | base class (n · base $) | → far hit | → far-part stop | → time | → forced | → gone | ΣΔ of the class |")
    o.append("|---|---|---|---|---|---|---|---|")
    for b in ("K0N", "K5N"):
        for y in ("2025", "2026"):
            xs = [r for r in rows if r["base"] == b and r["year"] == y]
            for c, nm in (("stop", "stops"), ("small", "small minuses"), ("win", "wins")):
                cx = [r for r in xs if cls(r["kind"], r["pnl"]) == c]
                cells = []
                for k in oc:
                    z = [r for r in cx if r["ckind"] == k]
                    cells.append(f"{len(z)} · {f1(sum(r['d'] for r in z))}" if z else "–")
                o.append(f"| {b} {y} | {nm} {nd(cx)} | " + " | ".join(cells) + f" | **{f1(sum(r['d'] for r in cx))}** |")
    o.append("\n## Card lines «far hits / new stops» (TK-914 definition) + the small-minus line (Δ $)\n")
    o.append("| base · year | far hits (H10 takes, base not takes) n · Δ | new stops (H10 stop, base not stop) n · Δ | of them from base small minuses n · Δ | from base wins n · Δ | base small minuses: n · base $ → H10 $ | rest Δ | ΣΔ [95 %] |")
    o.append("|---|---|---|---|---|---|---|---|")
    pooled = collections.defaultdict(list)
    for b in ("K0N", "K5N"):
        for y in ("2025", "2026"):
            xs = [r for r in rows if r["base"] == b and r["year"] == y]
            fh = [r for r in xs if r["ckind"] == "takes" and r["kind"] != "takes"]
            ns = [r for r in xs if r["ckind"] == "stop" and r["kind"] != "stop"]
            nss = [r for r in ns if cls(r["kind"], r["pnl"]) == "small"]
            nsw = [r for r in ns if cls(r["kind"], r["pnl"]) == "win"]
            sm = [r for r in xs if cls(r["kind"], r["pnl"]) == "small"]
            rest = sum(r["d"] for r in xs) - sum(r["d"] for r in fh) - sum(r["d"] for r in ns)
            dv = dser(xs, y, "d")
            pooled[b].append(dv)
            lo, hi, _ = boot(dv, rng)
            o.append(f"| {b} {y} | {nd(fh, 'd')} | {nd(ns, 'd')} | {nd(nss, 'd')} | {nd(nsw, 'd')} | {len(sm)} · {f1(sum(r['pnl'] for r in sm))} → {f1(sum(r['cpnl'] for r in sm))} | {f1(rest)} | {f1(dv.sum())} [{f1(lo)}; {f1(hi)}] |")
    o.append("\n## Pooled two years per base (daily Δ series 2025 + 2026 concatenated, block bootstrap by day)\n")
    o.append("| base | ΣΔ pooled [95 %] | w/o 3 best days | w/o 10 best days |")
    o.append("|---|---|---|---|")
    pv = {}
    for b in ("K0N", "K5N"):
        v = np.concatenate(pooled[b])
        lo, hi, _ = boot(v, rng)
        srt = np.sort(v)[::-1]
        pv[b] = (v.sum(), lo, hi)
        o.append(f"| {b} | {f1(v.sum())} [{f1(lo)}; {f1(hi)}] | {f1(v.sum() - srt[:3].sum())} | {f1(v.sum() - srt[:10].sum())} |")
    o.append("\n## Months: base Σ → H10 Σ (Δ), $ by entry month\n")
    for b in ("K0N", "K5N"):
        for y in ("2025", "2026"):
            xs = [r for r in rows if r["base"] == b and r["year"] == y]
            mb, mc = collections.Counter(), collections.Counter()
            for r in xs:
                mb[r["day"][:7]] += r["pnl"]
                mc[r["day"][:7]] += r["cpnl"]
            ms = sorted(mb)
            o.append(f"\n{b} {y}: " + " · ".join(f"{m[5:]} {mb[m]:+.0f}→{mc[m]:+.0f} ({mc[m] - mb[m]:+.0f})" for m in ms)
                     + f" — Δ > 0 in {sum(1 for m in ms if mc[m] - mb[m] > 0.005)} of {len(ms)}")
    allpos = all(sum(r["d"] for r in rows if r["base"] == b and r["year"] == y) > 0 for b in ("K0N", "K5N") for y in ("2025", "2026"))
    lab = "holds" if all(pv[b][1] > 0 for b in pv) else "не ясно" if allpos else "фрейминг"
    o.append(f"\n## Verdict by PS-1198 #2\n\nPooled intervals: " + ", ".join(f"{b} {f1(pv[b][0])} [{f1(pv[b][1])}; {f1(pv[b][2])}]" for b in pv)
             + f"; ΔΣ > 0 in all four base-years: {allpos} → **{lab}**.\n")
    open(f"{out}/far925.md", "w").write("\n".join(o) + "\n")
    print("\n".join(o))


# ---------------------------------------------------------------- #7 H4
def tables26():
    ft = {}
    for w, *_ in causes.W26:
        p = f"/data/tk903/run/ftab_{w}.csv" if w in ("m06", "wa") else f"/data/tk878/batch/ftab_{w}.csv"
        for r in csv.DictReader(open(p)):
            ft[(w, r["sym"], int(r["sig_ms"]))] = r
    return ft


def tables25():
    ft = {}
    for w, *_ in causes.W25:
        for r in csv.DictReader(open(f"/data/tk904/run/ftab_{w}.csv")):
            ft[(w, r["sym"], int(r["sig_ms"]))] = r
    return ft


def h4(p25, p26, out):
    ft = {"2025": tables25(), "2026": tables26()}
    rows, miss = [], collections.Counter()
    for p in (p25, p26):
        for r in csv.DictReader(open(p)):
            if r["cell"] != "none":
                continue
            f = ft[r["year"]].get((r["w"], r["sym"], int(r["sig"])))
            nat, res = (causes.num(f["natr30"]), causes.num(f["res_n"])) if f else (float("nan"), float("nan"))
            if f is None:
                miss[(r["base"], r["year"], "no row")] += 1
            elif not (np.isfinite(nat) and np.isfinite(res)):
                miss[(r["base"], r["year"], "undefined")] += 1
            rows.append(dict(year=r["year"], base=r["base"], sym=r["sym"], day=r["day"], ent=int(r["ent"]), ext=int(r["ext"]), kind=r["kind"], pnl=float(r["pnl"]),
                             h4=bool(nat <= 3.0 and res <= -1.111)))
    rng = np.random.default_rng(925)
    o = ["# TK-925 #7 — H4 ×1,5 (NATR30 ≤ 3 % and res_240 / NATR30 ≤ −1,111, TK-866) vs a random ×1,5 of the same size\n",
         f"Trades without a feature (not flagged): {dict(miss) or 'none'}\n",
         "| base | period | flagged n / N | Δ $ = 0,5 × Σ [95 %] | random Δ mean | excess $ [95 %] | P | stops in set n (expected) · P | three lines of the set: stops · small minuses · wins | Δ w/o top 3 | dd base → ×1,5 · gap d |",
         "|---|---|---|---|---|---|---|---|---|---|---|"]
    res = {}
    for b in ("K0N", "K5N"):
        for per in ("2025", "2026", "pooled"):
            ys = ("2025", "2026") if per == "pooled" else (per,)
            br = [r for r in rows if r["base"] == b and r["year"] in ys]
            pn = np.array([r["pnl"] for r in br])
            bo = np.array([r["h4"] for r in br])
            yr = np.array([r["year"] for r in br])
            d = 0.5 * pn[bo].sum()
            pl = np.zeros(NB)
            for yy in ys:
                m = yr == yy
                p_y = pn[m]
                k = int(bo[m].sum())
                keys = rng.random((NB, len(p_y)))
                sel = np.argpartition(keys, k, axis=1)[:, :k] if 0 < k < len(p_y) else np.zeros((NB, 0), dtype=int)
                pl += 0.5 * p_y[sel].sum(axis=1)
            P = float((pl >= d).mean())
            vd, vx = [], []
            for yy in ys:
                m = yr == yy
                sub = [r for r, mm in zip(br, m) if mm]
                kf = bo[m].mean()
                vd.append(L.daily(sub, 0.5 * pn[m] * bo[m], L.days(yy)))
                vx.append(L.daily(sub, 0.5 * (bo[m] - kf) * pn[m], L.days(yy)))
            cid = L.bboot(np.concatenate(vd), rng)
            cix = L.bboot(np.concatenate(vx), rng)
            fl = [r for r in br if r["h4"]]
            st, sm, wn = three(fl)
            K = sum(1 for r in br if r["kind"] == "stop")
            ex_st = len(fl) * K / len(br)
            pst = L.hyper_p(len(br), K, len(fl), len(st)) if per != "pooled" else float("nan")
            top3 = sum(sorted((0.5 * r["pnl"] for r in fl), reverse=True)[:3])
            dg = ""
            if per != "pooled":
                d0, g0 = L.ddgap(br, [1.0] * len(br), per)
                d1, g1 = L.ddgap(br, [1.5 if r["h4"] else 1.0 for r in br], per)
                dg = f"{d0:.1f} → {d1:.1f} · {g0:.0f} → {g1:.0f}"
            res[(b, per)] = dict(ex=d - pl.mean(), P=P)
            o.append(f"| {b} | {per} | {len(fl)} / {len(br)} | {f1(d)} [{f1(cid[0])}; {f1(cid[1])}] | {f1(pl.mean())} | **{f1(d - pl.mean())}** [{f1(cix[0])}; {f1(cix[1])}] | {L.fp(P)} | "
                     f"{len(st)} ({ex_st:.1f}) · {L.fp(pst) if pst == pst else '–'} | {nd(st)} · {nd(sm)} · {nd(wn)} | {f1(d - top3)} | {dg} |")
    o.append("\n## Months (Δ $ of ×1,5 on the flagged set, entry month)\n")
    for b in ("K0N", "K5N"):
        for y in ("2025", "2026"):
            c = collections.Counter()
            for r in rows:
                if r["base"] == b and r["year"] == y and r["h4"]:
                    c[r["day"][:7]] += 0.5 * r["pnl"]
            o.append(f"- {b} {y}: " + " · ".join(f"{m[5:]} {c[m]:+.0f}" for m in sorted(c)) + f" — + in {sum(1 for v in c.values() if v > 0)} of {len(c)}")
    o.append("\n## Flagged trades 2025 (K0N), $ at ×1\n")
    o.append(", ".join(f"{r['sym'][:-4]} {r['day'][5:]} {r['pnl']:+.1f}{' S' if r['kind'] == 'stop' else ''}" for r in sorted(rows, key=lambda r: r["ent"]) if r["base"] == "K0N" and r["year"] == "2025" and r["h4"]))
    e25 = [res[(b, "2025")] for b in ("K0N", "K5N")]
    lab = "holds" if all(x["ex"] > 0 and x["P"] <= 0.05 for x in e25) else "by construction (фрейминг)" if any(x["P"] > 0.2 or x["ex"] <= 0 for x in e25) else "не ясно"
    o.append(f"\n## Verdict by PS-1198 #7\n\n2025 excess / P: " + ", ".join(f"{b} {f1(res[(b, '2025')]['ex'])} / {L.fp(res[(b, '2025')]['P'])}" for b in ("K0N", "K5N")) + f" → **{lab}**\n")
    open(out, "w").write("\n".join(o) + "\n")
    print("\n".join(o))


# ---------------------------------------------------------------- #8 night skip halves 2026
def half26(day):
    return "A1" if day <= "2026-06-30" else "A2" if day <= "2026-11-24" else "F"


def night(root, out):
    c0 = R.load_run(root, "c0")["2026"]
    cn = R.load_run(root, "cn")["2026"]
    kn = {R.key(x) for x in cn}
    k0 = {R.key(x) for x in c0}
    o = ["# TK-925 #8 — night skip 00–04 GMT+4 (K0 → K0N), 2026 by half\n",
         "Removed = K0 trades not in K0N; added = K0N trades not in K0 (freed slots). Expected = removed share × the K0 line. P = hypergeometric P(stops ≥ observed).\n",
         "| half | K0 n · stops | removed n (share) | stops removed n (share of stops) · expected · P | three lines removed: stops · small minuses · wins (expected $) | added n · $ | ΔΣ (K0N − K0) |",
         "|---|---|---|---|---|---|---|"]
    for h in ("A1", "A2", "F", "all"):
        B = [x for x in c0 if h == "all" or half26(x["day"]) == h]
        N = [x for x in cn if h == "all" or half26(x["day"]) == h]
        rem = [x for x in B if R.key(x) not in kn]
        add = [x for x in N if R.key(x) not in k0]
        st, sm, wn = three(rem)
        bst, bsm, bwn = three(B)
        sh = len(rem) / len(B) if B else 0
        K = len(bst)
        P = R.hyper_ge(len(B), K, len(rem), len(st))
        dS = sum(x["pnl"] for x in N) - sum(x["pnl"] for x in B)
        o.append(f"| {h} | {len(B)} · {K} | {len(rem)} ({sh * 100:.1f} %) | {len(st)} ({len(st) / K * 100 if K else 0:.0f} %) · {sh * K:.1f} · {f2(P)} | "
                 f"{nd(st)} ({f1(sh * sum(x['pnl'] for x in bst))}) · {nd(sm)} ({f1(sh * sum(x['pnl'] for x in bsm))}) · {nd(wn)} ({f1(sh * sum(x['pnl'] for x in bwn))}) | {nd(add)} | {f1(dS)} |")
    o.append("\nRemoved stops (2026): " + ", ".join(f"{x['sym'][:-4]} {x['day'][5:]} {x['pnl']:+.1f}" for x in sorted(c0, key=lambda x: x["sig"]) if R.key(x) not in kn and x["kind"] == "stop"))
    open(out, "w").write("\n".join(o) + "\n")
    print("\n".join(o))


# ---------------------------------------------------------------- #5 / #6 2025 engine cells
def load25(root, sub, cell):
    out = []
    for w, t0, lo, hi in causes.W25:
        base = causes.ms(t0)
        for r in csv.DictReader(open(f"{root}/run/{w}/{sub}/{cell}/short-trades.csv")):
            ent = base + int(r["entry_ms"])
            day = causes.day_of(ent)
            if lo <= day <= hi:
                out.append(dict(sym=r["sym"], sig=base + int(r["sig_ms"]), lvl=r["level"], day=day, kind=r["kind"], pnl=float(r["net"]) * 5, ext=base + int(r["exit_ms"])))
    return out


EXPECT = {"e25": (116.5, 399), "q1": (193.9, 399)}  # TK-886 K0N 2026 ΔΣ (A1 + A2) and its base n


def cells(root, out):
    rng = np.random.default_rng(925)
    o = ["# TK-925 #5 / #6 — 2025 engine cells on K0N / K5N (gate: cn / c5n and their table twins byte-equal to TK-904)\n"]
    lab = {}
    for idea, nm in (("e25", "e 0,25 (TK-879 c2)"), ("q1", "N1 + fu (TK-867 C1 q1)")):
        o.append(f"\n## {nm}\n")
        o.append("| base | base n · Σ · Sharpe · dd · gap d | cell n · Σ · Sharpe · dd · gap d | ΔΣ [95 %] | expected ΔΣ if 2026 replicated | power | w/o 3 best Δ days | months Δ > 0 |")
        o.append("|---|---|---|---|---|---|---|---|")
        sub = "a" if idea == "e25" else "b"
        blk, res = [], {}
        for b, cb in (("K0N", "cn"), ("K5N", "c5n")):
            base = load25(root, "a", cb)
            cell = load25(root, sub, f"{cb}e25" if idea == "e25" else f"{cb}q1")
            vb, vc = dser(base, "2025", "pnl"), dser(cell, "2025", "pnl")
            dv = vc - vb
            lo, hi, se = boot(dv, rng)
            sb, sc = eq_stats(vb), eq_stats(vc)
            pe, ne = EXPECT[idea]
            exp = pe / ne * len(base)
            power = 0.5 * math.erfc((1.96 - exp / se) / math.sqrt(2)) if se > 0 else float("nan")
            srt = np.sort(dv)[::-1]
            mb, mc = collections.Counter(), collections.Counter()
            for x in base:
                mb[x["day"][:7]] += x["pnl"]
            for x in cell:
                mc[x["day"][:7]] += x["pnl"]
            mpos = sum(1 for m in set(mb) | set(mc) if mc[m] - mb[m] > 0.005)
            res[b] = dict(d=dv.sum(), lo=lo, hi=hi, power=power)
            o.append(f"| {b} | {len(base)} · {f1(sb[0])} · {f2(sb[1])} · {sb[2]:.1f} · {sb[3]} | {len(cell)} · {f1(sc[0])} · {f2(sc[1])} · {sc[2]:.1f} · {sc[3]} | **{f1(dv.sum())}** [{f1(lo)}; {f1(hi)}] | "
                     f"{f1(exp)} | {power:.2f} | {f1(dv.sum() - srt[:3].sum())} | {mpos} of 12 |")
            # trade sets by (coin, level, entry day) — e 0,25 moves the signal ms of the same setup, so the signal key would not match
            kb = {(x["sym"], x["lvl"], x["day"]): x for x in base}
            kc = {(x["sym"], x["lvl"], x["day"]): x for x in cell}
            assert len(kb) == len(base) and len(kc) == len(cell), "duplicate (coin, level, day) key"
            rem = [kb[k] for k in kb if k not in kc]
            add = [kc[k] for k in kc if k not in kb]
            chg = [(kb[k], kc[k]) for k in kb if k in kc and abs(kb[k]["pnl"] - kc[k]["pnl"]) > 0.005]
            st, sm, wn = three(rem)
            bst, bsm, bwn = three(base)
            sh = len(rem) / len(base)
            P = R.hyper_ge(len(base), len(bst), len(rem), len(st))
            ast, asm, awn = three(add)
            cst, csm, cwn = three(cell)
            blk.append(f"| {b} | {len(rem)} ({sh * 100:.1f} %) | {len(st)} of {len(bst)} ({len(st) / len(bst) * 100:.0f} %) · exp {sh * len(bst):.1f} · P {f2(P)} | "
                       f"{nd(st)} · {nd(sm)} · {nd(wn)} | exp {f1(sh * sum(x['pnl'] for x in bst))} · {f1(sh * sum(x['pnl'] for x in bsm))} · {f1(sh * sum(x['pnl'] for x in bwn))} | "
                       f"{nd(ast)} · {nd(asm)} · {nd(awn)} | {len(chg)} · {f1(sum(c['pnl'] - x['pnl'] for x, c in chg))} | stops {len(bst)}→{len(cst)} · {f1(sum(x['pnl'] for x in bst))}→{f1(sum(x['pnl'] for x in cst))}; "
                       f"small {len(bsm)}→{len(csm)} · {f1(sum(x['pnl'] for x in bsm))}→{f1(sum(x['pnl'] for x in csm))}; wins {len(bwn)}→{len(cwn)} · {f1(sum(x['pnl'] for x in bwn))}→{f1(sum(x['pnl'] for x in cwn))} |")
            o.append("")
            o.append(f"{b} months Δ: " + " · ".join(f"{m[5:]} {mc[m] - mb[m]:+.0f}" for m in sorted(set(mb) | set(mc))))
            o.append(f"{b} removed stops: " + ", ".join(f"{x['sym'][:-4]} {x['day'][5:]} {x['pnl']:+.1f}" for x in st) + f"; added stops: " + ", ".join(f"{x['sym'][:-4]} {x['day'][5:]} {x['pnl']:+.1f}" for x in ast))
            o.append("")
        o.append("\n| base | removed n (share) | stops removed (share of stops) · expected · P | removed: stops · small minuses · wins (n · $) | expected $ (random removal) | added: stops · small minuses · wins | same signal, other $: n · Δ | whole book three lines base → cell |")
        o.append("|---|---|---|---|---|---|---|---|")
        o.extend(blk)
        pos = all(res[b]["d"] > 0 for b in res)
        neg = all(res[b]["d"] < 0 for b in res)
        if pos and res["K0N"]["lo"] > 0:
            v = "holds"
        elif pos:
            v = "не ясно"
        elif neg and any(res[b]["hi"] < 0 for b in res):
            v = "harmful"
        else:
            v = "фрейминг"
        blind = " · проверка слепа" if min(res[b]["power"] for b in res) < 0.5 else ""
        lab[idea] = v + blind
        o.append(f"\n**Verdict by PS-1198: {v}{blind}** (ΔΣ K0N {f1(res['K0N']['d'])}, K5N {f1(res['K5N']['d'])}; power {res['K0N']['power']:.2f} / {res['K5N']['power']:.2f})\n")
    open(out, "w").write("\n".join(o) + "\n")
    print("\n".join(o))


if __name__ == "__main__":
    cmd, *a = sys.argv[1:]
    {"far": far, "h4": h4, "night": night, "cells": cells}[cmd](*a)
