#!/usr/bin/env python3
"""TK-823, фаза А (вслепую): свои числа по сырым сделкам R2 П-42 — до чтения вердиктов.
  python3 phase_a.py [<out-fix1>] [<sqlite>]        (srv; numpy)
Вход: <out-fix1>/<окно>/<вариант>/short-trades.csv, short-lots.csv. Окна и границы суток — как в сырых файлах:
сутки = T0 + entry_ms // 86 400 000 (UTC, по входу). Деньги — на позицию 1 500 $ (номинал движка 500 $ × 3,
preferences п. 42), проценты — от маржи 500 $. Наблюдение — сутки (нули в сутки без сделок).
Выход: таблицы sqlite `phase_a` (scope, metric, value), `phase_a_trades`, `phase_a_days`, `phase_a_seams`.
"""
import csv
import datetime
import math
import os
import sqlite3
import sys

import numpy as np

D = datetime.date
DAY_MS = 86_400_000
K = 3.0          # номинал движка 500 $ → позиция 1 500 $
MARGIN = 500.0
SEED = 823
NBOOT = 10_000
WIN = {  # окно: (T0, первые и последние сутки входа) — из /data/p42-tk800/tk800_run.py
    "m01": ("2025-12-12", "2026-01-01", "2026-01-31"),
    "m02": ("2026-01-12", "2026-02-01", "2026-02-28"),
    "m03": ("2026-02-09", "2026-03-01", "2026-03-31"),
    "m04": ("2026-03-12", "2026-04-01", "2026-04-30"),
    "m05": ("2026-04-11", "2026-05-01", "2026-05-31"),
    "m06": ("2026-05-12", "2026-06-01", "2026-06-30"),
    "wa": ("2026-06-17", "2026-07-01", "2026-08-25"),
    "wb": ("2026-07-25", "2026-08-26", "2026-09-24"),
    "wc": ("2026-09-01", "2026-09-25", "2026-11-13"),
    "n1": ("2026-10-25", "2026-11-14", "2026-11-24"),
    "n2": ("2026-11-05", "2026-11-25", "2026-11-29"),
}
PERIODS = {
    "P1 01.01–24.09": ("2026-01-01", "2026-09-24"),
    "P2 25.09–24.11": ("2026-09-25", "2026-11-24"),
    "P1+P2": ("2026-01-01", "2026-11-24"),
    "P1a 01.01–30.06": ("2026-01-01", "2026-06-30"),
    "P1b 01.07–24.09": ("2026-07-01", "2026-09-24"),
    "P2-M1 25.09–24.10": ("2026-09-25", "2026-10-24"),
    "P2-M2 25.10–24.11": ("2026-10-25", "2026-11-24"),
    "FWD 25–29.11": ("2026-11-25", "2026-11-29"),
}


def load(root, variant, official=True):
    """Сделки варианта; official=True — только сутки окна по таблице WIN (как в счёте TK-800)."""
    res = []
    for w, (t0, lo, hi) in WIN.items():
        p = f"{root}/{w}/{variant}/short-trades.csv"
        if not os.path.exists(p):
            continue
        d0, dlo, dhi = D.fromisoformat(t0), D.fromisoformat(lo), D.fromisoformat(hi)
        lots = {}
        lp = f"{root}/{w}/{variant}/short-lots.csv"
        if os.path.exists(lp):
            for r in csv.DictReader(open(lp)):
                lots[(r["sym"], r["sig_ms"])] = r
        for r in csv.DictReader(open(p)):
            ems, xms = int(r["entry_ms"]), int(r["exit_ms"])
            day = d0 + datetime.timedelta(days=ems // DAY_MS)
            if official and not (dlo <= day <= dhi):
                continue
            lt = lots.get((r["sym"], r["sig_ms"]), {})
            t0dt = datetime.datetime.fromisoformat(t0)
            res.append({
                "win": w, "sym": r["sym"], "day": day, "xday": d0 + datetime.timedelta(days=xms // DAY_MS),
                "entry_utc": (t0dt + datetime.timedelta(milliseconds=ems)).isoformat(timespec="milliseconds"),
                "exit_utc": (t0dt + datetime.timedelta(milliseconds=xms)).isoformat(timespec="milliseconds"),
                "hold_min": (xms - ems) / 60000.0, "kind": r["kind"], "takes": int(r["takes"]),
                "gross": float(r["gross"]) * K, "fees": float(r["fees"]) * K, "funding": float(r["funding"]) * K,
                "net": float(r["net"]) * K, "lot2": int(lt.get("lot2", 0) or 0),
                "net1": float(lt.get("net1", 0) or 0) * K, "net2": float(lt.get("net2", 0) or 0) * K,
                "entry_px": int(r["entry_px_e8"]) / 1e8, "level": int(r["level"]),
            })
    return res


def daily(tr, lo, hi, key="day"):
    lo, hi = D.fromisoformat(lo), D.fromisoformat(hi)
    s = np.zeros((hi - lo).days + 1)
    for t in tr:
        if lo <= t[key] <= hi:
            s[(t[key] - lo).days] += t["net"]
    return s


def dd_gaps(s):
    """Просадка по суточным закрытиям и перехай: сутки между новыми максимумами накопленного P&L (старт 0)."""
    c = pk = 0.0
    dd = 0.0
    last, gs, under = -1, [], 0
    for i, x in enumerate(s):
        c += x
        if c > pk + 1e-12:
            pk = c
            gs.append(i - last)
            last = i
        else:
            under += 1
        dd = max(dd, pk - c)
    tail = len(s) - 1 - last
    allg = gs + ([tail] if tail > 0 else [])
    return {"maxdd_usd": dd, "ph_longest_d": max(allg) if allg else 0, "ph_mean_d": float(np.mean(allg)) if allg else 0.0,
            "ph_p90_d": float(np.percentile(allg, 90)) if allg else 0.0, "ph_tail_d": tail, "underwater_share": under / len(s)}


def boot_sum(s, rng, nboot=NBOOT):
    """Круговой блочный бутстреп суммы по суткам, блок ⌈n^(1/3)⌉."""
    n = len(s)
    b = max(1, math.ceil(n ** (1 / 3)))
    nb = math.ceil(n / b)
    starts = rng.integers(0, n, size=(nboot, nb))
    idx = (starts[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = s[idx.reshape(nboot, -1)[:, :n]].sum(axis=1)
    return float(np.percentile(sums, 2.5)), float(np.percentile(sums, 97.5)), float((sums <= 0).mean()), b


def metrics(tr, lo, hi, rng):
    dlo, dhi = D.fromisoformat(lo), D.fromisoformat(hi)
    tt = [t for t in tr if dlo <= t["day"] <= dhi]
    s = daily(tt, lo, hi)
    n = len(s)
    m = {"days": n, "days_traded": int(sum(1 for d in {t["day"] for t in tt})), "trades": len(tt)}
    tot = float(s.sum())
    m["sum_usd"] = tot
    m["sum_pct_margin"] = 100 * tot / MARGIN
    m["gross_usd"] = sum(t["gross"] for t in tt)
    m["fees_usd"] = sum(t["fees"] for t in tt)
    m["funding_usd"] = sum(t["funding"] for t in tt)
    for k in ("rt", "trail", "stop"):
        kk = [t for t in tt if t["kind"] == k]
        m[f"n_{k}"] = len(kk)
        m[f"usd_{k}"] = sum(t["net"] for t in kk)
    wins = [t["net"] for t in tt if t["net"] > 0]
    loss = [t["net"] for t in tt if t["net"] < 0]
    m["n_win"], m["avg_win_usd"] = len(wins), float(np.mean(wins)) if wins else 0.0
    m["n_loss"], m["avg_loss_usd"] = len(loss), float(np.mean(loss)) if loss else 0.0
    m["sum_win_usd"], m["sum_loss_usd"] = float(sum(wins)), float(sum(loss))
    nostop = [t["net"] for t in tt if t["net"] < 0 and t["kind"] != "stop"]
    m["n_loss_nostop"], m["avg_loss_nostop_usd"] = len(nostop), float(np.mean(nostop)) if nostop else 0.0
    m["worst_trade_usd"] = min((t["net"] for t in tt), default=0.0)
    m["best_trade_usd"] = max((t["net"] for t in tt), default=0.0)
    m["n_lot2"] = sum(1 for t in tt if t["lot2"])
    m["usd_lot2_leg"] = sum(t["net2"] for t in tt)
    m["usd_lot1_leg"] = sum(t["net1"] for t in tt)
    m["usd_takes0"] = sum(t["net"] for t in tt if t["takes"] == 0)
    m["n_takes0"] = sum(1 for t in tt if t["takes"] == 0)
    m["takes_total"] = sum(t["takes"] for t in tt)
    g = dd_gaps(s)
    m.update(g)
    m["maxdd_pct_margin"] = 100 * g["maxdd_usd"] / MARGIN
    # просадка по закрытиям сделок (внутри суток)
    c = pk = ddt = 0.0
    for t in sorted(tt, key=lambda t: t["exit_utc"]):
        c += t["net"]
        pk = max(pk, c)
        ddt = max(ddt, pk - c)
    m["maxdd_trades_usd"] = ddt
    sd = float(s.std(ddof=1)) if n > 1 else 0.0
    m["mean_day_usd"], m["sd_day_usd"] = float(s.mean()), sd
    m["sharpe_day"] = float(s.mean() / sd) if sd > 0 else 0.0
    m["sharpe_ann365"] = m["sharpe_day"] * math.sqrt(365)
    m["sharpe_se"] = math.sqrt((1 + m["sharpe_day"] ** 2 / 2) / n) * math.sqrt(365)   # Lo (2002), суточный ряд
    m["compound_pct"] = 100 * (float(np.prod(1 + s / MARGIN)) - 1)
    order = np.sort(s)[::-1]
    m["top5_days_usd"] = float(order[:5].sum())
    m["top5_days_share"] = float(order[:5].sum() / tot) if tot else float("nan")
    m["sum_wo_top5_days_usd"] = float(tot - order[:5].sum())
    m["worst5_days_usd"] = float(order[-5:].sum())
    m["pos_days"], m["neg_days"] = int((s > 0).sum()), int((s < 0).sum())
    coins = {}
    for t in tt:
        coins[t["sym"]] = coins.get(t["sym"], 0.0) + t["net"]
    cs = sorted(coins.values(), reverse=True)
    m["coins"] = len(coins)
    m["top3_coins_usd"] = float(sum(cs[:3]))
    m["top3_coins_share"] = float(sum(cs[:3]) / tot) if tot else float("nan")
    m["sum_wo_top3_coins_usd"] = float(tot - sum(cs[:3]))
    m["worst3_coins_usd"] = float(sum(cs[-3:]))
    lo95, hi95, p0, b = boot_sum(s, rng)
    m["boot_lo95_usd"], m["boot_hi95_usd"], m["boot_p_le0"], m["boot_block_d"] = lo95, hi95, p0, b
    fills = len(tt) + m["n_lot2"]
    m["lot_fills"] = fills
    m["breakeven_bp_per_side"] = 1e4 * tot / (2 * fills * 250.0 * K) if fills else 0.0
    m["hold_min_median"] = float(np.median([t["hold_min"] for t in tt])) if tt else 0.0
    return m


def months(lo, hi):
    a, b = D.fromisoformat(lo), D.fromisoformat(hi)
    res = []
    while a <= b:
        nxt = D(a.year + (a.month == 12), a.month % 12 + 1, 1)
        res.append((a.strftime("%Y-%m"), a.isoformat(), min(b, nxt - datetime.timedelta(days=1)).isoformat()))
        a = nxt
    return res


def seams(root, variant):
    """Одни и те же календарные сутки в двух соседних окнах (разные T0 и вселенные): сходятся ли сделки и деньги."""
    allt = load(root, variant, official=False)
    wins = list(WIN)
    rows = []
    for a, b in zip(wins, wins[1:]):
        ta, tb = [t for t in allt if t["win"] == a], [t for t in allt if t["win"] == b]
        if not ta or not tb:
            continue
        lo = D.fromisoformat(WIN[b][0]) + datetime.timedelta(days=14)
        hi = max(t["day"] for t in ta)
        if hi < lo:
            continue
        xa = [t for t in ta if lo <= t["day"] <= hi]
        xb = [t for t in tb if lo <= t["day"] <= hi]
        ka = {(t["sym"], t["entry_utc"][:16]) for t in xa}
        kb = {(t["sym"], t["entry_utc"][:16]) for t in xb}
        rows.append((variant, a, b, lo.isoformat(), hi.isoformat(), (hi - lo).days + 1, len(xa), len(xb), len(ka & kb),
                     sum(t["net"] for t in xa), sum(t["net"] for t in xb)))
    return rows


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk800/out-fix1"
    db = sys.argv[2] if len(sys.argv) > 2 else "/data/p42-tk823/tk823.sqlite"
    rng = np.random.default_rng(SEED)
    con = sqlite3.connect(db)
    for t in ("phase_a", "phase_a_trades", "phase_a_days", "phase_a_seams"):
        con.execute(f"DROP TABLE IF EXISTS {t}")
    con.execute("CREATE TABLE phase_a (variant TEXT, scope TEXT, metric TEXT, value REAL)")
    con.execute("CREATE TABLE phase_a_trades (variant TEXT, win TEXT, sym TEXT, day TEXT, xday TEXT, entry_utc TEXT, exit_utc TEXT,"
                " hold_min REAL, kind TEXT, takes INT, gross REAL, fees REAL, funding REAL, net REAL, lot2 INT, net1 REAL, net2 REAL,"
                " entry_px REAL, level INT)")
    con.execute("CREATE TABLE phase_a_days (variant TEXT, day TEXT, pnl REAL, trades INT)")
    con.execute("CREATE TABLE phase_a_seams (variant TEXT, win_a TEXT, win_b TEXT, lo TEXT, hi TEXT, days INT, trades_a INT, trades_b INT,"
                " same_entry INT, usd_a REAL, usd_b REAL)")
    scopes = list(PERIODS.items()) + [(f"M {m}", (a, b)) for m, a, b in months("2026-01-01", "2026-11-24")]
    for variant in ("r2", "base", "r2_d1", "r2_pre"):
        tr = load(root, variant)
        if not tr:
            continue
        for t in tr:
            con.execute("INSERT INTO phase_a_trades VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                        (variant, t["win"], t["sym"], t["day"].isoformat(), t["xday"].isoformat(), t["entry_utc"], t["exit_utc"],
                         t["hold_min"], t["kind"], t["takes"], t["gross"], t["fees"], t["funding"], t["net"], t["lot2"], t["net1"],
                         t["net2"], t["entry_px"], t["level"]))
        s = daily(tr, "2026-01-01", "2026-11-29")
        cnt = {}
        for t in tr:
            cnt[t["day"]] = cnt.get(t["day"], 0) + 1
        for i, x in enumerate(s):
            d = D(2026, 1, 1) + datetime.timedelta(days=i)
            con.execute("INSERT INTO phase_a_days VALUES (?,?,?,?)", (variant, d.isoformat(), float(x), cnt.get(d, 0)))
        for scope, (lo, hi) in scopes:
            for k, v in metrics(tr, lo, hi, rng).items():
                con.execute("INSERT INTO phase_a VALUES (?,?,?,?)", (variant, scope, k, float(v)))
        for r in seams(root, variant):
            con.execute("INSERT INTO phase_a_seams VALUES (?,?,?,?,?,?,?,?,?,?,?)", r)
    # пара R2 − база по суткам (одни и те же сутки), блочный бутстреп разницы
    r2, base = load(root, "r2"), load(root, "base")
    for scope, (lo, hi) in scopes:
        d = daily(r2, lo, hi) - daily(base, lo, hi)
        lo95, hi95, p0, b = boot_sum(d, rng)
        for k, v in (("delta_sum_usd", d.sum()), ("delta_lo95_usd", lo95), ("delta_hi95_usd", hi95), ("delta_p_le0", p0)):
            con.execute("INSERT INTO phase_a VALUES (?,?,?,?)", ("r2-base", scope, k, float(v)))
    # день выхода вместо дня входа — чувствительность определения суток
    for scope, (lo, hi) in list(PERIODS.items())[:2]:
        s = daily(r2, lo, hi, key="xday")
        con.execute("INSERT INTO phase_a VALUES (?,?,?,?)", ("r2", scope, "sum_usd_by_exit_day", float(s.sum())))
        con.execute("INSERT INTO phase_a VALUES (?,?,?,?)", ("r2", scope, "maxdd_usd_by_exit_day", dd_gaps(s)["maxdd_usd"]))
    con.commit()
    # печать
    show = ["trades", "sum_usd", "sum_pct_margin", "boot_lo95_usd", "boot_hi95_usd", "boot_p_le0", "n_stop", "usd_stop", "n_win",
            "avg_win_usd", "n_loss", "avg_loss_usd", "maxdd_usd", "maxdd_pct_margin", "ph_longest_d", "ph_mean_d", "ph_tail_d",
            "sharpe_ann365", "compound_pct", "top5_days_share", "top3_coins_share"]
    for variant in ("r2", "base"):
        print(f"== {variant}")
        print("scope".ljust(20), " ".join(x[:11].rjust(11) for x in show))
        for scope, _ in scopes:
            vals = dict(con.execute("SELECT metric, value FROM phase_a WHERE variant=? AND scope=?", (variant, scope)).fetchall())
            if vals:
                print(scope.ljust(20), " ".join(f"{vals[x]:11.2f}" for x in show))
    print("== r2-base (пара по суткам)")
    for scope, _ in scopes:
        vals = dict(con.execute("SELECT metric, value FROM phase_a WHERE variant='r2-base' AND scope=?", (scope,)).fetchall())
        print(scope.ljust(20), " ".join(f"{k}={v:.2f}" for k, v in vals.items()))
    print("== швы окон")
    for r in con.execute("SELECT * FROM phase_a_seams"):
        print(r)


if __name__ == "__main__":
    main()
