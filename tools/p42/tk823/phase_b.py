#!/usr/bin/env python3
"""TK-823, фаза Б: тесты Т1–Т6 по предрегистрации PS-1116 (поправка к PS-1115). Только готовые файлы, движок не запускается.
  python3 phase_b.py [<sqlite>]        (srv; numpy)
Таблицы sqlite: `tests` (тест, срез, метрика, значение), `power` (отбитые варианты: Δ, SE, ДИ, МРЭ, статус),
`plateau` (соседи клетки L050), `honest_days` (ряд «честного числа» L-583 по суткам).
"""
import datetime
import itertools
import math
import os
import sqlite3
import sys
from statistics import NormalDist

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import phase_a as A  # noqa: E402

D = datetime.date
ND = NormalDist()
GAMMA = 0.5772156649015329
FIX1 = "/data/p42-tk800/out-fix1"
P1, P2, PALL = ("2026-01-01", "2026-09-24"), ("2026-09-25", "2026-11-24"), ("2026-01-01", "2026-11-24")
DEV, C1, C12 = ("2026-01-01", "2026-06-30"), ("2026-07-01", "2026-09-24"), ("2026-07-01", "2026-11-24")
NAMES = {P1: "01.01–24.09", P2: "25.09–24.11", PALL: "01.01–24.11", DEV: "01.01–30.06", C1: "01.07–24.09", C12: "01.07–24.11"}
# раунд: (каталог, вариант базы или None = out-fix1/r2, [периоды решения])
ROUNDS = {
    "TK-801": ("/data/p42-tk801/out", "base", [P1]),
    "TK-808": ("/data/p42-tk808/lad", "T0", [P1, P2]),
    "TK-812": ("/data/p42-tk812/hyp", "R2", [P1, P2]),
    "TK-813 разработка": ("/data/p42-tk813/dev", "R2", [DEV]),
    "TK-814 разработка": ("/data/p42-tk814/dev", None, [DEV]),
    "TK-814 подтверждение": ("/data/p42-tk814/conf", None, [C12, C1, P2]),
    "TK-815 разработка": ("/data/p42-tk815/dev", "R2", [DEV]),
    "TK-815 подтверждение": ("/data/p42-tk815/conf", "R2", [C12, C1, P2]),
    "TK-817": ("/data/p42-tk817/v2/batch/run", "R2", [PALL]),
}


def boot(s, rng, nboot=A.NBOOT):
    n = len(s)
    b = max(1, math.ceil(n ** (1 / 3)))
    nb = math.ceil(n / b)
    starts = rng.integers(0, n, size=(nboot, nb))
    idx = (starts[:, :, None] + np.arange(b)[None, None, :]) % n
    return s[idx.reshape(nboot, -1)[:, :n]].sum(axis=1)


def emax(se, n):
    if n <= 1:
        return 0.0
    return se * ((1 - GAMMA) * ND.inv_cdf(1 - 1 / n) + GAMMA * ND.inv_cdf(1 - 1 / (n * math.e)))


def sharpe(s):
    sd = s.std(ddof=1)
    sr = s.mean() / sd if sd > 0 else 0.0
    return sr * math.sqrt(365), math.sqrt((1 + sr * sr / 2) / len(s)) * math.sqrt(365)


def pbo(r, n_splits=10):
    """Как `selection_bias.pbo` навыка (тот же алгоритм, без обрезки числа разбиений: C(10,5) = 252)."""
    chunks = np.array_split(np.arange(r.shape[0]), n_splits)
    below, logits = 0, []
    combos = list(itertools.combinations(range(n_splits), n_splits // 2))
    for tr in combos:
        te = [i for i in range(n_splits) if i not in tr]
        a = r[np.concatenate([chunks[i] for i in tr])]
        b = r[np.concatenate([chunks[i] for i in te])]
        sa = np.where(a.std(axis=0, ddof=1) > 0, a.mean(axis=0) / a.std(axis=0, ddof=1), -np.inf)
        sb = np.where(b.std(axis=0, ddof=1) > 0, b.mean(axis=0) / b.std(axis=0, ddof=1), -np.inf)
        best = int(np.argmax(sa))
        rel = (np.argsort(np.argsort(sb))[best] + 1.0) / (r.shape[1] + 1.0)
        below += rel <= 0.5
        logits.append(math.log(rel / (1 - rel)))
    return below / len(combos), float(np.median(logits)), len(combos)


def variants(root):
    vs = set()
    for w in A.WIN:
        p = f"{root}/{w}"
        if os.path.isdir(p):
            vs |= {v for v in os.listdir(p) if os.path.exists(f"{p}/{v}/short-trades.csv")}
    return sorted(vs)


def main():
    db = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk823/tk823.sqlite"
    rng = np.random.default_rng(A.SEED)
    con = sqlite3.connect(db)
    for t in ("tests", "power", "plateau", "honest_days"):
        con.execute(f"DROP TABLE IF EXISTS {t}")
    con.execute("CREATE TABLE tests (test TEXT, scope TEXT, metric TEXT, value REAL, note TEXT)")
    con.execute("CREATE TABLE power (round TEXT, variant TEXT, period TEXT, m INT, days INT, trades INT, r2_usd REAL, var_usd REAL, delta_usd REAL,"
                " se_usd REAL, lo_usd REAL, hi_usd REAL, mde80_usd REAL, useful_usd REAL, dd_r2 REAL, dd_var REAL, status TEXT)")
    con.execute("CREATE TABLE plateau (axis TEXT, side TEXT, val REAL, m1_n INT, m1_sum REAL, m2_n INT, m2_sum REAL, share_of_centre REAL, verdict TEXT)")
    con.execute("CREATE TABLE honest_days (day TEXT, engine REAL, honest REAL, honest_nocredit REAL)")

    def put(test, scope, metric, value, note=""):
        con.execute("INSERT INTO tests VALUES (?,?,?,?,?)", (test, scope, metric, float(value), note))

    r2 = A.load(FIX1, "r2")
    base = A.load(FIX1, "base")

    # ---- Т1: «честное число» L-583 по суткам ----
    t16 = sqlite3.connect("file:/data/p42-tk816/tk816.sqlite?mode=ro", uri=True)
    rows = t16.execute('SELECT day, net_engine, "mg_A4__e1", "mg_A4__e2", "mg_A4__stop:stop" FROM trades').fetchall()
    eng_raw = sum(r[1] for r in rows)
    k = 3.0 if abs(eng_raw * 3 - 569.42) < 1 else 1.0
    hon = {}
    for day, ne, e1, e2, st in rows:
        d = D.fromisoformat(day)
        h = hon.setdefault(d, [0.0, 0.0, 0.0])
        h[0] += ne * k
        h[1] += (e1 or 0) + (e2 or 0)
        h[2] += (st or 0)
    scale = None
    for sc in (1.0, 3.0):  # единица поправок: уже на 1 500 $ или на номинал движка
        tot = sum(h[0] + sc * (h[1] + h[2]) for d, h in hon.items() if d <= D(2026, 9, 24))
        if abs(tot - 137.8) < 0.1:
            scale = sc
    put("T1", "сверка", "scale_mg", scale or -1, "множитель поправок; −1 = сумма не сошлась с 137,8")
    fam = {}
    if scale:
        def ser(per, mode):
            lo, hi = D.fromisoformat(per[0]), D.fromisoformat(per[1])
            s = np.zeros((hi - lo).days + 1)
            ent = sum(h[1] for d, h in hon.items() if lo <= d <= hi) * scale
            for d, h in hon.items():
                if lo <= d <= hi:
                    e = h[1] * scale
                    if mode == "nocredit" and ent > 0:
                        e = 0.0
                    s[(d - lo).days] += h[0] + (e + h[2] * scale if mode != "engine" else 0.0)
            return s
        for d in sorted(hon):
            if d <= D(2026, 11, 24):
                per = P1 if d <= D(2026, 9, 24) else P2
                lo = D.fromisoformat(per[0])
                con.execute("INSERT INTO honest_days VALUES (?,?,?,?)", (d.isoformat(), ser(per, "engine")[(d - lo).days],
                                                                         ser(per, "honest")[(d - lo).days], ser(per, "nocredit")[(d - lo).days]))
        for per in (P1, P2):
            for mode in ("honest", "nocredit"):
                s = ser(per, mode)
                bs = boot(s, rng)
                sr, se = sharpe(s)
                g = A.dd_gaps(s)
                for m, v in (("sum_usd", s.sum()), ("lo95", np.percentile(bs, 2.5)), ("hi95", np.percentile(bs, 97.5)), ("p_le0", (bs <= 0).mean()),
                             ("sharpe", sr), ("sharpe_se", se), ("maxdd_usd", g["maxdd_usd"]), ("ph_longest_d", g["ph_longest_d"]),
                             ("ph_tail_d", g["ph_tail_d"]), ("compound_pct", 100 * (np.prod(1 + s / 500) - 1)),
                             ("top5_share", np.sort(s)[::-1][:5].sum() / s.sum() if s.sum() else float("nan")),
                             ("pos_months", sum(1 for _, a, b in A.months(*per) if ser(per, mode)[(D.fromisoformat(a) - D.fromisoformat(per[0])).days:
                                                                                                    (D.fromisoformat(b) - D.fromisoformat(per[0])).days + 1].sum() > 0))):
                    put("T1", f"{mode} {NAMES[per]}", m, v)
                if mode == "honest":
                    fam[f"честное {NAMES[per]}"] = (bs <= 0).mean()
    for per in (P1, P2):
        s = A.daily(r2, *per)
        fam[f"движок {NAMES[per]}"] = (boot(s, rng) <= 0).mean()
        dlt = s - A.daily(base, *per)
        fam[f"R2 − база {NAMES[per]}"] = (boot(dlt, rng) <= 0).mean()
    order = sorted(fam.items(), key=lambda kv: kv[1])
    run = 0.0
    for i, (name, p) in enumerate(order):
        run = max(run, min(1.0, p * (len(order) - i)))
        put("T1", name, "p_raw", p)
        put("T1", name, "p_holm", run, "доказано" if run < 0.05 else "не доказано")

    # ---- Т2: DSR ----
    def dsr(tag, s, trials):
        sr, se = sharpe(s)
        for n in trials:
            bar = emax(se, n)
            put("T2", tag, f"N={n}", (sr - bar) / se, f"Шарп {sr:.2f} SE {se:.2f} планка шума {bar:.2f} deflated {sr - bar:.2f}")
    ntrials_p1 = int(os.environ.get("TK823_N_P1", "0"))
    tr1 = [3] + ([ntrials_p1] if ntrials_p1 else [])
    dsr("движок 01.01–24.09", A.daily(r2, *P1), tr1)
    dsr("движок 25.09–24.11", A.daily(r2, *P2), [11_059_200])
    if scale:
        dsr("честное 01.01–24.09", ser(P1, "honest"), tr1)
        dsr("честное 25.09–24.11", ser(P2, "honest"), [11_059_200])

    # ---- Т3: отбитые варианты ----
    pbo_cols, pbo_names = [A.daily(r2, *PALL), A.daily(base, *PALL)], ["R2", "база"]
    for rnd, (root, bvar, periods) in ROUNDS.items():
        vs = variants(root)
        btr = A.load(root, bvar) if bvar else r2
        if bvar and not btr:
            btr = r2
        others = [v for v in vs if v != bvar and v not in ("M", "r2")]
        loaded = {v: A.load(root, v) for v in others}
        for per in periods:
            sb = A.daily(btr, *per)
            m = len(others)
            alpha = 0.05 / m
            for v in others:
                sv = A.daily(loaded[v], *per)
                dl = sv - sb
                bs = boot(dl, rng)
                se = float(bs.std(ddof=1))
                lo, hi = np.percentile(bs, 100 * alpha / 2), np.percentile(bs, 100 * (1 - alpha / 2))
                useful = 0.10 * sb.sum()
                status = "опровергнуто" if hi < useful else "не увидели"
                ntr = sum(1 for t in loaded[v] if D.fromisoformat(per[0]) <= t["day"] <= D.fromisoformat(per[1]))
                con.execute("INSERT INTO power VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                            (rnd, v, NAMES[per], m, len(sb), ntr, float(sb.sum()), float(sv.sum()), float(dl.sum()), se, float(lo), float(hi),
                             2.80 * se, float(useful), A.dd_gaps(sb)["maxdd_usd"], A.dd_gaps(sv)["maxdd_usd"], status))
        if rnd in ("TK-801", "TK-808", "TK-812", "TK-817"):
            for v in others:
                pbo_cols.append(A.daily(loaded[v], *PALL))
                pbo_names.append(f"{rnd} {v}")
    # X1 / X4 на всём периоде (описательно): разработка + подтверждение
    for v in ("X1", "X4"):
        tv = A.load("/data/p42-tk815/dev", v) + A.load("/data/p42-tk815/conf", v)
        dl = A.daily(tv, *PALL) - A.daily(r2, *PALL)
        bs = boot(dl, rng)
        con.execute("INSERT INTO power VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                    ("TK-815 весь период (описательно)", v, NAMES[PALL], 2, len(dl), len(tv), float(A.daily(r2, *PALL).sum()),
                     float(A.daily(tv, *PALL).sum()), float(dl.sum()), float(bs.std(ddof=1)), float(np.percentile(bs, 1.25)),
                     float(np.percentile(bs, 98.75)), 2.80 * float(bs.std(ddof=1)), 0.10 * float(A.daily(r2, *PALL).sum()),
                     A.dd_gaps(A.daily(r2, *PALL))["maxdd_usd"], A.dd_gaps(A.daily(tv, *PALL))["maxdd_usd"], "описательно"))

    # ---- Т4: PBO ----
    mat = np.column_stack(pbo_cols)
    keep = [i for i in range(mat.shape[1]) if mat[:, i].std() > 0]
    p, lg, parts = pbo(mat[:, keep])
    put("T4", "варианты после заморозки, 01.01–24.11", "pbo", p, f"{len(keep)} вариантов, {parts} разбиений, медиана логита {lg:.2f}")

    # ---- Т5: плато / пик ----
    g = sqlite3.connect("file:/data/p42-tk790/grid.sqlite?mode=ro", uri=True)
    ax = {}
    for a, i, v in g.execute("SELECT axis, idx, val FROM axes"):
        ax.setdefault(a, {})[i] = v
    ls0 = dict(zip(("tf", "k", "d", "n_bounce", "tau"), g.execute("SELECT tf,k,d,n_bounce,tau FROM levelsets WHERE ls=50").fetchone()))
    c0 = {"ls": 50, "e": 4, "e2": 2, "natr": 3, "t1h": 3, "t24": 0, "w": 1}

    def cell(c):
        return g.execute("SELECT m1_n, m1_sum, m2_n, m2_sum FROM cells WHERE ls=? AND e=? AND e2=? AND natr=? AND t1h=? AND t24=? AND w=?",
                         (c["ls"], c["e"], c["e2"], c["natr"], c["t1h"], c["t24"], c["w"])).fetchone()

    centre = cell(c0)
    ctot = centre[1] + centre[3]
    con.execute("INSERT INTO plateau VALUES (?,?,?,?,?,?,?,?,?)", ("центр L050", "", 0, centre[0], centre[1], centre[2], centre[3], 1.0, ""))

    def ls_of(p):
        r = g.execute("SELECT ls FROM levelsets WHERE tf=? AND k=? AND abs(d-?)<1e-9 AND n_bounce=? AND abs(tau-?)<1e-9",
                      (p["tf"], p["k"], p["d"], p["n_bounce"], p["tau"])).fetchone()
        return r[0] if r else None

    grid_axis = {"tf": "tf", "k": "k", "d": "d", "n_bounce": "n_bounce", "tau": "tau"}
    for axis in ("tf", "k", "d", "n_bounce", "tau", "e", "e2", "natr", "t1h", "t24", "fw", "fx"):
        res = []
        for step, side in ((-1, "ниже"), (1, "выше")):
            c = dict(c0)
            val = None
            if axis in grid_axis:
                vals = [ax[axis][i] for i in sorted(ax[axis])]
                i0 = min(range(len(vals)), key=lambda i: abs(vals[i] - ls0[axis]))
                j = i0 + step
                if 0 <= j < len(vals):
                    p_ = dict(ls0)
                    p_[axis] = vals[j]
                    c["ls"] = ls_of(p_)
                    val = vals[j]
                    if c["ls"] is None:
                        val = None
            elif axis in ("fw", "fx"):
                fw_i, fx_i = 1, 0
                if axis == "fw":
                    fw_i += step
                else:
                    fx_i += step
                if 0 <= fw_i <= 3 and 0 <= fx_i <= 4:
                    c["w"] = 0 if fw_i == 0 else 1 + (fw_i - 1) * 5 + fx_i
                    val = ax[axis][fw_i if axis == "fw" else fx_i]
            else:
                key = {"natr": "natr_min"}.get(axis, axis)
                j = c0[axis] + step
                if j in ax[key]:
                    c[axis] = j
                    val = ax[key][j]
            if val is None:
                res.append((side, None, None))
                continue
            res.append((side, val, cell(c)))
        ok = all(r[2] is not None and r[2][1] > 0 and r[2][3] > 0 and (r[2][1] + r[2][3]) >= 0.5 * ctot for r in res if r[1] is not None)
        edge = any(r[1] is None for r in res)
        verdict = ("плато" if ok else "пик") + (", край сетки" if edge else "")
        for side, val, cc in res:
            if val is None:
                con.execute("INSERT INTO plateau VALUES (?,?,?,?,?,?,?,?,?)", (axis, side, None, None, None, None, None, None, verdict))
            elif cc is None:
                con.execute("INSERT INTO plateau VALUES (?,?,?,?,?,?,?,?,?)", (axis, side, val, None, None, None, None, None, verdict + " (клетки нет)"))
            else:
                con.execute("INSERT INTO plateau VALUES (?,?,?,?,?,?,?,?,?)", (axis, side, val, cc[0], cc[1], cc[2], cc[3], (cc[1] + cc[3]) / ctot, verdict))

    # ---- Т6: концентрация ----
    series = {"движок": lambda per: A.daily(r2, *per)}
    if scale:
        series["честное"] = lambda per: ser(per, "honest")
    for tag, f in series.items():
        for per in (P1, P2):
            s = f(per)
            o = np.sort(s)[::-1]
            put("T6", f"{tag} {NAMES[per]}", "sum_wo_top1_day", s.sum() - o[0])
            put("T6", f"{tag} {NAMES[per]}", "sum_wo_top2_days", s.sum() - o[:2].sum())
            put("T6", f"{tag} {NAMES[per]}", "sum_wo_top5_days", s.sum() - o[:5].sum())
    for per in (P1, P2):
        lo, hi = D.fromisoformat(per[0]), D.fromisoformat(per[1])
        coins = {}
        for t in r2:
            if lo <= t["day"] <= hi:
                coins[t["sym"]] = coins.get(t["sym"], 0.0) + t["net"]
        cs = sorted(coins.values(), reverse=True)
        put("T6", f"движок {NAMES[per]}", "sum_wo_top1_coin", sum(cs) - cs[0])
        put("T6", f"движок {NAMES[per]}", "sum_wo_top3_coins", sum(cs) - sum(cs[:3]))
    con.commit()

    print("== tests")
    for r in con.execute("SELECT test, scope, metric, round(value,3), note FROM tests"):
        print(" | ".join(str(x) for x in r))
    print("== plateau")
    for r in con.execute("SELECT axis, side, val, m1_n, round(m1_sum,1), m2_n, round(m2_sum,1), round(share_of_centre,2), verdict FROM plateau"):
        print(" | ".join(str(x) for x in r))
    print("== power: раунд | период | m | вариантов опровергнуто / не увидели | медиана МРЭ | полезный эффект")
    for r in con.execute("SELECT round, period, m, sum(status='опровергнуто'), sum(status='не увидели'), round(avg(mde80_usd),0), round(avg(useful_usd),1),"
                         " round(avg(r2_usd),1) FROM power GROUP BY 1,2 ORDER BY 1,2"):
        print(" | ".join(str(x) for x in r))


if __name__ == "__main__":
    main()
