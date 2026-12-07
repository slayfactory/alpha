#!/usr/bin/env python3
"""TK-957 (prereg PS-1232): coin-age critic.
  1) power of (b) «skip young after a small loss ≤ 7 d» in 2026 (random-skip null, bootstrap of the 2025 effect at the 2026 fired count; K0 / K5N / K0N / K0h / K0z);
  2) age as a SIZE lever: S1 young ×1,5 / old ×0,5; S2 young after a win ≤ 7 d ×1,5; S3 young after a small loss ≤ 7 d ×0,5; S4 = S2 + S3;
  3) three age definitions A1 tape run / A2 onboardDate / A3 days since the coin's first trade in the shadow history;
  4) pick on one year → check the other (+ excess over a random reweight of the same count).
  python3 analyze.py <out dir>      (srv; numpy; tools/p42/tk947/cmp.py copied next to this file)
Money: engine net × 5 (TK-947), simple P&L, p = 3. stop = engine stop exit; small = non-stop ≤ 0 $; win > 0 $.
"""
import bisect, collections, csv, datetime as dt, json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cmp as C

OUT = sys.argv[1]
os.makedirs(OUT, exist_ok=True)
GRID = [5, 10, 20, 30, 40, 50, 60, 90, 120, 150, 180, 240, 300, 365]
DAYMS = 86_400_000
YEND = {"2025": "2025-12-31", "2026": "2026-12-04"}
NDRAW = 10_000
RNG = np.random.default_rng(957)
LST = "/data/tk947/list"
C.NEW = "/data/tk947/run"


def D(s):
    return dt.date.fromisoformat(s)


# ---------- bases ----------
B = {}
def ld2(path, w, t0, lo, hi):
    rows = C.ld(path, w, t0, lo, hi)
    b = C.ms(t0)
    sig = {}
    for r in csv.DictReader(open(f"{path}/short-trades.csv")):
        sig[(r["sym"], b + int(r["entry_ms"]))] = r["sig_ms"]
    for r in rows:
        r["sig"] = sig[(r["sym"], r["ent"])]
    return rows


for name, cell in C.CELLS:  # K0, K5N: TK-947 honest universe (2026) + TK-904 (2025) + fwd
    rows = []
    for w, t0, lo, hi in C.W25 + C.W26:
        p = f"{C.NEW}/hist/{w}/{cell}"
        if not os.path.exists(f"{p}/short-trades.csv"):
            p = f"{C.OLD[w]}/{cell}"
        rows += ld2(p, w, t0, lo, hi)
    B[name] = rows
k0n = []
for y in ("2025", "2026"):
    for r in csv.DictReader(open(f"/data/tk917/out/rows-{y}.csv")):
        if r["base"] == "K0N" and r["cell"] == "none":
            pnl = float(r["pnl"])
            k0n.append(dict(w=r["w"], sym=r["sym"], sig=r["sig"], ent=int(r["ent"]), ext=int(r["ext"]), day=r["day"], pnl=pnl, kind=r["kind"],
                            cl="stop" if r["kind"] == "stop" else "win" if pnl > 0 else "small"))
B["K0N"] = k0n
for name, cell in (("K0h", "c0h"), ("K0z", "c0z")):
    rows = []
    for w, t0, lo, hi in C.W25 + C.W26:
        if w == "fwd":
            continue
        rows += ld2(f"/data/tk957/run/{w}/{cell}", w, t0, lo, hi)
    B[name] = rows
YEND_B = {n: dict(YEND) for n in B}
YEND_B["K0h"]["2026"] = YEND_B["K0z"]["2026"] = "2026-11-24"

# ---------- ages ----------
days = collections.defaultdict(set)
for fn in ("agg-old.tsv", "agg.tsv"):
    for ln in open(f"{LST}/{fn}", encoding="utf-8"):
        s, d, _ = ln.rstrip("\n").split("\t")
        days[s].add(d)
RUNS, FIRST = {}, {}
for s, ds in days.items():
    ds = sorted(D(d) for d in ds)
    FIRST[s] = ds[0]
    runs, a, b = [], ds[0], ds[0]
    for d in ds[1:]:
        if (d - b).days > 31:
            runs.append((a, b))
            a = d
        b = d
    runs.append((a, b))
    RUNS[s] = runs
ONB = {r["symbol"]: D(r["onboard_date"]) for r in csv.DictReader(open("/data/p42-tk621/universe/contracts.csv", encoding="utf-8")) if r["onboard_date"]}
n_onb_ex = 0
try:
    ex = json.load(open(f"{LST}/exinfo.json"))
    for s in ex.get("symbols", ex if isinstance(ex, list) else []):
        if isinstance(s, dict) and s.get("symbol") not in ONB and s.get("onboardDate"):
            ONB[s["symbol"]] = dt.datetime.fromtimestamp(s["onboardDate"] / 1000, dt.timezone.utc).date()
            n_onb_ex += 1
except Exception as e:  # noqa
    print("exinfo:", e)
PIV = {}
for r in csv.DictReader(open("/data/tk957/ftab/piv.csv")):
    PIV[(r["w"], r["sym"], r["sig_ms"])] = (int(r["age_entry"]), int(r["age_pivot"]), int(r["first_piv_ms"]), int(r["last_piv_ms"]))
SHADOW_FIRST = {}
for r in B["K0z"] + B["K0"]:
    d = D(r["day"])
    if r["sym"] not in SHADOW_FIRST or d < SHADOW_FIRST[r["sym"]]:
        SHADOW_FIRST[r["sym"]] = d
src_cnt = collections.Counter()


def a1(sym, d):
    st = [a for a, b in RUNS[sym] if a <= d]
    return (d - st[-1]).days


def a2(sym, d):
    if sym in ONB and ONB[sym] <= d:
        src_cnt["onb"] += 1
        return (d - ONB[sym]).days
    src_cnt["first_agg"] += 1
    return (d - FIRST[sym]).days


for name, rows in B.items():
    rows.sort(key=lambda r: r["ent"])
    sl, wn = collections.defaultdict(list), collections.defaultdict(list)
    for r in rows:
        if r["cl"] == "small":
            sl[r["sym"]].append(r["ext"])
        elif r["cl"] == "win":
            wn[r["sym"]].append(r["ext"])
    for v in list(sl.values()) + list(wn.values()):
        v.sort()
    for r in rows:
        d = D(r["day"])
        r["A1"], r["A2"] = a1(r["sym"], d), a2(r["sym"], d)
        r["A3"] = (d - min(SHADOW_FIRST.get(r["sym"], d), d)).days
        pv = PIV.get((r["w"], r["sym"], r["sig"]))
        if pv:
            src_cnt["piv"] += 1
            r["A4"], r["piv_gap"] = pv[1], (r["ent"] - pv[2]) / DAYMS
        else:
            src_cnt["nopiv"] += 1
            r["A4"], r["piv_gap"] = r["A1"], None
        for key, h in (("sl7", sl), ("win7", wn)):
            v = h[r["sym"]]
            i = bisect.bisect_left(v, r["ent"])
            r[key] = i > 0 and r["ent"] - v[i - 1] <= 7 * DAYMS
        r["y"] = r["day"][:4]


def yr(name, y):
    return [r for r in B[name] if r["y"] == y]


# ---------- stats ----------
def stats(rows, w, y, name):
    idx = sorted(range(len(rows)), key=lambda i: rows[i]["ext"])
    o = dict(n=sum(1 for x in w if x > 0))
    for c in ("stop", "small", "win"):
        x = [rows[i]["pnl"] * w[i] for i in idx if rows[i]["cl"] == c and w[i] > 0]
        o[c] = (len(x), sum(x))
    cum = peak = dd = 0.0
    last, hi, iv = C.ms(f"{y}-01-01"), 0, []
    for i in idx:
        if w[i] == 0:
            continue
        cum += rows[i]["pnl"] * w[i]
        if cum > peak + 1e-9:
            iv.append((last, rows[i]["ext"]))
            peak, last, hi = cum, rows[i]["ext"], hi + 1
        dd = max(dd, peak - cum)
    iv.append((last, C.ms(YEND_B[name][y]) + DAYMS))
    L = sorted(((b - a) / DAYMS for a, b in iv), reverse=True)
    o.update(tot=cum, dd=dd, hi=hi, gap=L[0], n30=sum(x > 30 for x in L), n60=sum(x > 60 for x in L), top3=L[:3], d30=sum(x for x in L if x > 30))
    lw = collections.Counter()  # days of each month inside a stretch > 30 d without a new high
    for a, b in iv:
        if (b - a) / DAYMS > 30:
            t = a
            while t < b:
                lw[C.day_of(t)[:7]] += min(DAYMS, b - t) / DAYMS
                t += DAYMS
    o["lw"] = lw
    mon = collections.defaultdict(lambda: dict(stop=[0, 0.0], small=[0, 0.0], win=[0, 0.0], tot=0.0))
    for i in idx:
        if w[i] == 0:
            continue
        m = mon[rows[i]["day"][:7]]
        m[rows[i]["cl"]][0] += 1
        m[rows[i]["cl"]][1] += rows[i]["pnl"] * w[i]
        m["tot"] += rows[i]["pnl"] * w[i]
    o["mon"] = mon
    tr = [(rows[i]["ext"], rows[i]["pnl"] * w[i], rows[i]["cl"]) for i in idx if w[i] > 0]
    y0, y1 = C.ms(f"{y}-01-01"), C.ms(YEND_B[name][y]) + DAYMS
    o["om"] = om(tr, y0, y1, iv)
    for mname in list(mon):
        m0 = C.ms(f"{mname}-01")
        mm = int(mname[5:])
        m1 = min(C.ms(f"{int(mname[:4]) + mm // 12}-{mm % 12 + 1:02d}-01"), y1)
        mon[mname]["om"] = om([t for t in tr if m0 <= t[0] < m1], m0, m1, iv)
    return o


def om(tr, lo, hi, iv):
    """owner metrics (08.12): max days to a new high (overlap of the year-curve stretches with [lo, hi)), win rate, Sharpe (daily, ×√365), max stops in a row,
    max minuses (stop or small) in a row, minuses n, stops n, R:R = avg win / |avg minus|"""
    gap = max([(min(b, hi) - max(a, lo)) / DAYMS for a, b in iv if min(b, hi) > max(a, lo)] or [0.0])
    n = len(tr)
    wins = [p for _, p, c in tr if c == "win"]
    mins = [p for _, p, c in tr if c != "win"]
    nd = max(1, round((hi - lo) / DAYMS))
    dp = np.zeros(nd)
    for t, p, _ in tr:
        dp[min(nd - 1, max(0, (t - lo) // DAYMS))] += p
    sh = float(dp.mean() / dp.std(ddof=1) * np.sqrt(365)) if nd > 1 and dp.std(ddof=1) > 0 else 0.0
    ss = ms_ = cs = cm = 0
    for _, _, c in tr:
        cs = cs + 1 if c == "stop" else 0
        cm = cm + 1 if c != "win" else 0
        ss, ms_ = max(ss, cs), max(ms_, cm)
    rr = (np.mean(wins) / abs(np.mean(mins))) if wins and mins and np.mean(mins) != 0 else float("nan")
    return dict(gap=gap, wr=100 * len(wins) / n if n else 0.0, sh=sh, ss=ss, ms=ms_, mn=len(mins), sn=sum(1 for _, _, c in tr if c == "stop"), rr=rr)


def mstr(m):
    return f"{m['gap']:.0f} d · WR {m['wr']:.0f} % · Sh {m['sh']:.1f} · st× {m['ss']} · −× {m['ms']} · − {m['mn']} · st {m['sn']} · RR {m['rr']:.2f}"


def lstr(q):
    return mstr(q["om"])


def weights(rows, var, A, ad):
    yg = [r[ad] < A for r in rows]
    if var == "a":
        return [0.0 if g else 1.0 for g in yg]
    if var == "b":
        return [0.0 if (g and r["sl7"]) else 1.0 for r, g in zip(rows, yg)]
    if var == "S1":
        return [1.5 if g else 0.5 for g in yg]
    if var == "S2":
        return [1.5 if (g and r["win7"]) else 1.0 for r, g in zip(rows, yg)]
    if var == "S3":
        return [0.5 if (g and r["sl7"]) else 1.0 for r, g in zip(rows, yg)]
    if var == "S4":
        return [1.5 if (g and r["win7"]) else 0.5 if (g and r["sl7"]) else 1.0 for r, g in zip(rows, yg)]
    raise ValueError(var)


def null(pnl, w):
    """random reweight with the same multiset of weights (permutation of w over the trades): ΔΣ draws"""
    p = np.asarray(pnl)
    wv = np.asarray(w)
    base = p.sum()
    ch = np.flatnonzero(wv != 1.0)
    if len(ch) == 0:
        return np.zeros(NDRAW)
    vals = wv[ch] - 1.0
    sel = np.argpartition(RNG.random((NDRAW, len(p))), len(ch) - 1, axis=1)[:, :len(ch)]
    return (p[sel] * vals[None, :]).sum(axis=1)


def fmt(o, base=None):
    def c(k):
        s = f"{o[k][0]} · {o[k][1]:+.0f}"
        return s
    return c("stop"), c("small"), c("win")


VARS = ["a", "b", "S1", "S2", "S3", "S4"]
ADEF = ["A1", "A2", "A3", "A4"]
BASES_V = ["K0", "K5N"]
o = ["# TK-957 coin-age critic (PS-1232)\n\n",
     f"Age sources A2: onboardDate {src_cnt['onb']} trade-rows, first tape day {src_cnt['first_agg']} (exinfo added {n_onb_ex} coins); A4 pivot rows {src_cnt['piv']}, no pivot (fwd → A1) {src_cnt['nopiv']}. "
     "Money: engine net × 5, simple P&L, p = 3. stop / small (non-stop ≤ 0 $) / win. dd % = dd $ / 500 $ margin.\n"]
# ---------- bases + gate ----------
o.append("\n## Bases\n\n| base | year | trades | stops n · $ | small n · $ | wins n · $ | Σ $ | dd $ (% margin) | new highs | max d to high · WR · Sharpe · stops in a row · minuses in a row · minuses n · stops n · R:R | young A1<90 trades % |\n|---|---|---|---|---|---|---|---|---|---|---|\n")
BS = {}
for name in B:
    for y in ("2025", "2026"):
        rows = yr(name, y)
        q = stats(rows, [1.0] * len(rows), y, name)
        BS[(name, y)] = q
        yp = 100 * sum(1 for r in rows if r["A1"] < 90) / max(len(rows), 1)
        s = fmt(q)
        o.append(f"| {name} | {y} | {q['n']} | {s[0]} | {s[1]} | {s[2]} | {q['tot']:+.1f} | {q['dd']:.0f} ({100 * q['dd'] / 500:.0f} %) | {q['hi']} | {lstr(q)} | {yp:.0f} % |\n")
gate = abs(BS[("K0", "2025")]["tot"] - 539.7) < 0.06 and abs(BS[("K0", "2026")]["tot"] - 699.9) < 0.06 and abs(BS[("K5N", "2025")]["tot"] - 346.9) < 0.06 and abs(BS[("K5N", "2026")]["tot"] - 1042.7) < 0.06
o.append(f"\nGate (4 base Σ = TK-947 to 0,1 $): {'PASS' if gate else 'FAIL'}\n")

# ---------- grid ----------
RES = {}
gm = open(f"{OUT}/grid-months.csv", "w", newline="")
gmw = csv.writer(gm)
gmw.writerow(["base", "adef", "var", "A", "month", "stops_n", "stops_usd", "small_n", "small_usd", "wins_n", "wins_usd", "pnl", "base_pnl", "delta"])
for name in B:
    for ad in ADEF:
        for y in ("2025", "2026"):
            rows = yr(name, y)
            bq = BS[(name, y)]
            pnl = [r["pnl"] for r in rows]
            for var in VARS:
                if name not in BASES_V and not (var == "b" and ad == "A1"):
                    continue
                for A in GRID:
                    w = weights(rows, var, A, ad)
                    q = stats(rows, w, y, name)
                    nz = null(pnl, w)
                    d = q["tot"] - bq["tot"]
                    q.update(d=d, ex=d - nz.mean(), p=float((nz >= d).mean()), nch=sum(1 for x in w if x != 1.0),
                             q95=float(np.percentile(nz, 95)), qmed=float(np.median(nz)))
                    for c in ("stop", "small", "win"):  # removed / reweighted counts and expectation under the random permutation
                        q[c + "_ch"] = sum(1 for r, x in zip(rows, w) if x != 1.0 and r["cl"] == c)
                        q[c + "_exp"] = q["nch"] * bq[c][0] / max(len(rows), 1)
                    # without the top 3 changed trades (by |Δ contribution|)
                    contrib = sorted(((x - 1.0) * r["pnl"] for r, x in zip(rows, w) if x != 1.0), key=lambda v: -abs(v))
                    q["d_wo3"] = d - sum(sorted(contrib, reverse=True)[:3]) if contrib else 0.0
                    q["fired"] = [r for r, x in zip(rows, w) if x != 1.0]
                    RES[(name, ad, y, var, A)] = q
                    for m in sorted(set(bq["mon"]) | set(q["mon"])):
                        mm, mb = q["mon"].get(m), bq["mon"].get(m)
                        mm = mm or dict(stop=[0, 0], small=[0, 0], win=[0, 0], tot=0)
                        mb = mb or dict(tot=0)
                        gmw.writerow([name, ad, var, A, m, mm["stop"][0], f"{mm['stop'][1]:.2f}", mm["small"][0], f"{mm['small'][1]:.2f}", mm["win"][0],
                                      f"{mm['win'][1]:.2f}", f"{mm['tot']:.2f}", f"{mb['tot']:.2f}", f"{mm['tot'] - mb['tot']:.2f}"])
gm.close()


def mcount(q, bq):
    ms = set(bq["mon"]) | set(q["mon"])
    p = sum(1 for m in ms if q["mon"].get(m, {"tot": 0})["tot"] - bq["mon"].get(m, {"tot": 0})["tot"] > 0.005)
    n = sum(1 for m in ms if q["mon"].get(m, {"tot": 0})["tot"] - bq["mon"].get(m, {"tot": 0})["tot"] < -0.005)
    return p, n


# ---------- 1. power of (b) ----------
o.append("\n## 1. (b) skip young (A1) after a small loss ≤ 7 d: random-skip null and power of the 2026 check\n\n"
         "power = share of 10 000 draws of n26 trades from the 2025 fired set (with replacement) whose ΔΣ > the 95th percentile of the 2026 random-skip null; "
         "E[Δ26] = n26 × the 2025 mean ΔΣ per fired trade; null sd from the 2026 random-skip draws.\n\n"
         "| base | A | 2025 fired · stops cut (exp.) · small cut (exp.) · wins cut (exp.) | 2025 ΔΣ (excess; P) | 2026 fired · stops cut (exp.) · small cut (exp.) · wins cut (exp.) | 2026 ΔΣ (excess; P) | E[Δ26] if 2025 held · null sd | power | class |\n|---|---|---|---|---|---|---|---|---|\n")
POW = {}
for name in B:
    for A in GRID:
        q5, q6 = RES[(name, "A1", "2025", "b", A)], RES[(name, "A1", "2026", "b", A)]
        f25 = np.array([-r["pnl"] for r in q5["fired"]])
        n26 = q6["nch"]
        rows26 = yr(name, "2026")
        p26 = np.array([r["pnl"] for r in rows26])
        if n26 and len(f25):
            boot = f25[RNG.integers(0, len(f25), (NDRAW, n26))].sum(axis=1)
            nz = -p26[np.argpartition(RNG.random((NDRAW, len(p26))), n26 - 1, axis=1)[:, :n26]].sum(axis=1)
            pw = float((boot > np.percentile(nz, 95)).mean())
            e26, sd = n26 * f25.mean(), nz.std()
        else:
            pw, e26, sd = 0.0, 0.0, 0.0
        POW[(name, A)] = pw
        cls = "blind (power < 0,8)" if pw < 0.8 else ("fail stands" if q6["d"] <= q6["qmed"] else "seen")
        c5 = f"{q5['nch']} · {q5['stop_ch']} ({q5['stop_exp']:.1f}) · {q5['small_ch']} ({q5['small_exp']:.1f}) · {q5['win_ch']} ({q5['win_exp']:.1f})"
        c6 = f"{q6['nch']} · {q6['stop_ch']} ({q6['stop_exp']:.1f}) · {q6['small_ch']} ({q6['small_exp']:.1f}) · {q6['win_ch']} ({q6['win_exp']:.1f})"
        o.append(f"| {name} | {A} | {c5} | {q5['d']:+.1f} ({q5['ex']:+.1f}; {q5['p']:.2f}) | {c6} | {q6['d']:+.1f} ({q6['ex']:+.1f}; {q6['p']:.2f}) | {e26:+.1f} · {sd:.1f} | {pw:.2f} | {cls} |\n")
# union of 2026 fired trades over K0 / K0N / K0h / K0z (dedupe coin + entry minute)
o.append("\n### Union of the 2026 fired trades (K0 ∪ K0N ∪ K0h ∪ K0z, dedupe coin + entry minute), A1\n\n| A | unique fired | stops · small · wins | Σ pnl of fired $ | months fired |\n|---|---|---|---|---|\n")
for A in GRID:
    u = {}
    for name in ("K0", "K0N", "K0h", "K0z"):
        for r in RES[(name, "A1", "2026", "b", A)]["fired"]:
            u.setdefault((r["sym"], r["ent"] // 60000), r)
    v = list(u.values())
    cc = collections.Counter(r["cl"] for r in v)
    mo = collections.Counter(r["day"][:7] for r in v)
    o.append(f"| {A} | {len(v)} | {cc['stop']} · {cc['small']} · {cc['win']} | {sum(r['pnl'] for r in v):+.1f} | {', '.join(f'{k[5:]}:{n}' for k, n in sorted(mo.items()))} |\n")
# fired trade lists 2026 (K0, K0z) at A = 365
o.append("\n### 2026 fired trades, A1 = 365 (K0 / K5N / K0z)\n\n| base | day | coin | age d | class | $ |\n|---|---|---|---|---|---|\n")
for name in ("K0", "K5N", "K0z"):
    for r in RES[(name, "A1", "2026", "b", 365)]["fired"]:
        o.append(f"| {name} | {r['day']} | {r['sym']} | {r['A1']} | {r['cl']} | {r['pnl']:+.2f} |\n")

# ---------- 2/3. grid per definition ----------
for ad in ADEF:
    o.append(f"\n## Grid, age {ad} (K0 · K5N)\n\n| base | year | var | A | changed n | stops n · $ (changed; exp.) | small n · $ (changed; exp.) | wins n · $ (changed; exp.) | Σ $ (Δ; excess vs random; P) | Δ w/o top 3 | dd $ (%) | hi | max d to high · WR · Sharpe · stops× · minuses× · minuses n · stops n · R:R | months Δ + / − |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n")
    for name in BASES_V:
        for y in ("2025", "2026"):
            bq = BS[(name, y)]
            for var in VARS:
                for A in GRID:
                    q = RES[(name, ad, y, var, A)]
                    mp, mn = mcount(q, bq)
                    cs = [f"{q[c][0]} · {q[c][1]:+.0f} ({q[c + '_ch']}; {q[c + '_exp']:.1f})" for c in ("stop", "small", "win")]
                    o.append(f"| {name} | {y} | {var} | {A} | {q['nch']} | {cs[0]} | {cs[1]} | {cs[2]} | {q['tot']:+.1f} ({q['d']:+.1f}; {q['ex']:+.1f}; {q['p']:.2f}) | {q['d_wo3']:+.1f} | "
                             f"{q['dd']:.0f} ({100 * q['dd'] / 500:.0f} %) | {q['hi']} | {lstr(q)} | {mp} / {mn} |\n")

# ---------- 4. pick → check ----------
o.append("\n## Pick on one year → check the other (PS-1232: ΔΣ > 0, excess > 0, dd ≤ 1,2 ×, gap ≤ base + 7 d)\n\n| def | base | var | pick year | pick A | ΔΣ pick | check: ΔΣ (excess) | dd / base | owner metrics var / base | check |\n|---|---|---|---|---|---|---|---|---|---|\n")
VERD = collections.defaultdict(dict)
PICK = {}
for ad in ADEF:
    for name in BASES_V:
        for var in VARS:
            for S, T in (("2025", "2026"), ("2026", "2025")):
                d = {A: RES[(name, ad, S, var, A)]["d"] for A in GRID}
                ok = [A for i, A in enumerate(GRID) if d[A] > 0 and all(d[GRID[j]] > 0 for j in (i - 1, i + 1) if 0 <= j < len(GRID))]
                if not ok:
                    VERD[(ad, var, S)][name] = False
                    o.append(f"| {ad} | {name} | {var} | {S} | no plateau | {max(d.values()):+.1f} max | – | – | – | – |\n")
                    continue
                A = max(ok, key=lambda x: d[x])
                q, bT = RES[(name, ad, T, var, A)], BS[(name, T)]
                p = q["d"] > 0 and q["ex"] > 0 and q["dd"] <= 1.2 * bT["dd"] and q["gap"] <= bT["gap"] + 7
                VERD[(ad, var, S)][name] = p
                PICK[(ad, name, var, S)] = A
                o.append(f"| {ad} | {name} | {var} | {S} | {A} | {d[A]:+.1f} | {q['d']:+.1f} ({q['ex']:+.1f}) | {q['dd']:.0f} / {bT['dd']:.0f} | {lstr(q)} / {lstr(bT)} | {'PASS' if p else 'fail'} |\n")
o.append("\n| def | var | 2025 → 2026 | 2026 → 2025 | class |\n|---|---|---|---|---|\n")
CLS = {}
for ad in ADEF:
    for var in VARS:
        x1 = all(VERD[(ad, var, "2025")].get(n, False) for n in BASES_V)
        x2 = all(VERD[(ad, var, "2026")].get(n, False) for n in BASES_V)
        CLS[(ad, var)] = "holds" if x1 and x2 else "candidate" if x1 or x2 else "не подтверждено"
        o.append(f"| {ad} | {var} | {'K0 + K5N PASS' if x1 else 'no'} | {'K0 + K5N PASS' if x2 else 'no'} | {CLS[(ad, var)]} |\n")

# ---------- months for every (def A1) variant at A = 90 and 365 and at picks ----------
# ---------- months: picked rows + a / b at A = 30 and 90 (A1) ----------
MROWS = sorted({(ad, name, var, A) for (ad, name, var, S), A in PICK.items()} | {("A1", n, v, A) for n in BASES_V for v in ("a", "b") for A in (30, 90)})
o.append("\n## Months: base → variant (stops n · $ | small n · $ | wins n · $ | Δ $); picked rows + (a) / (b) A1 at 30 and 90\n")
fm = lambda t: f"{t[0]} · {t[1]:+.0f}"
for ad, name, var, A in MROWS:
    o.append(f"\n### {name} {var} {ad} A = {A}\n\n| month | base stops | var stops | base small | var small | base wins | var wins | Δ $ | base: owner metrics | var: owner metrics |\n|---|---|---|---|---|---|---|---|---|---|\n")
    for y in ("2025", "2026"):
        bq, q = BS[(name, y)], RES[(name, ad, y, var, A)]
        for m in sorted(bq["mon"]):
            b_, v_ = bq["mon"][m], q["mon"].get(m, dict(stop=[0, 0], small=[0, 0], win=[0, 0], tot=0))
            o.append(f"| {m} | {fm(b_['stop'])} | {fm(v_['stop'])} | {fm(b_['small'])} | {fm(v_['small'])} | {fm(b_['win'])} | {fm(v_['win'])} | {v_['tot'] - b_['tot']:+.1f} | {mstr(b_['om'])} | {mstr(v_['om']) if 'om' in v_ else '–'} |\n")

# ---------- age buckets with a random-bucket null (stops) ----------
BK = [(0, 5), (5, 10), (10, 20), (20, 30), (30, 40), (40, 50), (50, 60), (60, 90), (90, 180), (180, 365), (365, 10**6)]
o.append("\n## Age buckets (A1): trades, stops n · $ (expected; P random ≥ obs), small n · $, wins n · $, Σ $\n\n| base | year | age d | trades | stops n · $ (exp.; P) | small n · $ | wins n · $ | Σ $ |\n|---|---|---|---|---|---|---|---|\n")
for name in BASES_V + ["K0N"]:
    for y in ("2025", "2026"):
        rows = yr(name, y)
        isst = np.array([r["cl"] == "stop" for r in rows])
        for a_, b_ in BK:
            sub = [r for r in rows if a_ <= r["A1"] < b_]
            if not sub:
                continue
            k = len(sub)
            ns = sum(1 for r in sub if r["cl"] == "stop")
            draws = isst[np.argpartition(RNG.random((NDRAW, len(rows))), k - 1, axis=1)[:, :k]].sum(axis=1)
            cc = {c: (sum(1 for r in sub if r["cl"] == c), sum(r["pnl"] for r in sub if r["cl"] == c)) for c in ("stop", "small", "win")}
            o.append(f"| {name} | {y} | {a_}–{b_ if b_ < 10**6 else '∞'} | {k} | {cc['stop'][0]} · {cc['stop'][1]:+.0f} ({k * isst.mean():.1f}; {(draws >= ns).mean():.2f}) | "
                     f"{cc['small'][0]} · {cc['small'][1]:+.0f} | {cc['win'][0]} · {cc['win'][1]:+.0f} | {sum(r['pnl'] for r in sub):+.1f} |\n")
o.append("\n### Stops on coins 20–30 d (A1), list\n\n| base | day | coin | age d | $ |\n|---|---|---|---|---|\n")
for name in BASES_V:
    for r in B[name]:
        if 20 <= r["A1"] < 30 and r["cl"] == "stop":
            o.append(f"| {name} | {r['day']} | {r['sym']} | {r['A1']} | {r['pnl']:+.1f} |\n")

# ---------- regime switch for skip young < 30 d (PS-1234) ----------
TF = set()
for ln in open("/data/p42-tk621/universe/symbols-tradfi.txt"):
    TF.update(x for x in ln.strip().replace(",", " ").split() if x)
STARTS = sorted(a for s_, rs in RUNS.items() if s_ not in TF for a, b in rs)
F46 = {}
for r in csv.DictReader(open("/data/tk957/tk946-trades.csv")):
    F46[(r["base"], r["sym"], int(r["ent"]))] = (r["R6"] == "True", r["R3"] == "True")
for name in BASES_V:
    rows = B[name]  # sorted by entry
    prev = (False, False)
    ents = [r["ent"] for r in rows]
    for i, r in enumerate(rows):
        f = F46.get((name, r["sym"], r["ent"]))
        if f is None:
            f = prev
            src_cnt["f46_fill"] += 1
        prev = f
        r["G4a"], r["G4b"] = (not f[0]), (not f[1])
        j = bisect.bisect_left(ents, r["ent"] - 30 * DAYMS)
        last = rows[j:i]
        r["G1"] = sum(x["A1"] < 30 for x in last) / len(last) if last else 0.0
        clo = [x for x in rows[:i] if x["ext"] < r["ent"] and x["A1"] < 90][-20:]
        r["G2"] = sum(x["cl"] == "stop" for x in clo)
        d = D(r["day"])
        r["G3"] = bisect.bisect_right(STARTS, d) - bisect.bisect_right(STARTS, d - dt.timedelta(days=30))
GF = [("G1a", lambda r: r["G1"] >= 0.30), ("G1b", lambda r: r["G1"] >= 0.45), ("G2a", lambda r: r["G2"] >= 3), ("G2b", lambda r: r["G2"] >= 4),
      ("G3a", lambda r: r["G3"] >= 10), ("G3b", lambda r: r["G3"] >= 15), ("G4a", lambda r: r["G4a"]), ("G4b", lambda r: r["G4b"]), ("none (plain < 30)", lambda r: True)]
o.append(f"\n## Regime switch: skip A1 < 30 d only when the flag is on (PS-1234; market rows filled from the previous trade: {src_cnt['f46_fill']})\n\n"
         "| flag | base | year | on % of trades | fired | stops cut (exp.) | small cut (exp.) | wins cut (exp.) | new highs base → var | owner metrics var (base) | ΔΣ $ | dd % | pass year |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n")
GV = collections.defaultdict(dict)
for gname, gf in GF:
    for name in BASES_V:
        oky = []
        for y in ("2025", "2026"):
            rows = yr(name, y)
            bq = BS[(name, y)]
            w = [0.0 if (r["A1"] < 30 and gf(r)) else 1.0 for r in rows]
            q = stats(rows, w, y, name)
            nf = sum(1 for x in w if x == 0)
            share = nf / len(rows)
            cut = {c: bq[c][0] - q[c][0] for c in ("stop", "small", "win")}
            exp = {c: share * bq[c][0] for c in ("stop", "small", "win")}
            on = 100 * sum(1 for r in rows if gf(r)) / len(rows)
            if nf < 10:
                py = "blind"
            else:
                py = "PASS" if (cut["stop"] >= exp["stop"] and q["hi"] >= bq["hi"] and q["gap"] <= bq["gap"] + 7) else "fail"
            oky.append(py)
            o.append(f"| {gname} | {name} | {y} | {on:.0f} % | {nf} | {cut['stop']} ({exp['stop']:.1f}) | {cut['small']} ({exp['small']:.1f}) | {cut['win']} ({exp['win']:.1f}) | "
                     f"{bq['hi']} → {q['hi']} | {lstr(q)} ({lstr(bq)}) | {q['tot'] - bq['tot']:+.1f} | {100 * q['dd'] / 500:.0f} | {py} |\n")
            RES[(name, "G", y, gname, 30)] = q
        GV[gname][name] = oky
o.append("\n| flag | K0 2025 / 2026 | K5N 2025 / 2026 | class |\n|---|---|---|---|\n")
for gname, _ in GF:
    k0, k5 = GV[gname]["K0"], GV[gname]["K5N"]
    okb = lambda v: "fail" not in v and "PASS" in v
    cls = "holds" if (k0 == ["PASS", "PASS"] and k5 == ["PASS", "PASS"]) else "candidate" if okb(k0) and okb(k5) else "не подтверждено"
    o.append(f"| {gname} | {' / '.join(k0)} | {' / '.join(k5)} | {cls} |\n")

# ---------- search: variants that shorten the long stretches on both bases in both years ----------
o.append("\n## Search (PS amendment 4): rows with max days to a new high ≤ base, stops in a row ≤ base, minuses in a row ≤ base, Sharpe ≥ base — on K0 and K5N in BOTH years\n\n"
         "| row | K0 2025 | K0 2026 | K5N 2025 | K5N 2026 |\n|---|---|---|---|---|\n")
keys = sorted({k[1:] for k in [(None,) + (kk[1], kk[3], kk[4]) for kk in RES]})
nsearch = nfound = 0
for ad, var, A in keys:
    try:
        qs_ = [RES[(n, ad, y, var, A)] for n in BASES_V for y in ("2025", "2026")]
    except KeyError:
        continue
    nsearch += 1
    bs_ = [BS[(n, y)] for n in BASES_V for y in ("2025", "2026")]
    if all(q["om"]["gap"] <= b["om"]["gap"] and q["om"]["ss"] <= b["om"]["ss"] and q["om"]["ms"] <= b["om"]["ms"] and q["om"]["sh"] >= b["om"]["sh"] for q, b in zip(qs_, bs_)):
        nfound += 1
        o.append(f"| {var} {ad} A {A} | " + " | ".join(f"{lstr(q)} ({lstr(b)})" for q, b in zip(qs_, bs_)) + " |\n")
o.append(f"\nRows searched: {nsearch}; found: {nfound}.\n")

# ---------- pivot age ----------
o.append("\n## Pivot age (A4): entry − earliest member pivot, d (traded setups, K0)\n\n")
gaps = [r["piv_gap"] for r in B["K0"] if r["piv_gap"] is not None]
qs = np.percentile(gaps, [0, 25, 50, 75, 90, 95, 99, 100])
o.append("min / p25 / p50 / p75 / p90 / p95 / p99 / max: " + " / ".join(f"{x:.2f}" for x in qs) + f" (n {len(gaps)})\n\n")
o.append("| A | K0 2025 young A1 / A4 / A4 ∧ ¬A1 | K0 2026 young A1 / A4 / A4 ∧ ¬A1 | K5N 2025 | K5N 2026 |\n|---|---|---|---|---|\n")
for A in GRID:
    cells = []
    for name in BASES_V:
        for y in ("2025", "2026"):
            rows = yr(name, y)
            cells.append(f"{sum(r['A1'] < A for r in rows)} / {sum(r['A4'] < A for r in rows)} / {sum(r['A4'] < A and r['A1'] >= A for r in rows)}")
    o.append(f"| {A} | " + " | ".join(cells) + " |\n")
allc = list(csv.DictReader(open("/data/tk957/ftab/piv.csv")))
cg = np.array([(int(r["abs_ms"]) - int(r["first_piv_ms"])) / DAYMS for r in allc])
o.append(f"\nAll candidates (phase 1, {len(allc)}): entry − earliest pivot p50 {np.median(cg):.2f} d, p95 {np.percentile(cg, 95):.2f}, max {cg.max():.2f}\n")

# ---------- engine re-run vs trade-list removal ----------
EK = {"e": "a", "p": "a", "b": "b"}
EDEF = {"e": "A1", "p": "A4", "b": "A1"}
EAS = [5, 10, 20, 30, 40, 50, 60, 90, 180, 365]
if os.path.exists("/data/tk957/skip/y12/done"):
    o.append("\n## Engine re-run of the skip (freed slots / levels; fwd excluded both sides) vs trade-list removal\n\n"
             "| base | year | kind | A | engine trades | engine stops n · $ | small n · $ | wins n · $ | Σ $ (Δ engine) | Δ removal | added by freed slots: n · stops · small · wins · $ | dd $ (%) | hi | max d to high · WR · Sharpe · stops× · minuses× · minuses n · stops n · R:R | months Δ + / − |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n")
    ENG = {}
    for name, pre in (("K0", "c0"), ("K5N", "c5")):
        for y in ("2025", "2026"):
            base_rows = [r for r in yr(name, y) if r["w"] != "fwd"]
            bq = stats(base_rows, [1.0] * len(base_rows), y, name)
            bkeys = {(r["sym"], r["ent"]) for r in base_rows}
            for kind in "epb":
                for A in EAS:
                    rows = []
                    for w, t0, lo, hi in C.W25 + C.W26:
                        if w == "fwd" or not lo.startswith(y):
                            continue
                        rows += C.ld(f"/data/tk957/skip/{w}/{pre}{kind}{A}", w, t0, lo, hi)
                    q = stats(rows, [1.0] * len(rows), y, name)
                    wrem = weights(base_rows, EK[kind], A, EDEF[kind])
                    qr = stats(base_rows, wrem, y, name)
                    add = [r for r in rows if (r["sym"], r["ent"]) not in bkeys]
                    ca = collections.Counter(r["cl"] for r in add)
                    mp, mn = mcount(q, bq)
                    ENG[(name, y, kind, A)] = q["tot"] - bq["tot"]
                    s3 = fmt(q)
                    o.append(f"| {name} | {y} | {kind} | {A} | {q['n']} | {s3[0]} | {s3[1]} | {s3[2]} | {q['tot']:+.1f} ({q['tot'] - bq['tot']:+.1f}) | {qr['tot'] - bq['tot']:+.1f} | "
                             f"{len(add)} · {ca['stop']} · {ca['small']} · {ca['win']} · {sum(r['pnl'] for r in add):+.1f} | {q['dd']:.0f} ({100 * q['dd'] / 500:.0f} %) | {q['hi']} | {lstr(q)} | {mp} / {mn} |\n")
    o.append("\n### Engine pick → check (PS-1232 rule without the excess term)\n\n| base | kind | pick year | pick A | Δ pick | Δ check |\n|---|---|---|---|---|---|\n")
    for name in BASES_V:
        for kind in "epb":
            for S, T in (("2025", "2026"), ("2026", "2025")):
                d = {A: ENG[(name, S, kind, A)] for A in EAS}
                ok = [A for i, A in enumerate(EAS) if d[A] > 0 and all(d[EAS[j]] > 0 for j in (i - 1, i + 1) if 0 <= j < len(EAS))]
                if not ok:
                    o.append(f"| {name} | {kind} | {S} | no plateau | {max(d.values()):+.1f} max | – |\n")
                else:
                    A = max(ok, key=lambda x: d[x])
                    o.append(f"| {name} | {kind} | {S} | {A} | {d[A]:+.1f} | {ENG[(name, T, kind, A)]:+.1f} |\n")
open(f"{OUT}/age2.md", "w").write("".join(o))
json.dump({f"{k[0]}|{k[1]}": v for k, v in CLS.items()}, open(f"{OUT}/classes.json", "w"), ensure_ascii=False, indent=1)
print("gate", gate, "classes", CLS)
