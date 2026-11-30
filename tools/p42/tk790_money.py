#!/usr/bin/env python3
"""TK-790 / PS-1096 (П-42 §13.84.2, post-hoc): отбор по деньгам поверх сетки этапа 1.
  python3 tk790_money.py <grid-wc> <grid-n1> <sqlite>      (cells.bin нового формата: Σ net² на отрезок)
Кандидат — клетка с Σ $ > 0 в КАЖДОМ месяце (М1, М2) и Шарпом по сделкам (среднее / станд. откл. net, ddof = 1, не годовой) ≥ базы v787 на сутках протокола в каждом месяце;
плато — у кандидата ≥ 50 % соседей (±1 шаг) по КАЖДОЙ из 12 осей тоже кандидаты; области — связные плато. Число испытаний прежнее, 9 216 000; найдено на этих данных (post-hoc).
Пишет в sqlite таблицы money_axis_map, money_regions, money_cells (только кандидаты), строки `meta` money_*."""
import csv
import json
import os
import sqlite3
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk790_read as R  # noqa: E402


def base_sharpes():
    """База v787 по суткам протокола: N, Σ, Шарп по сделкам — по месяцам."""
    nets = {"m1": [], "m2": []}
    for w, (p, segs) in R.BASE_WIN.items():
        for r in csv.DictReader(open(os.path.join(R.BASE_DIR, p))):
            d = int(r["entry_ms"]) // 86_400_000
            for i, (lo, hi) in enumerate(segs):
                if lo <= d <= hi:
                    nets["m1" if (w == "wc" and i == 0) else "m2"].append(float(r["net"]))
    out = {}
    for m, v in nets.items():
        a = np.array(v)
        out[m] = dict(n=len(a), sum=float(a.sum()), sharpe=float(a.mean() / a.std(ddof=1)))
    return out


def trade_sharpe(n, s, sq):
    """Шарп по сделкам из N, Σ, Σ net²: среднее / станд. откл. (ddof = 1); при N < 2 или нулевом разбросе — NaN."""
    n = n.astype(np.float64)
    with np.errstate(divide="ignore", invalid="ignore"):
        mean = s / n
        var = (sq - n * mean * mean) / (n - 1.0)
        return np.where((n >= 2) & (var > 1e-12), mean / np.sqrt(np.maximum(var, 1e-300)), np.nan)


def main(dwc, dn1, db):
    wc, n1 = R.load(os.path.join(dwc, "cells.bin"), 2), R.load(os.path.join(dn1, "cells.bin"), 1)
    if (0, "sq") not in wc:
        raise SystemExit("cells.bin без Σ net² — пересчитать сетку новым бинарём")
    m1, m2 = R.months(wc, n1)
    base = base_sharpes()
    b1, b2 = base["m1"], base["m2"]
    print(f"база v787 (сутки протокола): М1 N {b1['n']} Σ {b1['sum']:.2f} $ Шарп по сделкам {b1['sharpe']:.3f}; М2 N {b2['n']} Σ {b2['sum']:.2f} $ Шарп {b2['sharpe']:.3f}")
    sp1, sp2 = trade_sharpe(m1["n"], m1["sum"], m1["sq"]), trade_sharpe(m2["n"], m2["sum"], m2["sq"])
    cand_d = (m1["sum"] > 0) & (m2["sum"] > 0) & (sp1 >= b1["sharpe"]) & (sp2 >= b2["sharpe"])      # NaN → False
    nom = R.to_nominal
    cand = nom(cand_d)
    okc = R.axes_ok(cand)
    okc[~cand] = 0
    plat = cand & (okc == len(R.NOMINAL))
    print(f"испытаний {R.TRIALS}; кандидатов {int(cand.sum())} номинальных ({int(cand_d.sum())} различных клеток, {100 * cand.sum() / cand.size:.2f} %); в плато (все 12 осей) {int(plat.sum())}; "
          f"≥ 11 осей {int((okc >= 11).sum())}, ≥ 10 осей {int((okc >= 10).sum())}")
    vals = dict(n1=nom(m1["n"]), n2=nom(m2["n"]), nt1=nom(m1["nt"]), nt2=nom(m2["nt"]), sum1=nom(m1["sum"]), sum2=nom(m2["sum"]), dd1=nom(m1["dd"]), dd2=nom(m2["dd"]),
                sp1=nom(np.nan_to_num(sp1)), sp2=nom(np.nan_to_num(sp2)))
    rows = []
    for ax, (name, vv) in enumerate(R.AXES):
        for i, v in enumerate(vv):
            sl = [slice(None)] * len(R.NOMINAL)
            sl[ax] = i
            sl = tuple(sl)
            rows.append((name, i, float(v), int(cand[sl].sum()), int(plat[sl].sum()), int((okc[sl] >= 11).sum()), int(cand[sl].size)))
    print("карта по осям: ось значение | кандидатов | плато (12 осей) | ≥ 11 осей | доля кандидатов в срезе")
    for name, i, v, c, p, p11, n in rows:
        print(f"  {name:9s} {str(v):6s} | {c:7d} | {p:5d} | {p11:6d} | {100 * c / n:6.2f} %")
    regs, nreg = R.region_table(plat, vals, 25, best_cols=("sum1", "sum2"))
    cregs, ncreg = R.region_table(cand, vals, 10, best_cols=("sum1", "sum2"))

    def show(title, rr, nr, k):
        print(f"{title}: областей {nr}; крупнейшие по числу клеток (средние по клеткам области; М1 / М2):")
        for i, r in enumerate(rr[:k]):
            print(f"  #{i + 1}: клеток {r['cells']}, N сделок {r['n1']:.0f} / {r['n2']:.0f}, Σ $ {r['sum1']:.1f} / {r['sum2']:.1f}, просадка $ {r['dd1']:.1f} / {r['dd2']:.1f}, "
                  f"Шарп по сделкам {r['sp1']:.2f} / {r['sp2']:.2f}, целевых {r['nt1']:.0f} / {r['nt2']:.0f}")
            print("      " + "; ".join(f"{a} {v[0]}–{v[1]} ({v[2]})" if v[0] != v[1] else f"{a} {v[0]}" for a, v in r["ranges"].items()))
            c, cm = r["centre"], r["centre_m"]
            print("      центр: " + " ".join(f"{a}={v}" for a, v in c.items()) +
                  f" | N {cm['n1']:.0f} / {cm['n2']:.0f}, Σ $ {cm['sum1']:.1f} / {cm['sum2']:.1f}, просадка $ {cm['dd1']:.1f} / {cm['dd2']:.1f}, Шарп {cm['sp1']:.2f} / {cm['sp2']:.2f}")

    show("плато (PS-1096)", regs, nreg, 12)
    show("кандидаты без условия соседей (описание)", cregs, ncreg, 5)
    # sqlite
    con = sqlite3.connect(db)
    for t in ("money_axis_map", "money_regions", "money_cells"):
        con.execute(f"drop table if exists {t}")
    con.executemany("insert or replace into meta values(?,?)", [("money_base_m1", json.dumps(b1)), ("money_base_m2", json.dumps(b2)), ("money_candidates_nominal", str(int(cand.sum()))),
                                                              ("money_candidates_distinct", str(int(cand_d.sum()))), ("money_plateau", str(int(plat.sum()))),
                                                              ("money_rule", "PS-1096: Σ>0 в каждом месяце и Шарп по сделкам ≥ базы v787 в каждом месяце; плато ≥ 50 % соседей по каждой оси; post-hoc")])
    con.execute("create table money_axis_map(axis text, idx int, val real, cand int, plateau int, axes11 int, cells int)")
    con.executemany("insert into money_axis_map values(?,?,?,?,?,?,?)", rows)
    con.execute("create table money_regions(kind text, rank int, cells int, n1 real, n2 real, sum1 real, sum2 real, dd1 real, dd2 real, sp1 real, sp2 real, nt1 real, nt2 real, ranges text, centre text, centre_idx text, centre_m text)")
    for kind, rr in (("plateau", regs), ("candidates", cregs)):
        con.executemany("insert into money_regions values(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                        [(kind, i + 1, r["cells"], r["n1"], r["n2"], r["sum1"], r["sum2"], r["dd1"], r["dd2"], r["sp1"], r["sp2"], r["nt1"], r["nt2"], json.dumps(r["ranges"]),
                          json.dumps(r["centre"]), json.dumps(r["centre_idx"]), json.dumps(r["centre_m"])) for i, r in enumerate(rr)])
    con.execute("create table money_cells(ls int, e int, e2 int, natr int, t1h int, t24 int, w int, m1_n int, m1_sum real, m1_dd real, m1_sharpe real, m2_n int, m2_sum real, m2_dd real, m2_sharpe real, axes_ok int)")
    fwi = np.array([0] + [(w - 1) // 5 + 1 for w in range(1, 16)])
    fxi = np.array([0] + [(w - 1) % 5 for w in range(1, 16)])
    ok_d = okc.reshape((384,) + R.NOMINAL[5:])[..., fwi, fxi]
    idx = np.nonzero(cand_d)
    cols = [m1["n"][idx], m1["sum"][idx], m1["dd"][idx], sp1[idx], m2["n"][idx], m2["sum"][idx], m2["dd"][idx], sp2[idx], ok_d[idx]]
    con.executemany("insert into money_cells values(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)", zip(*(i.tolist() for i in idx), *(c.tolist() for c in cols)))
    con.execute("create index money_cells_ok on money_cells(axes_ok)")
    con.commit()
    con.close()
    print(f"sqlite {db}: money_cells {int(cand_d.sum())}, money_regions {len(regs) + len(cregs)}")


if __name__ == "__main__":
    if len(sys.argv) < 4:
        print(__doc__)
        sys.exit(2)
    main(*sys.argv[1:4])
