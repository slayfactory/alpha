"""TK-1125 P0 (no engine): the critic's tail rule of record §1.2 with its null (random refusal), the book in %, the own-capital and floating drawdown columns, the two halves of the month.
On the fills of the three cells of the P3 run (E1 ungated reference, R2 base, R0's gate cell). Numpy only.
Usage: python -I p0_tail.py <data/wick-only dir> <run-grid-p3.npz (R2 engine)> <run-grid-p3r3.npz (R3 engine)> <out dir>
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»

The rule (critic §1.2, per cell, against the ungated reference of the same month AND against the episode-level random refusal at the cell's own fill share):
  (i)   episodes worse than -2 % of the coin's one capital, with and without the worst coin (UAI: the largest drawdown of the reference);
  (ii)  the sum of the ten worst episodes (% of the coin's one capital), the same two ways;
  (iii) the book's realised drawdown in % of the book's own capital (the most positions open at one instant of the book x 500 $).
  «Lower» = better than 95 % of the null's draws (share of draws at least as good <= 5 %) on (i) or (ii) WITHOUT the worst coin. Cost column: the ex-UAI money against the same null's p95, not a pooled bar.
The null = the E1 reference's fills, each refused at random with the cell's refused share q = 1 - fills(cell) / fills(E1): `by fill` (one coin of one fill at a time) and `by episode` (whole episodes), 1 000 draws, seed 7."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import p3_lib as L

R, NPZ, NPZ3, OUT = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
os.makedirs(OUT, exist_ok=True)
fills, mtm, fmin, cap, own, trades_e1, e1coins, CTRL = L.load_run(R, NPZ, NPZ3)
NDRAW = 1000
BIG = sorted(c for c, n in trades_e1.items() if n >= 30)       # the E1 base's >= 30-trade coins (17)
f1 = fills["E1"]
Q = {b: 1.0 - len(fills[b]["t_in"]) / len(f1["t_in"]) for b in ("R2", "R0G")}


def per_coin_dd(f):
    """{coin: realised dd % of the coin's one capital}"""
    u = L.usd_of(f)
    return {c: L.dd_real(f["t_out"][ix], u[ix]) / cap[c] * 100 for c, ix in L.by_coin(f).items()}


def ep_list(f):
    """[(episode net % of one capital, coin, n fills, t of the first fill)] over all coins."""
    u = L.usd_of(f)
    out = []
    for c, ix in L.by_coin(f).items():
        for e in L.episodes_idx(f["t_in"][ix], f["t_out"][ix]):
            ee = ix[e]
            out.append((float(u[ee].sum() / cap[c] * 100), c, len(ee), float(f["t_in"][ee[0]])))
    return out


def book(f):
    """The realised book: sum of net $, drawdown $, most positions open at once (an exit at the instant of an entry is closed first), worst day $, days below zero / days with a fill."""
    u = L.usd_of(f)
    o = np.argsort(f["t_out"], kind="stable")
    cum = np.concatenate([[0.0], np.cumsum(u[o])])
    dd = float((np.maximum.accumulate(cum) - cum).max())
    mc = L.em.max_concurrent(f["t_in"], f["t_out"])
    day = {}
    for t, v in zip(f["t_out"], u):
        d = int((t - L.MS0) // L.DAY)
        day[d] = day.get(d, 0.0) + v
    dv = np.array(sorted(day.values()))
    K = sum(cap[c] for c in np.unique(f["coin"]))
    return dict(net=float(cum[-1]), dd=dd, maxopen=mc, bookcap=mc * L.POS, K=K, worst_day=float(dv.min()), neg_days=int((dv < 0).sum()), days=len(dv))


def stats_of(f, exc=L.UAI, e1dd=None):
    """The ten statistics of one set of fills (a cell or one draw) -> dict."""
    d = per_coin_dd(f)
    eps = ep_list(f)
    allv = sorted(v for v, *_ in eps)
    exv = sorted(v for v, c, *_ in eps if c != exc)
    dv = sorted(d.values(), reverse=True)
    exd = [v for c, v in d.items() if c != exc]
    bk = book(f)
    u = L.usd_of(f)
    return dict(dd_max=dv[0] if dv else 0.0, dd_max_ex=max(exd) if exd else 0.0, n_eps_2=sum(v < -2 for v in allv), n_eps_2_ex=sum(v < -2 for v in exv), worst10=sum(allv[:10]), worst10_ex=sum(exv[:10]),
                top5_dd=sum(dv[:5]), book_dd_pct=bk["dd"] / bk["bookcap"] * 100 if bk["bookcap"] else 0.0, money_ex=float(u[f["coin"] != exc].sum()),
                big_lower=sum(d.get(c, 0.0) < e1dd[c] - 1e-9 for c in BIG) if e1dd else 0)


# ---------------------------------------------------------------------------- the null, vectorised on the E1 reference
u1 = L.usd_of(f1)
coins1 = sorted(np.unique(f1["coin"]))
cix = L.by_coin(f1)
E1DD = per_coin_dd(f1)
OIDX = {}
arr = {}                                                        # per coin: usd in exit order, episode id in exit order, n episodes
for c in coins1:
    ix = cix[c]
    eps = L.episodes_idx(f1["t_in"][ix], f1["t_out"][ix])
    eid = np.zeros(len(ix), np.int64)
    for k, e in enumerate(eps):
        eid[e] = k
    o = np.argsort(f1["t_out"][ix], kind="stable")
    arr[c] = (u1[ix][o], eid[o], len(eps))
    OIDX[c] = ix[o]
# the book of a draw: events in time order (an exit before an entry at one instant), the exit order of all fills
n1 = len(u1)
ev_t = np.concatenate([f1["t_in"], f1["t_out"]])
ev_s = np.concatenate([np.ones(n1), -np.ones(n1)])
ev_i = np.concatenate([np.arange(n1), np.arange(n1)])
eo = np.lexsort((ev_s, ev_t))
ev_i, ev_s = ev_i[eo], ev_s[eo]
xo = np.argsort(f1["t_out"], kind="stable")
coin_pos = {c: np.where(f1["coin"] == c)[0] for c in coins1}


def draw_stats(keep_by_coin, keep_all, exc=L.UAI):
    dd = {}
    exl = []
    alll = []
    for c in coins1:
        usd, ei, ne = arr[c]
        k = keep_by_coin[c]
        v = usd * k
        cum = np.concatenate([[0.0], np.cumsum(v)])
        dd[c] = float((np.maximum.accumulate(cum) - cum).max()) / cap[c] * 100
        el = np.bincount(ei, weights=v, minlength=ne) / cap[c] * 100
        present = np.bincount(ei, weights=k.astype(float), minlength=ne) > 0           # an episode with no kept fill is no episode
        el = el[present]
        alll.extend(el.tolist())
        if c != exc:
            exl.extend(el.tolist())
    alll.sort()
    exl.sort()
    s = sorted(dd.values(), reverse=True)
    w = keep_all[ev_i] * ev_s
    mx = float(np.cumsum(w).max())
    cum = np.concatenate([[0.0], np.cumsum((u1 * keep_all)[xo])])
    bdd = float((np.maximum.accumulate(cum) - cum).max())
    mon = sum((arr[c][0] * keep_by_coin[c]).sum() for c in coins1 if c != exc)
    return dict(dd_max=s[0], dd_max_ex=max(v for c, v in dd.items() if c != exc), n_eps_2=sum(v < -2 for v in alll), n_eps_2_ex=sum(v < -2 for v in exl), worst10=sum(alll[:10]), worst10_ex=sum(exl[:10]), top5_dd=sum(s[:5]),
                book_dd_pct=bdd / (mx * L.POS) * 100 if mx > 0 else 0.0, money_ex=float(mon), big_lower=sum(dd[c] < E1DD.get(c, 0.0) - 1e-9 for c in BIG))


def null(q, mode, seed=7):
    rng = np.random.default_rng(seed)
    rows = []
    for _ in range(NDRAW):
        if mode == "fill":
            kc = {c: rng.random(len(arr[c][0])) >= q for c in coins1}
        else:
            kc = {c: (rng.random(arr[c][2]) >= q)[arr[c][1]] for c in coins1}
        keep_all = np.ones(n1)
        for c in coins1:
            keep_all[OIDX[c]] = kc[c]                              # arr[c] is in the coin's exit order: OIDX maps it back to the fill index of the E1 arrays
        rows.append(draw_stats(kc, keep_all))
    return rows


STAT = [("dd_max", "largest coin drawdown, % of one capital", -1), ("dd_max_ex", "largest coin drawdown without UAI, %", -1), ("n_eps_2", "episodes worse than -2 %, all coins", -1), ("n_eps_2_ex", "episodes worse than -2 % without UAI", -1),
        ("worst10", "sum of the ten worst episodes, pp", 1), ("worst10_ex", "sum of the ten worst episodes without UAI, pp", 1), ("top5_dd", "sum of the five largest coin drawdowns, pp", -1), ("book_dd_pct", "book realised drawdown, % of the book's own capital", -1),
        ("money_ex", "ex-UAI money, $", 1), ("big_lower", "17 big coins with a lower drawdown than E1", 1)]
refs = stats_of(f1, e1dd=E1DD)
OBS = {b: stats_of(fills[b], e1dd=E1DD) for b in L.CELLS}
NULL = {}
for b in ("R2", "R0G"):
    for mode in ("fill", "episode"):
        NULL[(b, mode)] = null(Q[b], mode)
        print(f"null {b} {mode} done q={Q[b]:.3f}", flush=True)

# ---------------------------------------------------------------------------- table 1: the rule
heads = ["base", "statistic", "observed", "E1 reference", "null by episode p5", "p50", "p95", "draws at least as good, %", "null by fill p5", "p50", "p95", "draws at least as good, %"]
rows, verdict = [], {}
for b in ("R2", "R0G"):
    for key, nm, good in STAT:
        o = OBS[b][key]
        ne = np.array([r[key] for r in NULL[(b, "episode")]])
        nf = np.array([r[key] for r in NULL[(b, "fill")]])
        sh = lambda a: float(((a >= o - 1e-9).mean() if good > 0 else (a <= o + 1e-9).mean()) * 100)
        rows.append([b, nm, o, refs[key], np.percentile(ne, 5), np.percentile(ne, 50), np.percentile(ne, 95), sh(ne), np.percentile(nf, 5), np.percentile(nf, 50), np.percentile(nf, 95), sh(nf)])
        verdict[(b, key)] = sh(ne)
fm = {h: "{:.1f}" for h in heads[2:]}
t1 = L.md_table(heads, rows, fm)
L.write_csv(f"{OUT}/p0-tail-rule.csv", heads, rows)

# the verdict of the rule
vr = []
for b in ("R2", "R0G"):
    a = verdict[(b, "n_eps_2_ex")] <= 5.0
    c_ = verdict[(b, "worst10_ex")] <= 5.0
    low = a or c_
    mon = verdict[(b, "money_ex")] <= 5.0
    vr.append([b, f"{OBS[b]['n_eps_2_ex']} (null p5 / p50 / p95 {np.percentile([r['n_eps_2_ex'] for r in NULL[(b, 'episode')]], 5):.0f} / {np.percentile([r['n_eps_2_ex'] for r in NULL[(b, 'episode')]], 50):.0f} / {np.percentile([r['n_eps_2_ex'] for r in NULL[(b, 'episode')]], 95):.0f})", "yes" if a else "no",
               f"{OBS[b]['worst10_ex']:.1f} pp", "yes" if c_ else "no", "lower" if low else "not shown lower", f"{OBS[b]['money_ex'] / refs['money_ex'] * 100:.1f} % of E1; draws at least as good {verdict[(b, 'money_ex')]:.1f} %", "above p95" if mon else "inside the null"])
t1b = L.md_table(["base", "(i) episodes < -2 % w/o UAI", "(i) better than 95 % of draws", "(ii) ten worst w/o UAI", "(ii) better than 95 % of draws", "the rule", "cost: ex-UAI money", "money vs the null"], vr)

# ---------------------------------------------------------------------------- table 2: the four episodes and the worst episodes
eprows = []
for b in ("E1", "R2", "R0G"):
    el = sorted(ep_list(fills[b]))[:5]
    for v, c, n, t in el:
        eprows.append([b, c[:-4], f"{v:.1f}", n, f"{__import__('datetime').datetime.fromtimestamp(t / 1e3, __import__('datetime').timezone.utc):%d.%m %H:%M}"])
t2 = L.md_table(["base", "coin", "episode net, % of the coin's one capital", "fills", "first fill (UTC)"], eprows)

# ---------------------------------------------------------------------------- table 3: the book in %
brow = []
for b in ("E1", "R2", "R0G"):
    bk = book(fills[b])
    ex = fills[b]["coin"] != L.UAI
    bke = book(L.sub(fills[b], ex))
    brow.append([b, len(fills[b]["t_in"]), bk["maxopen"], bk["bookcap"], bk["K"], bk["net"] / bk["bookcap"] * 100, bk["dd"] / bk["bookcap"] * 100, bk["worst_day"] / bk["bookcap"] * 100, f"{bk['neg_days']} of {bk['days']}",
                 bk["net"] / bk["K"] * 100, bk["dd"] / bk["K"] * 100, bke["net"] / bke["bookcap"] * 100, bke["dd"] / bke["bookcap"] * 100, bk["net"], bk["dd"]])
hb = ["base", "fills", "most open at once", "book capital $", "sum of coin capitals $", "net, % of book capital", "max drawdown, % of book capital", "worst day, % of book capital", "days below zero", "net, % of the sum of coin capitals",
      "max dd, % of the sum of coin capitals", "ex-UAI net, % of ex-UAI book capital", "ex-UAI max dd, % of ex-UAI book capital", "net $", "max dd $"]
t3 = L.md_table(hb, brow, {h: "{:.1f}" for h in hb[5:8] + hb[9:13]} | {"net $": "{:.0f}", "max dd $": "{:.0f}", "book capital $": "{:.0f}", "sum of coin capitals $": "{:.0f}"})
L.write_csv(f"{OUT}/p0-book.csv", hb, brow)

# ---------------------------------------------------------------------------- table 4: the two halves
def part(f, lo, hi):
    m = (f["t_in"] >= lo) & (f["t_in"] < hi)
    return L.sub(f, m)


hrow = []
for name, lo, hi in (("14.10 - 29.10 12:00", L.MS0, L.HALF), ("29.10 12:00 - 14.11", L.HALF, L.MS1 + 5 * L.DAY)):
    pe = part(fills["E1"], lo, hi)
    dde = per_coin_dd(pe)
    me_ex = L.usd_of(pe)[pe["coin"] != L.UAI].sum()
    for b in ("E1", "R2", "R0G"):
        pb = part(fills[b], lo, hi)
        if len(pb["t_in"]) == 0:
            continue
        ddb = per_coin_dd(pb)
        top = sorted(((v, c[:-4]) for c, v in ddb.items()), reverse=True)[0]
        mb_ex = L.usd_of(pb)[pb["coin"] != L.UAI].sum()
        eps = ep_list(pb)
        bk = book(pb)
        low = sum(ddb.get(c, 0.0) < v - 1e-9 for c, v in dde.items())
        high = sum(ddb.get(c, 0.0) > v + 1e-9 for c, v in dde.items())
        lowb = sum(ddb.get(c, 0.0) < dde.get(c, 0.0) - 1e-9 for c in BIG)
        highb = sum(ddb.get(c, 0.0) > dde.get(c, 0.0) + 1e-9 for c in BIG)
        hrow.append([name, b, len(pb["t_in"]), top[0], top[1], max([v for c, v in ddb.items() if c != L.UAI] or [0.0]), sum(v < -2 for v, c, *_ in eps), sum(v < -2 for v, c, *_ in eps if c != L.UAI),
                     me_ex and mb_ex / me_ex * 100 if b != "E1" else 100.0, bk["dd"] / bk["bookcap"] * 100, bk["net"] / bk["bookcap"] * 100, f"{low} / {high}" if b != "E1" else "", f"{lowb} / {highb}" if b != "E1" else "", mb_ex])
hh = ["entries (UTC)", "base", "fills", "largest dd, % of one capital", "coin", "largest dd without UAI, %", "episodes < -2 %", "episodes < -2 % w/o UAI", "ex-UAI money, % of E1 of the same half", "book dd, % of the book's capital of the half",
      "book net, % of the book's capital of the half", "coins dd lower / higher than E1 (all)", "of the 17 big", "ex-UAI net $"]
t4 = L.md_table(hh, hrow, {"ex-UAI net $": "{:.0f}"})
L.write_csv(f"{OUT}/p0-halves.csv", hh, hrow)

# ---------------------------------------------------------------------------- table 5: per coin, the standard columns on ONE capital + own capital + floating bounds (+ the MTM drawdown of the P3 run)
PH = ["coin", "trades", "net %", "gross profit %", "gross loss %", "max dd % (one capital)", "max dd % (own capital)", "floating dd % lower bound", "floating dd % upper bound", "MTM dd % (1-s marks, one capital)", "MTM dd % (own capital)", "Sharpe (daily)",
      "best trade %", "worst trade %", "max losses in a row", "win %", "MFE med %", "MFE min %", "MAE med %", "MAE worst %", "capital one $", "capital own $", "net $"]
PERCOIN = {}
for b in ("E1", "R2", "R0G"):
    f = fills[b]
    u = L.usd_of(f)
    mae_usd = f["mae_bps"] / 1e4 * L.POS
    rows = []
    for c, ix in sorted(L.by_coin(f).items(), key=lambda kv: -float(u[kv[1]].sum() / cap[kv[0]])):
        r = L.coin_row_one(f, ix, cap[c])
        lo, up = L.dd_float_bounds(f["t_in"][ix], f["t_out"][ix], u[ix], mae_usd[ix], f["sd"][ix])
        m = mtm[b].get(c, {})
        dm = m.get("dd_mtm_usd", float("nan"))
        rows.append([c[:-4] + ("" if c in e1coins else "*"), r["trades"], r["net_pct"], r["gp_pct"], r["gl_pct"], r["dd_pct"], r["dd_own_pct"], lo / cap[c] * 100, up / cap[c] * 100, dm / cap[c] * 100, dm / r["cap_own"] * 100, r["sharpe"],
                     r["best_pct"], r["worst_pct"], r["max_losses"], r["win_pct"], r["mfe_med"], r["mfe_min"], r["mae_med"], r["mae_worst"], r["cap_one"], r["cap_own"], r["net_usd"]])
    PERCOIN[b] = rows
    L.write_csv(f"{OUT}/per-coin-{b}.csv", PH, rows)
    open(f"{OUT}/per-coin-{b}.md", "w", encoding="utf-8").write(f"# {L.NAMES[b]}: per coin, % of the coin's ONE capital (E1 base capital; * = coin outside the E1 base, the largest own capital of the three bases)\n\n" +
                                                               L.md_table(PH, rows, {"capital one $": "{:.0f}", "capital own $": "{:.0f}", "net $": "{:.0f}", "Sharpe (daily)": "{:.2f}", "max losses in a row": "{:.0f}", "trades": "{:.0f}"}) + "\n")

open(f"{OUT}/p0-tables.md", "w", encoding="utf-8").write(
    "# P0 tables (no engine; fills of the three cells of the P3 run)\n\n## 1. The tail rule of the critic's §1.2 against its null (1 000 draws, seed 7; refused share q = " + ", ".join(f"{b} {Q[b]:.3f}" for b in Q) + ")\n\n" + t1 +
    "\n\n### The rule read\n\n" + t1b + "\n\n## 2. The five worst episodes of every base (net of the episode, % of the coin's one capital)\n\n" + t2 + "\n\n## 3. The book in % of its own capital\n\n" + t3 + "\n\n## 4. The two halves of the month\n\n" + t4 + "\n")
print("done P0")
