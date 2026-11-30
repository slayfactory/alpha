#!/usr/bin/env python3
"""TK-792: срез tf = 15 сетки П-42 §13.84 и ОПИСАТЕЛЬНОЕ сравнение свечей пивота (15 / 30 / 60 / 120 / 240). Без отбора (PS-1097, §13.84.3).

  python3 tk792_tf.py <grid15-wc> <grid15-n1> <grid3-wc> <grid3-n1> <sqlite> [--no-write]
    grid15-*  — `breakout grid` по 96 наборам tf = 15 (L384…L479; в `cells.bin` номер набора — позиция в файле 0…95);
    grid3-*   — полный счёт 384 наборов с Σ net² (TK-790, PS-1096): порядок наборов tf 30, 60, 120, 240 по 96.
Пишет в sqlite (после копии до записи): `levelsets` и `cells` — строки ls 384…479 (cand, axes_ok = NULL: правило плато считалось на сетке без tf = 15 и здесь не применяется),
`cells_sq` — Σ net² клеток tf = 15 по месяцам, `tf_compare` — сводка по свечам, `meta` — tk792_*. Повторный запуск заменяет строки ls ≥ 384.
Месяцы: М1 = wc сутки [24:53], М2 = wc [54:73] + n1 [20:30] (как в TK-790). Клетки — различные (fw = 0 не размножается по fx)."""
import itertools
import json
import os
import sqlite3
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))      # tools/p42 (tk790_read)
import tk790_read as R  # noqa: E402

TF_ALL = [15, 30, 60, 120, 240]
OLD_TF = [30, 60, 120, 240]            # порядок наборов в grid3: 4 свечи × 96
NEW_SETS = 96
FIRST_ID = 384


def month_arrays(dwc, dn1, nsets):
    wc, n1 = R.load(os.path.join(dwc, "cells.bin"), 2, nsets), R.load(os.path.join(dn1, "cells.bin"), 1, nsets)
    return R.months(wc, n1)


def trade_sharpe(n, s, sq):
    """Шарп по сделкам (среднее / станд. откл. net, ddof = 1, не годовой); N < 2 или нулевой разброс — NaN."""
    n = n.astype(np.float64)
    with np.errstate(divide="ignore", invalid="ignore"):
        mean = s / n
        var = (sq - n * mean * mean) / (n - 1.0)
        return np.where((n >= 2) & (var > 1e-12), mean / np.sqrt(np.maximum(var, 1e-300)), np.nan)


def stats(tf, m1, m2):
    """Описательные числа по различным клеткам одной свечи; m1, m2 — словари массивов n, nt, sum, dd, sq той же формы."""
    s1, s2 = m1["sum"].ravel(), m2["sum"].ravel()
    n1, n2 = m1["n"].ravel().astype(np.int64), m2["n"].ravel().astype(np.int64)
    sp1, sp2 = trade_sharpe(m1["n"].ravel(), s1, m1["sq"].ravel()), trade_sharpe(m2["n"].ravel(), s2, m2["sq"].ravel())
    q = lambda a, p: float(np.percentile(a, p))                       # noqa: E731
    both = (s1 > 0) & (s2 > 0)
    return dict(tf=tf, cells=int(s1.size), share_both=float(both.mean()), n_both=int(both.sum()),
                share_m1=float((s1 > 0).mean()), share_m2=float((s2 > 0).mean()),
                med1=q(s1, 50), p90_1=q(s1, 90), mean1=float(s1.mean()), med2=q(s2, 50), p90_2=q(s2, 90), mean2=float(s2.mean()),
                n1_med=q(n1, 50), n2_med=q(n2, 50), n1_tot=int(n1.sum()), n2_tot=int(n2.sum()),
                dd1_med=q(m1["dd"].ravel(), 50), dd2_med=q(m2["dd"].ravel(), 50),
                sp1_med=float(np.nanmedian(sp1)), sp2_med=float(np.nanmedian(sp2)))


def pick(m, sl):
    return {k: v[sl] for k, v in m.items()}


def main(g15wc, g15n1, g3wc, g3n1, db, write=True):
    a1, a2 = month_arrays(g15wc, g15n1, NEW_SETS)
    if "sq" not in a1:
        raise SystemExit("cells.bin tf = 15 без Σ net² — нужен бинарь с TK-790 PS-1096")
    o1, o2 = month_arrays(g3wc, g3n1, 384)
    res = [stats(15, a1, a2)]
    for i, tf in enumerate(OLD_TF):
        sl = slice(i * 96, (i + 1) * 96)
        res.append(stats(tf, pick(o1, sl), pick(o2, sl)))
    hdr = "tf   | клеток   | Σ>0 в обоих | Σ>0 М1 | Σ>0 М2 | медиана Σ $ М1 / М2 | p90 Σ $ М1 / М2 | среднее Σ $ М1 / М2 | N сделок на клетку (медиана) М1 / М2 | N сделок всего М1 / М2 | Шарп по сделкам (медиана) М1 / М2 | просадка $ (медиана) М1 / М2"
    print("описательно, найдено на этих данных; различные клетки; M1 = wc [24:53], M2 = wc [54:73] + n1 [20:30]")
    print(hdr)
    for r in sorted(res, key=lambda r: r["tf"]):
        print(f"{r['tf']:4d} | {r['cells']:8d} | {100 * r['share_both']:6.2f} % ({r['n_both']}) | {100 * r['share_m1']:5.1f} % | {100 * r['share_m2']:5.1f} % | "
              f"{r['med1']:+8.2f} / {r['med2']:+8.2f} | {r['p90_1']:+8.2f} / {r['p90_2']:+8.2f} | {r['mean1']:+8.2f} / {r['mean2']:+8.2f} | "
              f"{r['n1_med']:6.0f} / {r['n2_med']:6.0f} | {r['n1_tot']:11d} / {r['n2_tot']:11d} | {r['sp1_med']:+6.3f} / {r['sp2_med']:+6.3f} | {r['dd1_med']:7.2f} / {r['dd2_med']:7.2f}")
    if not write:
        return
    con = sqlite3.connect(db)
    con.execute("delete from levelsets where ls >= ?", (FIRST_ID,))
    con.execute("delete from cells where ls >= ?", (FIRST_ID,))
    con.execute("drop table if exists cells_sq")
    con.execute("drop table if exists tf_compare")
    con.executemany("insert into levelsets values(?,?,?,?,?,?)",
                    [(FIRST_ID + i, *x) for i, x in enumerate(itertools.product([15], R.K, R.D, R.NB, R.TAU))])
    ii = np.indices((NEW_SETS,) + R.DIST[1:]).reshape(7, -1)
    ii[0] += FIRST_ID
    cols = [x.ravel() for x in (a1["n"], a1["nt"], a1["sum"], a1["dd"], a2["n"], a2["nt"], a2["sum"], a2["dd"])]
    tot = ii.shape[1]
    con.execute("create table cells_sq(ls int, e int, e2 int, natr int, t1h int, t24 int, w int, m1_sq real, m2_sq real)")
    sq1, sq2 = a1["sq"].ravel(), a2["sq"].ravel()
    for lo in range(0, tot, 500_000):
        hi = min(tot, lo + 500_000)
        idx = [ii[j, lo:hi].tolist() for j in range(7)]
        con.executemany("insert into cells values(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,NULL,NULL)", zip(*idx, *(c[lo:hi].tolist() for c in cols)))
        con.executemany("insert into cells_sq values(?,?,?,?,?,?,?,?,?)", zip(*idx, sq1[lo:hi].tolist(), sq2[lo:hi].tolist()))
    con.execute("create index if not exists cells_sq_ls on cells_sq(ls)")
    con.execute("create table tf_compare(tf int, cells int, share_both real, share_m1 real, share_m2 real, med1 real, p90_1 real, mean1 real, med2 real, p90_2 real, mean2 real, "
                "n1_med real, n2_med real, n1_tot int, n2_tot int, dd1_med real, dd2_med real, sp1_med real, sp2_med real)")
    con.executemany("insert into tf_compare values(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                    [(r["tf"], r["cells"], r["share_both"], r["share_m1"], r["share_m2"], r["med1"], r["p90_1"], r["mean1"], r["med2"], r["p90_2"], r["mean2"],
                      r["n1_med"], r["n2_med"], r["n1_tot"], r["n2_tot"], r["dd1_med"], r["dd2_med"], r["sp1_med"], r["sp2_med"]) for r in sorted(res, key=lambda r: r["tf"])])
    con.executemany("insert or replace into meta values(?,?)", [
        ("tk792_note", "TK-792: срез tf = 15 (ls 384…479) добавлен к сетке этапа 1; описательно, найдено на этих данных; cand/axes_ok у этих строк NULL (правило плато к ним не применялось)"),
        ("tk792_trials_distinct", str(tot)), ("tk792_trials_nominal", str(tot // 19200 * 24000)),
        ("tk792_cells_per_window", json.dumps({"sets": NEW_SETS, "cells_per_set": 19200}))])
    con.commit()
    con.close()
    print(f"sqlite {db}: +{tot} строк cells (ls {FIRST_ID}…{FIRST_ID + NEW_SETS - 1}), cells_sq, tf_compare")


if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    if len(a) != 5:
        print(__doc__)
        sys.exit(2)
    main(*a, write="--no-write" not in sys.argv)
