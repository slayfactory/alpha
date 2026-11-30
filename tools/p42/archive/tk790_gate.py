#!/usr/bin/env python3
"""TK-790: наборы уровней сетки П-42 §13.84 и гейт «байт в байт» `breakout grid` против `breakout tick`.

  tk790_gate.py levels <файл>                       — 384 набора уровней (tf, k, d, n_bounce, tau); n_bounce = 3 → lz = 0
  tk790_gate.py levels15 <файл>                     — TK-792: 96 наборов уровней tf = 15 (L384…L479; номера прежних 384 не меняются)
  tk790_gate.py gate15 <bin> <wc|n1> <каталог> [число наборов, 4] [клеток на набор, 40] [seed]   — то же, что gate, но только наборы tf = 15
  tk790_gate.py gate <bin> <wc|n1> <каталог> [число наборов, 4] [клеток на набор, 40] [seed]
      — выбирает наборы (всегда есть n_bounce = 3 и tf 30 / 120 / 240) и клетки по всем осям, считает их `breakout grid --dump`
        и `breakout tick`, сравнивает `short-trades.csv` побайтно; печатает итог и время клеток/с по каждому набору.
Только srv (пути /data/...)."""
import itertools
import os
import random
import subprocess
import sys

TF = [30, 60, 120, 240]
TF15 = [15]          # TK-792: наборы tf = 15 нумеруются после прежних 384 (L384…L479)
K = [1, 2, 3]
D = [0.3, 0.5, 0.8, 1.2]
NB = [2, 3]
TAU = [0.1, 0.15, 0.2, 0.3]
E = [0.05, 0.1, 0.15, 0.2, 0.3]
E2 = [0.0, 0.03, 0.05, 0.1]
NATR = [0.1, 0.2, 0.3, 0.4]
T1H = [0.3, 0.4, 0.5, 0.6, 0.7]
T24 = [20, 50, 100]
FW = [30, 60, 120]
FX = [240, 300, 400, 600, 900]
NW = 16

B = "/data/p42-review/fx300rk-jw33-0221-v787"
GRAPH = "/data/p42-review/fx300rk-jw33-0221/graph.json"
WIN = {
    "wc": dict(t0="2026-09-01", segs=["24:53", "54:73"]),
    "n1": dict(t0="2026-10-25", segs=["20:30"]),
}


def level_sets(tfs=TF, start=0):
    out = []
    for i, (tf, k, d, nb, tau) in enumerate(itertools.product(tfs, K, D, NB, TAU), start):
        s = f"L{i:03d} tf={tf} k={k} d={d} n_bounce={nb} tau={tau}"
        if nb == 3:
            s += " lz=0"
        out.append(s)
    return out


def win_of(wi):
    return (0, 0) if wi == 0 else (FW[(wi - 1) // 5], FX[(wi - 1) % 5])


def cell_keys(ei, e2i, ni, ti, t24i, wi):
    s = f"e={E[ei]} e2={E2[e2i]} natr_min={NATR[ni]} t1h={T1H[ti]} t24={T24[t24i]}"
    fw, fx = win_of(wi)
    return s + (" fw=0 fx=0 ft=1 fc=1" if fw == 0 else f" fw={fw} fx={fx}")


def sh(cmd, **kw):
    return subprocess.run(cmd, shell=True, check=True, **kw)


def gate(binp, w, out, nsets=4, ncell=40, seed=790, tf15=False):
    rnd = random.Random(seed)
    sets = level_sets(TF15, 384) if tf15 else level_sets()
    pick = [rnd.choice([s for s in sets if "n_bounce=3" in s])]
    if tf15:       # TK-792: все наборы tf = 15; хотя бы один с n_bounce = 3 (lz = 0) и по одному с k = 1 и k = 3
        pick.append(rnd.choice([s for s in sets if " k=1 " in s and "n_bounce=2" in s]))
        pick.append(rnd.choice([s for s in sets if " k=3 " in s and "n_bounce=2" in s]))
    else:
        pick.append(rnd.choice([s for s in sets if "tf=30 " in s and "n_bounce=2" in s]))
        pick.append(rnd.choice([s for s in sets if "tf=240 " in s and "n_bounce=2" in s]))
        pick.append(rnd.choice([s for s in sets if "tf=120 " in s and "n_bounce=2" in s]))
    pick = list(dict.fromkeys(pick))
    while len(pick) < nsets:
        s = rnd.choice(sets)
        if s not in pick:
            pick.append(s)
    cells = []  # (метка, id набора, ключи уровней, индексы)
    for s in pick:
        sid, keys = s.split(" ", 1)
        got = set()
        # крайние значения каждой оси + случайные
        for ax, hi in enumerate([5, 4, 4, 5, 3, NW]):
            for v in (0, hi - 1):
                idx = [rnd.randrange(h) for h in [5, 4, 4, 5, 3, NW]]
                idx[ax] = v
                got.add(tuple(idx))
        while len(got) < ncell:
            got.add(tuple(rnd.randrange(h) for h in [5, 4, 4, 5, 3, NW]))
        for ix in sorted(got):
            cells.append((f"{sid}_" + "".join(f"{x:02d}" for x in ix), sid, keys, ix))
    os.makedirs(out, exist_ok=True)
    lv = f"{out}/levels.txt"
    open(lv, "w").write("\n".join(pick) + "\n")
    open(f"{out}/dump.txt", "w").write("".join(f"{m} {sid} " + " ".join(map(str, ix)) + "\n" for m, sid, _, ix in cells))
    open(f"{out}/variants.txt", "w").write(
        "".join(f"{m} {keys} {cell_keys(*ix)}\n" for m, _, keys, ix in cells))
    c = WIN[w]
    sf = f"/data/p42-tk790/syms-{w}.txt"
    syms = open(sf).read().strip()
    env = f"P42_T0={c['t0']} P42_SIDES=short"
    common = f"--cache /data/p42-tk621/{w}/cache --trades /data/p42-tk621/{w}/aggtrades --symbols '{syms}' --threads 7 --cap-gb 12 " \
             "--tick-store /data/p42-tk599/tick-store --tick-store-cap-gb 3 --tick-store-min-free-gb 5"
    segs = " ".join(f"--seg {s}" for s in c["segs"])
    sh(f"rm -rf {out}/grid {out}/tick")
    sh(f"{env} {binp} breakout grid {common} --graph {GRAPH} --levels {lv} {segs} --out {out}/grid --dump {out}/dump.txt 2>&1 | tee {out}/grid.log | tail -8")
    sh(f"{env} {binp} breakout tick {common} --variants {out}/variants.txt --out {out}/tick --graph {GRAPH} > {out}/tick.log 2>&1")
    bad = 0
    for m, *_ in cells:
        a = f"{out}/grid/dump/{m}/short-trades.csv"
        b = f"{out}/tick/{m}/short-trades.csv"
        if not os.path.exists(a) or not os.path.exists(b):
            print("НЕТ ФАЙЛА", m, os.path.exists(a), os.path.exists(b))
            bad += 1
            continue
        if open(a, "rb").read() != open(b, "rb").read():
            print("РАЗНЫЕ", m)
            bad += 1
    ntr = sum(max(0, sum(1 for _ in open(f"{out}/tick/{m}/short-trades.csv")) - 1) for m, *_ in cells if os.path.exists(f"{out}/tick/{m}/short-trades.csv"))
    print(f"гейт {w}: клеток {len(cells)}, расхождений {bad}, сделок суммарно {ntr}")
    return bad


if __name__ == "__main__":
    a = sys.argv[1:]
    if a and a[0] == "levels":
        open(a[1], "w").write("\n".join(level_sets()) + "\n")
        print(len(level_sets()), "наборов")
    elif a and a[0] == "levels15":
        open(a[1], "w").write(chr(10).join(level_sets(TF15, 384)) + chr(10))
        print(len(level_sets(TF15, 384)), "наборов tf = 15")
    elif a and a[0] in ("gate", "gate15"):
        n = int(a[4]) if len(a) > 4 else 4
        c = int(a[5]) if len(a) > 5 else 40
        s = int(a[6]) if len(a) > 6 else 790
        sys.exit(1 if gate(a[1], a[2], a[3], n, c, s, a[0] == "gate15") else 0)
    else:
        print(__doc__)
        sys.exit(2)
