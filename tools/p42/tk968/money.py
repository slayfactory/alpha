#!/usr/bin/env python3
"""TK-968 Q3 money (PS-1267 / PS-1268 / PS-1271): owner key metrics per year AND month of every engine cell (run.sh), family verdicts.

Money = engine net × 5 (500 $ margin, lev 5), simple P&L. stop = engine stop exit; small = non-stop ≤ 0 $; win > 0 $ (TK-945 / TK-947 `cmp.ld`).
Years: 2025 = y08…y12 owned days (01.08–31.12.2025; y06 / y07 dropped, В-266), 2026 = m01…fwd (01.01–04.12.2026).
Key metrics (tools/p42/tk960/lib.py `om`): перехай = longest days without a new high, WR, Sharpe (daily × √365), max stops / minuses in a row,
minuses n, stops n, R:R = mean win ÷ |mean minus|; beside: stops n·$, small n·$, wins n·$, Σ, dd $ / % of 500 $.
Families: skip (xk), exit (xx), cut lot 2 (x2c: stop coming + small coming), entry whole stake (xe, K1), lot 2 at the fire (x2 x2m=1), boost (×1,5 post-multiplication).
Verdict (PS-1267): model cells ranked by Sharpe on year A → top checked on year B: passes if Sharpe > base AND > the family SR cell picked on A the same
way (skip / boost: ≥ p95 of the random null of the same count) AND перехай ≤ base; both directions → «работает», one → «не ясно», none → «не работает».
Noise: day-block (7 d) paired bootstrap 95 % CI of Δ Sharpe / Δ Σ vs base and vs the SR pick. Chance per family (PS-1271 item 9): 200 random families.

  python3 money.py <eng root> <cells.json> <q1-fires.pkl> <out dir>       (srv)
"""
import collections
import csv
import datetime as dt
import json
import os
import pickle
import sys

import numpy as np

DAY = 86_400_000
W25 = [("y08", "2025-07-12", "2025-08-01", "2025-08-31"), ("y09", "2025-08-12", "2025-09-01", "2025-09-30"), ("y10", "2025-09-11", "2025-10-01", "2025-10-31"),
       ("y11", "2025-10-12", "2025-11-01", "2025-11-30"), ("y12", "2025-11-11", "2025-12-01", "2025-12-31")]
W26 = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24"), ("fwd", "2026-11-05", "2026-11-25", "2026-12-04")]
FWD_FORCED_AFTER = "2026-12-03"
SPAN = {"2025": ("2025-08-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-05")}
YY = ("2025", "2026")
DRAWS = 200
BOOT = 2000


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def load(root, var):
    """trades of a variant: key (sym, signal epoch ms) -> row."""
    out = {}
    for w, t0, lo, hi in W25 + W26:
        b = ms(t0)
        p = f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{var}/short-trades.csv"
        for r in csv.DictReader(open(p)):
            ent = b + int(r["entry_ms"])
            d = day_of(ent)
            if not (lo <= d <= hi) or (w == "fwd" and d > FWD_FORCED_AFTER and r["kind"] == "forced"):
                continue
            pnl = float(r["net"]) * 5.0
            cl = "stop" if r["kind"] == "stop" else "win" if pnl > 0 else "small"
            out[(r["sym"], b + int(r["sig_ms"]))] = dict(w=w, ent=ent, ext=b + int(r["exit_ms"]), day=d, y=d[:4], pnl=pnl, cl=cl)
    return out


def om(tr, lo, hi, iv):
    """tr: [(ext, pnl, cl)] sorted; tools/p42/tk960/lib.py `om` + dd and the daily P&L."""
    gap = max([(min(b, hi) - max(a, lo)) / DAY for a, b in iv if min(b, hi) > max(a, lo)] or [0.0])
    n = len(tr)
    wins = [p for _, p, c in tr if c == "win"]
    mins = [p for _, p, c in tr if c != "win"]
    nd = max(1, round((hi - lo) / DAY))
    dp = np.zeros(nd)
    for t, p, _ in tr:
        dp[min(nd - 1, max(0, (t - lo) // DAY))] += p
    sd = dp.std(ddof=1) if nd > 1 else 0
    sh = float(dp.mean() / sd * np.sqrt(365)) if sd > 0 else 0.0
    ss = mm = cs = cm = 0
    for _, _, c in tr:
        cs = cs + 1 if c == "stop" else 0
        cm = cm + 1 if c != "win" else 0
        ss, mm = max(ss, cs), max(mm, cm)
    rr = (np.mean(wins) / abs(np.mean(mins))) if wins and mins and np.mean(mins) != 0 else float("nan")
    st = [p for _, p, c in tr if c == "stop"]
    sm = [p for _, p, c in tr if c == "small"]
    return dict(n=n, gap=gap, wr=100 * len(wins) / n if n else 0.0, sh=sh, ss=ss, mm=mm, mn=len(mins), sn=len(st), st=sum(st), smn=len(sm), sm=sum(sm),
                wn=len(wins), w=sum(wins), tot=sum(p for _, p, _ in tr), rr=rr, dp=dp)


def curve(tr, lo, hi):
    cum = peak = dd = 0.0
    last, iv = lo, []
    for t, p, _ in tr:
        cum += p
        if cum > peak + 1e-9:
            iv.append((last, t))
            peak, last = cum, t
        dd = max(dd, peak - cum)
    iv.append((last, hi))
    return iv, dd


def metrics(rows, y, months=True):
    """rows: iterable of trade dicts (pnl, cl, ext, y) -> year metrics (+ months)."""
    lo, hi = (ms(x) for x in SPAN[y])
    tr = sorted((r["ext"], r["pnl"], r["cl"]) for r in rows if r["y"] == y)
    iv, dd = curve(tr, lo, hi)
    o = om(tr, lo, hi, iv)
    o["dd"] = dd
    if months:
        mon = {}
        a = dt.date.fromisoformat(SPAN[y][0])
        while ms(a.isoformat()) < hi:
            b = dt.date(a.year + a.month // 12, a.month % 12 + 1, 1)
            m0, m1 = ms(a.isoformat()), min(ms(b.isoformat()), hi)
            mon[a.isoformat()[:7]] = om([x for x in tr if m0 <= x[0] < m1], m0, m1, iv)
            a = b
        o["mon"] = mon
    return o


def sharpe(dp):
    sd = dp.std(ddof=1)
    return float(dp.mean() / sd * np.sqrt(365)) if sd > 0 else 0.0


def bootd(d0, d1, rng):
    """day-block (7 d) paired bootstrap 95 % CI of Δ Sharpe and Δ Σ (d1 − d0)."""
    n, b = len(d0), 7
    k = -(-n // b)
    st = rng.integers(0, n - b + 1, (BOOT, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]).reshape(BOOT, -1)[:, :n]
    a0, a1 = d0[idx], d1[idx]

    def shv(a):
        sd = a.std(1, ddof=1)
        return np.where(sd > 0, a.mean(1) / np.where(sd > 0, sd, 1) * np.sqrt(365), 0.0)
    dsh = shv(a1) - shv(a0)
    dsum = a1.sum(1) - a0.sum(1)
    return tuple(np.percentile(dsh, [2.5, 97.5])), tuple(np.percentile(dsum, [2.5, 97.5]))


def f0(x):
    return f"{x:+.0f}".replace("-", "−")


def f2(x):
    return "—" if x is None or not np.isfinite(x) else f"{x:.2f}".replace(".", ",").replace("-", "−")


def key_line(m):
    return (f"{m['gap']:.0f} | {m['wr']:.0f} | {f2(m['sh'])} | {m['ss']} | {m['mm']} | {m['mn']} | {m['sn']} | {f2(m['rr'])} | "
            f"{m['sn']} · {f0(m['st'])} | {m['smn']} · {f0(m['sm'])} | {m['wn']} · {f0(m['w'])} | {f0(m['tot'])} | {m['dd']:.0f} · {m['dd'] / 5:.0f} %")


KEY_HEAD = ("перехай d | WR % | Sharpe | stops in a row | minuses in a row | minuses n | stops n | R:R | stops n · $ | small n · $ | wins n · $ | Σ $ | dd $ · % of 500")


def main(root, cj, q1p, outd):
    os.makedirs(outd, exist_ok=True)
    CJ = json.load(open(cj))
    V = CJ["variants"]
    tinfo = CJ["tinfo"]
    rng = np.random.default_rng(968)
    # trades of every variant
    D = {v: load(root, v) for v in ["c5n", "k5n1"] + list(V)}
    base = D["c5n"]
    # rows (the decision moments) per row cell
    rows = collections.defaultdict(dict)
    for r in csv.DictReader(open(f"{root}/x/xe.csv")):
        rows[int(r["cell"])][(r["sym"], int(r["sig_ms"]))] = int(r["t_ms"])
    # feature-pass trades (q1 order) -> base key
    q1 = pickle.load(open(q1p, "rb"))
    qkeys = [tuple(k) for k in q1["keys"]]
    feat_keys = set(qkeys)
    nofeat = {y: collections.Counter(base[k]["cl"] for k in base if k not in feat_keys and base[k]["y"] == y) for y in YY}
    # boost cells (post-multiplication of the base trade, same models as skip, bottom q)
    BOOST = {}
    for li, lab in enumerate(("stop", "loss")):
        for si, st in enumerate(("N", "A")):
            r = q1["skip"][(lab, st)]
            for qi, q in enumerate((5, 10, 20)):
                nm = f"boost{1 + li * 6 + si * 3 + qi}"
                ks = {qkeys[a] for a in range(len(qkeys)) if base.get(qkeys[a]) and base[qkeys[a]]["y"] in r["th"] and np.isfinite(r["p"][a])
                      and r["p"][a] <= r["th"][base[qkeys[a]]["y"]][-q]}
                D[nm] = {k: (dict(x, pnl=1.5 * x["pnl"]) if k in ks else x) for k, x in base.items()}
                V[nm] = dict(cell=None, key="boost", fam="boost", name=f"boost ×1,5 · bottom {q} % of P({lab}) at the signal · set {st}", boosted=sorted(ks))
    M = {(v, y): metrics(D[v].values(), y) for v in D for y in YY}
    # realised fires per variant and year: base trades whose result changed (+ new trades); xe: every trade of the cell
    def fired(v, y):
        x = D[v]
        if V.get(v, {}).get("key") == "xe":
            return sum(1 for r in x.values() if r["y"] == y)
        ks = {k for k in set(x) | set(base) if (x.get(k) or base.get(k))["y"] == y}
        return sum(1 for k in ks if k not in x or k not in base or abs(x[k]["pnl"] - base[k]["pnl"]) > 1e-9 or x[k]["ext"] != base[k]["ext"])
    FI = {(v, y): fired(v, y) for v in D for y in YY}
    fam_model = collections.defaultdict(list)
    fam_sr = collections.defaultdict(list)
    for v, d in V.items():
        f, key = d["fam"], d["key"]
        if f == "eat-model-lat" or f == "grid":
            continue
        fam = {"xk": "skip", "xx": "exit", "x2c": "cut", "xe": "entry", "x2": "lot2", "boost": "boost"}[key]
        (fam_sr if f in ("eat-SR", "stall", "adverse") else fam_model)[fam].append(v)
    # random nulls: skip (same count, among the feature-pass base trades of the year) and boost
    def rnd_null(v, y, kind):
        pool = [k for k in qkeys if k in base and base[k]["y"] == y]
        n = (sum(1 for k in rows[V[v]["cell"]] if k in base and base[k]["y"] == y) if kind == "skip"
             else sum(1 for k in V[v]["boosted"] if base[k]["y"] == y))
        out = []
        for _ in range(DRAWS):
            pick = set(pool[i] for i in rng.choice(len(pool), min(n, len(pool)), replace=False))
            if kind == "skip":
                rr = [r for k, r in base.items() if k not in pick]
            else:
                rr = [dict(r, pnl=1.5 * r["pnl"]) if k in pick else r for k, r in base.items()]
            out.append(metrics(rr, y, months=False)["sh"])
        return float(np.percentile(out, 95)), n
    NULL = {}
    for v in fam_model["skip"] + fam_model["boost"]:
        for y in YY:
            NULL[(v, y)] = rnd_null(v, y, "skip" if v.startswith("vxk") else "boost")
    # skip validity (amendment 1 item 6): the non-skipped trades equal the base trades
    SKV = {}
    for v in fam_model["skip"]:
        sk = rows[V[v]["cell"]]
        exp = {k: r for k, r in base.items() if k not in sk}
        got = D[v]
        SKV[v] = sum(1 for k in set(exp) | set(got) if k not in exp or k not in got or abs(exp[k]["pnl"] - got[k]["pnl"]) > 1e-9)

    def pick_sr(fam, y):
        c = fam_sr.get(fam)
        return max(c, key=lambda v: M[(v, y)]["sh"]) if c else None

    def passes(fam, v, y, sr):
        m, b = M[(v, y)], M[("c5n", y)]
        ok = m["sh"] > b["sh"] and m["gap"] <= b["gap"]
        if fam in ("skip", "boost"):
            ok = ok and m["sh"] >= NULL[(v, y)][0]
        elif sr:
            ok = ok and m["sh"] > M[(sr, y)]["sh"]
        return ok

    VERD = {}
    for fam in ("skip", "exit", "cut", "entry", "lot2", "boost"):
        res = []
        for ya, yb in (("2025", "2026"), ("2026", "2025")):
            top = max(fam_model[fam], key=lambda v: M[(v, ya)]["sh"])
            sr = pick_sr(fam, ya)
            few = FI[(top, yb)] < 5
            res.append(dict(rank=ya, test=yb, top=top, sr=sr, ok=passes(fam, top, yb, sr), few=few))
        n_ok = sum(r["ok"] and not r["few"] for r in res)
        few = any(r["few"] for r in res)
        VERD[fam] = dict(res=res, verdict="мало сделок" if few and n_ok < 2 else ("работает" if n_ok == 2 else "не ясно" if n_ok == 1 else "не работает"))
    # chance per family (PS-1271 item 9): random families from the grid cells
    grid = CJ["grid_ms"]
    gvar = {(a, g): f"v{a}{101 + g}" for a in ("xx", "x2c", "xe", "x2") for g in range(len(grid))}
    gD = {k: D[v] for k, v in gvar.items()}
    def delays(v):
        c = V[v]["cell"]
        return [t - k[1] for k, t in rows[c].items()]
    def gidx(d):
        return int(np.argmin(np.abs(np.array(grid) - d)))
    CH = {}
    for fam in ("exit", "cut", "entry", "lot2"):
        act = {"exit": "xx", "cut": "x2c", "entry": "xe", "lot2": "x2"}[fam]
        cells = fam_model[fam]
        dl = {v: np.array(delays(v)) for v in cells}
        passed = collections.Counter()
        for _ in range(DRAWS):
            fm = {}
            for v in cells:
                rr = []
                for y in YY:
                    pool = [k for k in base if base[k]["y"] == y]
                    n = FI[(v, y)]
                    ds = dl[v] if len(dl[v]) else np.array([grid[0]])
                    chosen = {}
                    tries = 0
                    while len(chosen) < n and tries < 50 * max(n, 1):
                        tries += 1
                        k = pool[rng.integers(len(pool))]
                        if k in chosen:
                            continue
                        g = gidx(ds[rng.integers(len(ds))])
                        t = k[1] + grid[g]
                        if not (base[k]["ent"] <= t < base[k]["ext"]):
                            continue
                        chosen[k] = g
                    if act == "xe":
                        rr += [gD[(act, g)][k] for k, g in chosen.items() if k in gD[(act, g)]]
                    else:
                        rr += [gD[(act, g)].get(k, base[k]) if k in chosen else base[k] for k in pool for g in [chosen.get(k)]]
                fm[v] = {y: metrics(rr, y, months=False) for y in YY}
            ok = []
            for ya, yb in (("2025", "2026"), ("2026", "2025")):
                top = max(cells, key=lambda v: fm[v][ya]["sh"])
                sr = pick_sr(fam, ya)
                m, b = fm[top][yb], M[("c5n", yb)]
                ok.append(m["sh"] > b["sh"] and m["gap"] <= b["gap"] and (sr is None or m["sh"] > M[(sr, yb)]["sh"]))
            passed["one"] += any(ok)
            passed["both"] += all(ok)
        CH[fam] = {k: v / DRAWS for k, v in passed.items()}
    # bootstrap CIs of Δ vs base and vs the SR pick (of the cell's ranking year = the other year)
    BCI = {}
    for fam, cells in fam_model.items():
        for v in cells:
            for y in YY:
                ya = "2026" if y == "2025" else "2025"
                sr = pick_sr(fam, ya)
                BCI[(v, y, "base")] = bootd(M[("c5n", y)]["dp"], M[(v, y)]["dp"], rng)
                if sr:
                    BCI[(v, y, "sr")] = bootd(M[(sr, y)]["dp"], M[(v, y)]["dp"], rng)
    # k > 1 sensitivity (amendment 2 item 1): without the trades of k > 1 setups
    kk = {tuple([s.split(",")[0], int(s.split(",")[1])]) for s, t in tinfo.items() if t["k"] > 1}
    def nok(v, y):
        return metrics([r for k, r in D[v].items() if k not in kk], y, months=False)
    # ---------------- report ----------------
    W = ["# TK-968 Q3 — engine money of the pressure-park actions vs base and vs the simple rules (PS-1267 / PS-1268 / PS-1271)\n",
         f"Engine `/data/tk954/bin/alpha-m` (ccb1b6a0), base c5n (K5N two lots), lat 4 ms; gates c5n = TK-951 in all 16 windows. Money = net × 5, simple P&L. "
         f"2025 = 01.08–31.12 (y08…y12), 2026 = 01.01–04.12. Base trades without a feature row (base action in every cell, amendment 2 item 3): "
         + " · ".join(f"{y} " + " / ".join(f"{k} {v}" for k, v in sorted(nofeat[y].items())) for y in YY)
         + f"; base stops per year {M[('c5n', '2025')]['sn']} / {M[('c5n', '2026')]['sn']}.\n",
         f"Key columns: {KEY_HEAD}. «fired» = base trades whose result changed (xe: trades of the cell); < 5 in a test year → «мало сделок».\n"]
    W.append("## Verdicts per family (rank by Sharpe on one year → check on the other)\n")
    W.append("| family | rank → test | top cell | fired test | Sharpe top / base / SR | перехай top / base | SR pick | pass | P(pass by chance) one / both |\n|---|---|---|---|---|---|---|---|---|")
    for fam, vd in VERD.items():
        for r in vd["res"]:
            v, yb = r["top"], r["test"]
            srs = f2(M[(r['sr'], yb)]['sh']) if r["sr"] else (f"null p95 {f2(NULL[(v, yb)][0])}" if (v, yb) in NULL else "—")
            ch = CH.get(fam)
            chs = f"{ch.get('one', 0):.2f} / {ch.get('both', 0):.2f}" if ch else "—"
            W.append(f"| {fam} | {r['rank']} → {yb} | {V[v]['name']} (`{v}`) | {FI[(v, yb)]} | {f2(M[(v, yb)]['sh'])} / {f2(M[('c5n', yb)]['sh'])} / {srs} | "
                     f"{M[(v, yb)]['gap']:.0f} / {M[('c5n', yb)]['gap']:.0f} | {V[r['sr']]['name'] if r['sr'] else '—'} | {'yes' if r['ok'] else 'no'}{' (мало)' if r['few'] else ''} | "
                     f"{chs} |")
        W.append(f"| **{fam}** | | **{vd['verdict']}** | | | | | | |")
    W.append("\n## Every cell, year lines (key metrics; Δ CI 95 % = day-block bootstrap vs base / vs the family SR pick of the other year)\n")
    for y in YY:
        W.append(f"\n### {y}\n")
        W.append(f"| cell | fired | {KEY_HEAD} | Δ Sharpe vs base [CI] | Δ Σ vs base [CI] | Δ Sharpe vs SR [CI] | k=1 only: Sharpe · Σ |\n|---|---|" + "---|" * 13 + "---|---|---|---|")
        order = ["c5n", "k5n1"] + [v for fam in ("skip", "exit", "cut", "entry", "lot2", "boost") for v in fam_model[fam] + fam_sr.get(fam, [])]
        seen = set()
        for v in order:
            if v in seen:
                continue
            seen.add(v)
            m = M[(v, y)]
            b = M[("c5n", y)]
            ci = BCI.get((v, y, "base"))
            cs = BCI.get((v, y, "sr"))
            nk = nok(v, y)
            W.append(f"| {V[v]['name'] if v in V else v} (`{v}`) | {FI[(v, y)] if v != 'c5n' else '—'} | {key_line(m)} | "
                     f"{f2(m['sh'] - b['sh'])}{f' [{f2(ci[0][0])}; {f2(ci[0][1])}]' if ci else ''} | {f0(m['tot'] - b['tot'])}{f' [{f0(ci[1][0])}; {f0(ci[1][1])}]' if ci else ''} | "
                     f"{f'[{f2(cs[0][0])}; {f2(cs[0][1])}]' if cs else '—'} | {f2(nk['sh'])} · {f0(nk['tot'])} |")
    W.append("\n## Lat 0 / 200 ms (entry-model cells, beside, no decision): Sharpe 2025 · 2026\n")
    for v, d in V.items():
        if d["fam"] == "eat-model-lat":
            W.append(f"- {d['name']} (`{v}`): {f2(M[(v, '2025')]['sh'])} · {f2(M[(v, '2026')]['sh'])} (lat 4: {f2(M[(v[:-2] if v.endswith('l0') else v[:-4], '2025')]['sh'])} · "
                     f"{f2(M[(v[:-2] if v.endswith('l0') else v[:-4], '2026')]['sh'])})")
    W.append("\n## Skip: validity (amendment 1 item 6: non-skipped trades = base trades) and the random-skip null p95 Sharpe (n skipped)\n")
    for v in fam_model["skip"]:
        W.append(f"- `{v}` {V[v]['name']}: mismatches {SKV[v]}; null p95 2025 {f2(NULL[(v, '2025')][0])} (n {NULL[(v, '2025')][1]}) · 2026 {f2(NULL[(v, '2026')][0])} (n {NULL[(v, '2026')][1]})")
    W.append("\n## Boost: size check (×1,5 lot 1 = 1 875 $ vs the wall $ at L ± 2 ticks at the entry frame) and the random-boost null p95\n")
    for v in fam_model["boost"]:
        big = sum(1 for k in V[v]["boosted"] if (tinfo.get(f"{k[0]},{k[1]}") or {}).get("zl_usd") is not None and tinfo[f"{k[0]},{k[1]}"]["zl_usd"] < 1875)
        W.append(f"- `{v}` {V[v]['name']}: boosted {len(V[v]['boosted'])}, lot > wall {big}; null p95 2025 {f2(NULL[(v, '2025')][0])} · 2026 {f2(NULL[(v, '2026')][0])}")
    # cost cutters (В-263)
    W.append("\n## Cost cutters (В-263: stops $ AND small $ cut in both years, Σ ≥ base − 5 % |base|)\n")
    cc = []
    for v in V:
        if V[v]["fam"] in ("grid", "eat-model-lat"):
            continue
        if all(M[(v, y)]["st"] > M[("c5n", y)]["st"] and M[(v, y)]["sm"] > M[("c5n", y)]["sm"] and
               M[(v, y)]["tot"] >= M[("c5n", y)]["tot"] - 0.05 * abs(M[("c5n", y)]["tot"]) for y in YY):
            cc.append(v)
            W.append(f"- `{v}` {V[v]['name']}: " + " · ".join(f"{y} stops {M[(v, y)]['sn']} · {f0(M[(v, y)]['st'])} (base {M[('c5n', y)]['sn']} · {f0(M[('c5n', y)]['st'])}), "
                                                       f"small {M[(v, y)]['smn']} · {f0(M[(v, y)]['sm'])} (base {M[('c5n', y)]['smn']} · {f0(M[('c5n', y)]['sm'])}), "
                                                       f"Σ {f0(M[(v, y)]['tot'])} (base {f0(M[('c5n', y)]['tot'])})" for y in YY))
    if not cc:
        W.append("- none")
    # months of base, the tops and the SR picks
    show = ["c5n"]
    for fam, vd in VERD.items():
        for r in vd["res"]:
            for v in (r["top"], r["sr"]):
                if v and v not in show:
                    show.append(v)
    W.append("\n## Months (base, every family's top cells and SR picks)\n")
    for v in show:
        W.append(f"\n### {V[v]['name'] if v in V else 'base c5n'} (`{v}`)\n")
        W.append(f"| month | {KEY_HEAD.rsplit(' | ', 1)[0]} |\n|---|" + "---|" * 12)
        for y in YY:
            for mo, m in M[(v, y)]["mon"].items():
                W.append(f"| {mo} | {key_line(dict(m, dd=0.0)).rsplit(' | ', 1)[0]} |")
    open(f"{outd}/q3.md", "w").write("\n".join(W) + "\n")
    with open(f"{outd}/q3-trades.csv", "w") as fo:
        fo.write("cell,sym,sig_ms,entry_ms,exit_ms,day,class,usd\n")
        for v in show:
            for k, r in sorted(D[v].items(), key=lambda z: z[1]["ent"]):
                fo.write(f"{v},{k[0]},{k[1]},{r['ent']},{r['ext']},{r['day']},{r['cl']},{r['pnl']:.4f}\n")
    json.dump(dict(verdicts={f: dict(verdict=d["verdict"], res=d["res"]) for f, d in VERD.items()}, chance=CH, cost_cutters=cc,
                   year={f"{v}|{y}": {k: x for k, x in M[(v, y)].items() if k not in ("dp", "mon")} for v in D if not V.get(v, {}).get("fam") == "grid" for y in YY}),
              open(f"{outd}/q3.json", "w"), indent=1, ensure_ascii=False, default=float)
    print("q3 done", flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:5])
