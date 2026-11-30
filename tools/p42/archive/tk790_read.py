#!/usr/bin/env python3
"""TK-790: чтение `cells.bin` (`breakout grid`) → sqlite (В-179) и отчёт по правилу чтения PS-1094 (П-42 §13.84).

  python3 tk790_read.py <каталог grid-wc> <каталог grid-n1> <sqlite> [--base-from-csv]
Окна и месяцы: wc отрезки суток от T0 [24:53] (М1) и [54:73] (М2а), n1 [20:30] (М2б); М2 = М2а + n1 (Σ и N складываются, просадка склеивается:
dd = max(ddA, ddB, пикA − (ΣA + дно B)) — оценка; просадка отобранных областей — прогоном обычным движком).
Правило (до счёта, PS-1094): клетка-кандидат — верхние 5 % по N целевых (takes ≥ 1) в КАЖДОМ месяце отдельно и доля целевых ≥ доли базы v787 в каждом месяце;
плато — у кандидата ≥ 50 % соседей (±1 шаг) по КАЖДОЙ оси тоже кандидаты. Клетки номинальной сетки 9 216 000 (fw = 0 — пять копий по fx)."""
import csv
import itertools
import json
import os
import sqlite3
import sys
import time

import numpy as np
import pandas as pd
from scipy import sparse
from scipy.sparse import csgraph

TF = [30, 60, 120, 240]
K = [1, 2, 3]
D = [0.3, 0.5, 0.8, 1.2]
NB = [2, 3]
TAU = [0.1, 0.15, 0.2, 0.3]
E = [0.05, 0.1, 0.15, 0.2, 0.3]
E2 = [0.0, 0.03, 0.05, 0.1]
NATR = [0.1, 0.2, 0.3, 0.4]
T1H = [300, 400, 500, 600, 700]
T24 = [20, 50, 100]
FWN = [0, 30, 60, 120]
FX = [240, 300, 400, 600, 900]
AXES = [("tf", TF), ("k", K), ("d", D), ("n_bounce", NB), ("tau", TAU), ("e", E), ("e2", E2), ("natr_min", NATR), ("t1h", T1H), ("t24", T24),
        ("fw", FWN), ("fx", FX)]
NOMINAL = tuple(len(v) for _, v in AXES)          # 9 216 000
DIST = (384, 5, 4, 4, 5, 3, 16)
TRIALS = int(np.prod(NOMINAL))
BASE_DIR = "/data/p42-review/fx300rk-jw33-0221-v787/trades"
BASE_WIN = {"wc": ("fx300rk-jw33-0221-v787-sel/wc/7450001-trades.csv", [(24, 53), (54, 73)]),
            "n1": ("fx300rk-jw33-0221-v787-n1/n1/7450001-trades.csv", [(20, 30)])}


def load(path, nseg, nsets=384):
    """`cells.bin` → массивы (отрезок, поле) формы (nsets, 5, 4, 4, 5, 3, 16); nsets = 384 (сетка этапа 1), 96 — срез tf = 15 (TK-792)."""
    seg = [("n", "<u2"), ("nt", "<u2"), ("sum", "<f8"), ("peak", "<f8"), ("trough", "<f8"), ("dd", "<f8")]
    dist = (nsets,) + DIST[1:]
    if os.path.getsize(path) == nsets * 19200 * (8 + nseg * 44):      # TK-790 PS-1096: + Σ net² на отрезок
        seg.append(("sq", "<f8"))
    dt = np.dtype([("ls", "<u2"), ("key", "u1", (6,))] + [(f"s{i}_{n}", t) for i in range(nseg) for n, t in seg])
    a = np.fromfile(path, dtype=dt)
    if len(a) != nsets * 19200:
        raise SystemExit(f"{path}: записей {len(a)}, ожидалось {nsets * 19200}")
    idx = np.ravel_multi_index((a["ls"].astype(np.int64),) + tuple(a["key"][:, j].astype(np.int64) for j in range(6)), dist)
    if len(np.unique(idx)) != len(idx):
        raise SystemExit(f"{path}: повторы клеток")
    out = {}
    for i in range(nseg):
        for n, _ in seg:
            arr = np.zeros(int(np.prod(dist)), dtype=a.dtype[f"s{i}_{n}"])
            arr[idx] = a[f"s{i}_{n}"]
            out[(i, n)] = arr.reshape(dist)
    return out


def glue_dd(a, b):
    """Просадка двух подряд идущих кривых: A, затем B (начало B на ΣA)."""
    return np.maximum(np.maximum(a["dd"], b["dd"]), a["peak"] - (a["sum"] + b["trough"]))


def months(wc, n1):
    ks = [k for k in ("n", "nt", "sum", "peak", "trough", "dd", "sq") if (0, k) in wc]
    m1 = {k: wc[(0, k)] for k in ks}
    a = {k: wc[(1, k)] for k in ks}
    b = {k: n1[(0, k)] for k in ks}
    m2 = dict(n=a["n"].astype(np.int32) + b["n"], nt=a["nt"].astype(np.int32) + b["nt"], sum=a["sum"] + b["sum"], dd=glue_dd(a, b))
    m1o = dict(n=m1["n"].astype(np.int32), nt=m1["nt"].astype(np.int32), sum=m1["sum"], dd=m1["dd"])
    if "sq" in ks:
        m2["sq"], m1o["sq"] = a["sq"] + b["sq"], m1["sq"]
    return m1o, m2


def base_ref():
    """База v787 по тем же отрезкам суток: N, N целевых, Σ — по месяцам (из сделок базового прогона)."""
    res = {"m1": [0, 0, 0.0], "m2": [0, 0, 0.0]}
    for w, (p, segs) in BASE_WIN.items():
        for r in csv.DictReader(open(os.path.join(BASE_DIR, p))):
            d = int(r["entry_ms"]) // 86_400_000
            for i, (lo, hi) in enumerate(segs):
                if lo <= d <= hi:
                    m = "m1" if (w == "wc" and i == 0) else "m2"
                    res[m][0] += 1
                    res[m][1] += int(int(r["takes"]) >= 1)
                    res[m][2] += float(r["net"])
    return res


def to_nominal(x):
    """(384, 5,4,4,5,3, 16) → номинальная сетка (4,3,4,2,4, 5,4,4,5,3, 4,5): окно w → (fw, fx); fw = 0 — копия w = 0 по всем fx."""
    wmap = np.array([[0] * 5] + [[1 + (f - 1) * 5 + j for j in range(5)] for f in (1, 2, 3)])
    y = x[..., wmap]                                # (384, 5,4,4,5,3, 4,5)
    return y.reshape((4, 3, 4, 2, 4) + y.shape[1:])


def axes_ok(cand):
    """Для каждой клетки — число осей (из 12), по которым ≥ 50 % соседей (±1 шаг; у края единственный сосед) — кандидаты."""
    cnt_ok = np.zeros(cand.shape, dtype=np.int8)
    c8 = cand.astype(np.int8)
    for ax in range(cand.ndim):
        up = np.zeros_like(c8)
        dn = np.zeros_like(c8)
        sl = [slice(None)] * cand.ndim
        sl2 = list(sl)
        sl[ax], sl2[ax] = slice(0, -1), slice(1, None)
        up[tuple(sl)] = c8[tuple(sl2)]            # сосед справа
        dn[tuple(sl2)] = c8[tuple(sl)]            # сосед слева
        cnt = np.full(cand.shape[ax], 2, dtype=np.int8)
        cnt[0] -= 1
        cnt[-1] -= 1
        shp = [1] * cand.ndim
        shp[ax] = -1
        cnt_ok += ((up + dn) * 2 >= cnt.reshape(shp)).astype(np.int8)
    return cnt_ok


def components(mask):
    """Связные области клеток маски (соседи — шаг ±1 по одной оси): координаты клеток и метки областей."""
    coords = np.argwhere(mask)
    k = len(coords)
    if k == 0:
        return coords, np.zeros(0, dtype=np.int64), 0
    lin = np.ravel_multi_index(coords.T, NOMINAL)
    strides = np.array([int(np.prod(NOMINAL[i + 1:])) for i in range(len(NOMINAL))])
    ra, rb = [], []
    for ax in range(len(NOMINAL)):
        ok = np.nonzero(coords[:, ax] < NOMINAL[ax] - 1)[0]
        nb = lin[ok] + strides[ax]
        pos = np.minimum(np.searchsorted(lin, nb), k - 1)
        hit = lin[pos] == nb
        ra.append(ok[hit])
        rb.append(pos[hit])
    ra, rb = np.concatenate(ra), np.concatenate(rb)
    g = sparse.coo_matrix((np.ones(len(ra), dtype=np.int8), (ra, rb)), shape=(k, k))
    n, lab = csgraph.connected_components(g, directed=False)
    return coords, lab, n


def region_table(mask, vals, topn, best_cols=("nt1", "nt2")):
    """Крупнейшие области маски: диапазоны по осям (мин–макс и число различных значений) и средние метрики по клеткам области."""
    coords, lab, n = components(mask)
    if n == 0:
        return [], 0
    df = pd.DataFrame(coords, columns=[a for a, _ in AXES])
    for k, v in vals.items():
        df[k] = v[mask]
    df["lab"] = lab
    size = df.groupby("lab").size().sort_values(ascending=False)
    out = []
    for lb in size.index[:topn]:
        d = df[df["lab"] == lb]
        rng = {}
        for name, vv in AXES:
            lo, hi = int(d[name].min()), int(d[name].max())
            rng[name] = [vv[lo], vv[hi], int(d[name].nunique())]
        rec = dict(cells=int(len(d)), ranges=rng)
        for k in vals:
            rec[k] = float(d[k].mean())
        best = d.loc[sum(d[c] for c in best_cols).idxmax()]
        cen = d[[a for a, _ in AXES]].mean()
        centre = d.loc[((d[[a for a, _ in AXES]] - cen) ** 2).sum(axis=1).idxmin()]
        rec["centre"] = {name: vv[int(centre[name])] for name, vv in AXES}
        rec["centre_idx"] = [int(centre[name]) for name, _ in AXES]
        rec["centre_m"] = {k: float(centre[k]) for k in vals}
        rec["best"] = {name: vv[int(best[name])] for name, vv in AXES}
        rec["best_m"] = {k: float(best[k]) for k in vals}
        out.append(rec)
    return out, int(n)


def show(title, regs, nreg, k=10):
    print(f"{title}: областей {nreg}; крупнейшие (число клеток; средние по клеткам области; М1 / М2):")
    for i, r in enumerate(regs[:k]):
        print(f"  #{i + 1}: клеток {r['cells']}, N целевых {r['nt1']:.1f} / {r['nt2']:.1f}, N сделок {r['n1']:.1f} / {r['n2']:.1f}, доля {r['sh1']:.2f} / {r['sh2']:.2f}, "
              f"Σ $ {r['sum1']:.1f} / {r['sum2']:.1f}, просадка $ {r['dd1']:.1f} / {r['dd2']:.1f}")
        print("      " + "; ".join(f"{a} {v[0]}–{v[1]} ({v[2]})" if v[0] != v[1] else f"{a} {v[0]}" for a, v in r["ranges"].items()))
        b, bm = r["best"], r["best_m"]
        print("      лучшая по N целевых: " + " ".join(f"{a}={v}" for a, v in b.items()) +
              f" | N целевых {bm['nt1']:.0f} / {bm['nt2']:.0f}, Σ $ {bm['sum1']:.1f} / {bm['sum2']:.1f}, просадка $ {bm['dd1']:.1f} / {bm['dd2']:.1f}")


T0 = time.time()


def tick(msg):
    print(f"[{time.time() - T0:.0f} с] {msg}", flush=True)


def main(dwc, dn1, db):
    wc, n1 = load(os.path.join(dwc, "cells.bin"), 2), load(os.path.join(dn1, "cells.bin"), 1)
    tick("прочитано")
    m1, m2 = months(wc, n1)
    base = base_ref()
    b1, b2 = base["m1"], base["m2"]
    sh1, sh2 = b1[1] / b1[0], b2[1] / b2[0]
    print(f"база v787 по этим суткам: М1 N {b1[0]} целевых {b1[1]} доля {sh1:.3f} Σ {b1[2]:.2f} $; М2 N {b2[0]} целевых {b2[1]} доля {sh2:.3f} Σ {b2[2]:.2f} $")
    N1, N2 = to_nominal(m1["nt"]), to_nominal(m2["nt"])
    n1n, n2n = to_nominal(m1["n"]), to_nominal(m2["n"])
    thr1, thr2 = np.sort(N1.ravel())[int(0.95 * N1.size)], np.sort(N2.ravel())[int(0.95 * N2.size)]
    with np.errstate(divide="ignore", invalid="ignore"):
        s1, s2 = np.where(n1n > 0, N1 / n1n, 0.0), np.where(n2n > 0, N2 / n2n, 0.0)
    cand = (N1 >= thr1) & (N2 >= thr2) & (s1 >= sh1) & (s2 >= sh2) & (N1 > 0) & (N2 > 0)
    okc = axes_ok(cand)
    okc[~cand] = 0
    plat = cand & (okc == len(NOMINAL))
    tick("кандидаты и плато")
    print(f"испытаний {TRIALS}; порог верхних 5 %: N целевых М1 ≥ {thr1} (клеток {(N1 >= thr1).sum()}), М2 ≥ {thr2} ({(N2 >= thr2).sum()}); "
          f"кандидатов {cand.sum()}, в плато по правилу (все 12 осей) {plat.sum()}")
    print("кандидаты по числу осей, где ≥ 50 % соседей — кандидаты: " + ", ".join(f"{a} осей: {int((okc == a).sum())}" for a in range(len(NOMINAL), 5, -1)))
    sm1, sm2 = to_nominal(m1["sum"]), to_nominal(m2["sum"])
    d1, d2 = to_nominal(m1["dd"]), to_nominal(m2["dd"])
    vals = dict(nt1=N1, nt2=N2, n1=n1n, n2=n2n, sh1=s1, sh2=s2, sum1=sm1, sum2=sm2, dd1=d1, dd2=d2)
    rows = []
    for ax, (name, vv) in enumerate(AXES):
        for i, v in enumerate(vv):
            sl = [slice(None)] * len(NOMINAL)
            sl[ax] = i
            sl = tuple(sl)
            rows.append((name, i, float(v), int(cand[sl].sum()), int(plat[sl].sum()), int((okc[sl] >= 11).sum()), int(plat[sl].size), float(N1[sl].mean()), float(N2[sl].mean())))
    print("карта по осям: ось значение | кандидатов | плато (12 осей) | ≥ 11 осей | доля кандидатов в срезе | среднее N целевых М1 / М2 по срезу")
    for name, i, v, c, p, p11, n, a1, a2 in rows:
        print(f"  {name:9s} {str(v):6s} | {c:7d} | {p:3d} | {p11:6d} | {100 * c / n:6.2f} % | {a1:6.1f} / {a2:6.1f}")
    tick("карта осей")
    reg_p, np_ = region_table(plat, vals, 25)
    show("плато (правило PS-1094)", reg_p, np_)
    tick("области плато")
    reg_c, nc_ = region_table(cand, vals, 25)
    show("кандидаты без условия соседей (описание, не по правилу)", reg_c, nc_)
    tick("области кандидатов")
    if os.path.exists(db):
        os.remove(db)
    con = sqlite3.connect(db)
    con.execute("create table meta(k text primary key, v text)")
    con.executemany("insert into meta values(?,?)", [("trials", str(TRIALS)), ("windows", "wc [24:53]+[54:73], n1 [20:30]; сутки от T0 окна"),
                                                  ("base_m1", json.dumps(b1)), ("base_m2", json.dumps(b2)), ("thr_m1", str(thr1)), ("thr_m2", str(thr2)),
                                                  ("candidates", str(int(cand.sum()))), ("plateau", str(int(plat.sum()))),
                                                  ("note", "найдено на этих данных; просадка М2 — склейка (оценка)")])
    con.execute("create table axes(axis text, idx int, val real)")
    con.executemany("insert into axes values(?,?,?)", [(n, i, float(v)) for n, vs in AXES for i, v in enumerate(vs)])
    con.execute("create table levelsets(ls int primary key, tf int, k int, d real, n_bounce int, tau real)")
    con.executemany("insert into levelsets values(?,?,?,?,?,?)", [(i, *x) for i, x in enumerate(itertools.product(TF, K, D, NB, TAU))])
    con.execute("create table axis_map(axis text, idx int, val real, cand int, plateau int, axes11 int, cells int, mean_nt1 real, mean_nt2 real)")
    con.executemany("insert into axis_map values(?,?,?,?,?,?,?,?,?)", rows)
    con.execute("create table regions(kind text, rank int, cells int, nt1 real, nt2 real, n1 real, n2 real, sh1 real, sh2 real, sum1 real, sum2 real, dd1 real, dd2 real, ranges text, best text)")
    for kind, regs in (("plateau", reg_p), ("candidates", reg_c)):
        con.executemany("insert into regions values(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                        [(kind, i + 1, r["cells"], r["nt1"], r["nt2"], r["n1"], r["n2"], r["sh1"], r["sh2"], r["sum1"], r["sum2"], r["dd1"], r["dd2"],
                          json.dumps(r["ranges"]), json.dumps({"cell": r["best"], "m": r["best_m"]})) for i, r in enumerate(regs)])
    con.execute("create table cells(ls int, e int, e2 int, natr int, t1h int, t24 int, w int, m1_n int, m1_nt int, m1_sum real, m1_dd real, m2_n int, m2_nt int, m2_sum real, m2_dd real, cand int, axes_ok int)")
    fwi = np.array([0] + [(w - 1) // 5 + 1 for w in range(1, 16)])      # w → (fw, fx) номинальной сетки
    fxi = np.array([0] + [(w - 1) % 5 for w in range(1, 16)])
    cand_d = cand.reshape((384,) + NOMINAL[5:])[..., fwi, fxi]
    ok_d = okc.reshape((384,) + NOMINAL[5:])[..., fwi, fxi]
    ii = np.indices(DIST).reshape(len(DIST), -1)
    cols = [x.ravel() for x in (m1["n"], m1["nt"], m1["sum"], m1["dd"], m2["n"], m2["nt"], m2["sum"], m2["dd"], cand_d.astype(np.int8), ok_d)]
    tot = ii.shape[1]
    for lo in range(0, tot, 500_000):
        hi = min(tot, lo + 500_000)
        con.executemany("insert into cells values(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                        zip(*(ii[j, lo:hi].tolist() for j in range(7)), *(c[lo:hi].tolist() for c in cols)))
    con.execute("create index cells_ls on cells(ls)")
    con.execute("create index cells_cand on cells(cand, axes_ok)")
    con.commit()
    con.close()
    tick("sqlite записан")
    print(f"sqlite {db}: {tot} клеток")


if __name__ == "__main__":
    if len(sys.argv) < 4:
        print(__doc__)
        sys.exit(2)
    main(sys.argv[1], sys.argv[2], sys.argv[3])
