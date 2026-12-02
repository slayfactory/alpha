#!/usr/bin/env python3
"""TK-745: строки сделок набора «30 дней» из свежего прогона движка (`review_loop.sh`) — в формате `res/trades.json` вкладки «Сделки» (tk741_cluster.cmd_run). Только srv.

  python3 review_rows.py <каталог прогона> <метка> <первые сутки ISO> <последние сутки ISO> [<ключи> <бинарь> <md5>]
    → <каталог>/res/trades.json (№ сделок с 1000, период D30), <каталог>/meta.json, <каталог>/summary.json; печатает «сделок, Σ $».

Сделки — окна wc (с суток `lo`, TK-791: 25.09–13.11; зачёт окна — с 03.10, раньше — wb) и n1 (14.11–24.11) прогона, отобранные по суткам входа (UTC, как `entry_day` движка).
TK-805: `P42_WINRANGE="wa:2026-07-01:2026-08-25,wb:2026-08-26:2026-09-24,wc:2026-09-25:2026-09-30"` — свои окна и сутки входа каждого (как tk800_run.py; все окна — часть «sel»
прогона, n1 нет), период строк — `P42_PER` (по умолчанию D30). Признаки — `tk741_cluster.features` (только минутки ≤ t−1); кластер — ближайший центр
уже подогнанных кластеров TK-741 (`res/cluster.json`: mu, sd, центры z; кластеры не пересчитываются, «найдено на этих данных» на сделки набора не распространяется).
"""
from __future__ import annotations

import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import tk741_lib as T  # noqa: E402
import tk741_cluster as C  # noqa: E402
import tk745_orders as O  # noqa: E402
import fill_px as FP  # noqa: E402
from review_cells import CID, WINS  # noqa: E402

I0 = 1000      # trade numbers of the set in index.json (earlier ones — 0…531)
WC_FIRST = "2026-09-15"      # wc: T0 = 01.09, the engine trades from day T0 + 14 (`GRID_START_DAY`)


def winrange(spec):
    """TK-805: «окно:первые:последние,…» → [(окно, первые ISO, последние ISO)]."""
    out = []
    for part in spec.split(","):
        w, a, b = part.split(":")
        if w not in T.SEL or T.sm.day_of(a) > T.sm.day_of(b):
            raise SystemExit("P42_WINRANGE: «%s» — окно wa / wb / wc и первые ≤ последние сутки" % part)
        out.append((w, a, b))
    return out


def read_parts(root, tag, lo, wr):
    if wr:                                                                 # TK-805: each window — in its own entry days (the window seam as in tk800_run.py, not as the scoring of tk726_seam)
        parts = []
        for w, a, b in wr:
            x = T.read_win("nt", w, d="%s/trades/%s-sel" % (root, tag), cid=CID, lo=a)
            parts.append(T.sm.take(x, (x["eday"] >= T.sm.day_of(a)) & (x["eday"] <= T.sm.day_of(b))))
        return parts
    if T.sm.day_of(lo) < T.sm.day_of(WC_FIRST):                            # TK-791: wc counts from day T0 + 14 (15.09), the window scoring — from 03.10; the trades of 25.09–02.10 lie in the wc file (n1 is its own window from 14.11, we do not give it «lo»)
        raise SystemExit("--lo %s раньше первых суток движка wc (%s)" % (lo, WC_FIRST))
    return [T.read_win("nt", w, d="%s/trades/%s-%s" % (root, tag, "sel" if w == "wc" else "n1"), cid=CID, lo=lo if w == "wc" else None) for w in WINS]


def main(root, tag, lo, hi, keys="", binp="", md5=""):
    wr = winrange(os.environ["P42_WINRANGE"]) if os.environ.get("P42_WINRANGE") else None
    per = os.environ.get("P42_PER", "D30")
    a = T.A.concat(read_parts(root, tag, lo, wr))
    lo_d, hi_d = T.sm.day_of(lo), T.sm.day_of(hi)
    sel = np.nonzero((a["eday"] >= lo_d) & (a["eday"] <= hi_d))[0]
    cl = json.load(open(T.RES + "/cluster.json", encoding="utf-8"))
    mu, sd = np.array(cl["mu"]), np.array(cl["sd"])
    cen = np.array([[c["z"][k] for k in C.FEATS] for c in cl["clusters"]])
    ids = [c["id"] for c in cl["clusters"]]
    n = len(sel)
    F = np.full((n, len(C.FEATS)), np.nan)
    for r, i in enumerate(sel):
        w, s = a["win"][i], a["sym"][i]
        t = int(a["sig_min"][i])
        if t < 1441:
            continue
        b, btc = C.bars_at(w, s, t), C.bars_at(w, "BTCUSDT", t)      # TK-778: the minute-bar days before the signal, not the coin's whole file (the numbers are the same — test_tk741)
        if b is None or btc is None:
            continue
        f = C.features(b[0], btc[0], b[1], float(a["lvl"][i]), int(a["first_bar"][i]), t_abs=t)
        F[r] = [f[k] for k in C.FEATS]
    ok = np.isfinite(F).all(1)
    Z = np.clip((C.transform(F) - mu) / np.where(sd > 0, sd, 1.0), -4.0, 4.0)
    lab = np.full(n, 0)
    if ok.any():
        lab[ok] = [ids[j] for j in ((Z[ok][:, None, :] - cen[None]) ** 2).sum(-1).argmin(1)]
    ex = a["entry_px_e8"][sel] / 1e8
    # TK-810: the exit price — from the fills of the order log (fill_px.py), not `вход × (1 − gross / 500 $)` (that one put the line of one lot at half the move)
    lg = O.load_orderlog(root + "/trades", tag, CID, {w: int(a["t0"][np.nonzero(a["win"] == w)[0][0]]) for w in sorted(set(a["win"][sel]))}, sorted(set(a["win"][sel])))
    avg_exit, be, nlots = np.zeros(len(sel)), np.zeros(len(sel)), np.zeros(len(sel), np.int64)
    for r, i in enumerate(sel):
        key = (str(a["win"][i]), str(a["sym"][i]), int(a["level"][i]), int(a["sig_ms"][i]) - int(a["t0"][i]))
        avg_exit[r], g, nlots[r] = FP.exit_px(lg[key][0])
        FP.check_gross(g, float(a["gross"][i]), key)
        be[r] = FP.breakeven(lg[key][0], float(a["fees"][i]))          # TK-810: breakeven over the lots that entered (page: column `be`)
    rows = []
    for r, i in enumerate(sel):
        rows.append(dict(i=I0 + r, win=str(a["win"][i]), per=per, sym=str(a["sym"][i]), level=int(a["level"][i]), sig_ms=int(a["sig_ms"][i]), entry_ms=int(a["entry_ms"][i]), exit_ms=int(a["exit_ms"][i]),
                         sig_min=int(a["sig_min"][i]), entry_min=int(a["entry_min"][i]), exit_min=int(a["exit_min"][i]), entry_px=float(ex[r]), exit_px=float(avg_exit[r]), be=float(be[r]), lvl=float(a["lvl"][i]), kind=str(a["kind"][i]),
                         gross=float(a["gross"][i]), fees=float(a["fees"][i]), pnl=float(a["pnl"][i]), natr=float(a["natr"][i]), cluster=int(lab[r]),
                         f={k: (None if not np.isfinite(F[r, j]) else float(F[r, j])) for j, k in enumerate(C.FEATS)}))
    rows.sort(key=lambda x: x["entry_ms"])
    for r, x in enumerate(rows):
        x["i"] = I0 + r
    os.makedirs(root + "/res", exist_ok=True)
    json.dump(rows, open(root + "/res/trades.json", "w", encoding="utf-8", newline="\n"), ensure_ascii=False)
    meta = dict(tag=tag, prefix=tag, cid=CID, wins=[x[0] for x in wr] if wr else list(WINS), per=per, lo=lo, hi=hi, keys=keys, bin=binp, md5=md5, n=n)
    if os.environ.get("P42_GRAPH"):                                        # TK-776: a run over the block graph — `keys` on top of the graph (a copy of the graph in the run directory)
        meta["graph"] = os.environ["P42_GRAPH"]
    json.dump(meta, open(root + "/meta.json", "w", encoding="utf-8", newline="\n"), ensure_ascii=False)
    pn = np.array([x["pnl"] for x in rows])
    kinds = {k: int(sum(1 for x in rows if x["kind"] == k)) for k in sorted({x["kind"] for x in rows})}
    summ = dict(n=n, sum=float(pn.sum()) if n else 0.0, mean=float(pn.mean()) if n else None, kinds=kinds, stops=kinds.get("stop", 0), no_features=int((~ok).sum()), lo=lo, hi=hi)
    json.dump(summ, open(root + "/summary.json", "w", encoding="utf-8", newline="\n"), ensure_ascii=False)
    print("%s %s…%s: сделок %d, Σ %.2f $, на сделку %s $, по виду выхода %s, без полного набора признаков %d, одной частью %d" % (per, lo, hi, n, summ["sum"], "—" if not n else "%.3f" % summ["mean"], kinds, summ["no_features"], int((nlots == 1).sum())))
    return 0


if __name__ == "__main__":
    go = os.environ.get("REVIEW_ROWS_GO")                                  # TK-778 (review_srv.sh): the process starts together with the engine, reads the trades on the «go» line from the pipe
    if go:
        with open(go, encoding="utf-8") as f:
            if f.readline().strip() != "go":
                sys.exit(3)
    sys.exit(main(*sys.argv[1:]))
