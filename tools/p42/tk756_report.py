#!/usr/bin/env python3
"""TK-756: отчёт по прогонам «сжатие NATR вместо порога» (`tk756_srv.sh`) — только srv, `/opt/venv/bin/python`.

  python3 tk756_report.py best  [<каталог прогонов>]            # `nr` лучшей из T1…T6 по Σ $ (равенство — меньший nr): число, для строки T9
  python3 tk756_report.py table [<каталог прогонов>] [<id,id…>]  # таблица строк (Markdown) + правило вердикта (PS-1093) → <каталог>/report.json

Строка: сетапов → кандидатов → сделок; Σ $ (ставка 500 $) за 30 дней (сутки входа 26.10–24.11), среднее, % к марже, победы, выходы по видам, Шарп по дням, R:R, стопы ($ и число), просадка ($ и % маржи),
перехай (сутки между новыми максимумами: самый длинный, средний, хвост), половины (26.10–09.11 / 10.11–24.11), прежние окна m01…m06 (сумма и по окнам). Без медианы; P&L простой.
Правило вердикта — дословно из предрегистрации PS-1093: Σ $ > Σ $ строки B0, сделок ≥ 2 × B0, Σ $ > 0 в обеих половинах и на m01…m06 суммарно.
"""
from __future__ import annotations

import collections
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import tk741_lib as T  # noqa: E402

CID = 7450001
ROOT = "/data/p42-tk756/runs"
LO, HI, MID1, MID2 = "2026-10-26", "2026-11-24", "2026-11-09", "2026-11-10"
WM = ("m01", "m02", "m03", "m04", "m05", "m06")
MAIN = ("T1", "T2", "T3", "T4", "T5", "T6")
ORDER = ("B0", "B1", "T1", "T2", "T3", "T4", "T5", "T6", "T7", "T8", "T9")


def cell(d, w):
    t0 = json.load(open(os.path.join(d, "t0.json"), encoding="utf-8"))[w]
    return T.A.read_cell(os.path.join(d, w, "%d-trades.csv" % CID), t0, w)


def row(root, rid):
    R = os.path.join(root, rid)
    f = json.load(open(os.path.join(R, "f749.json"), encoding="utf-8"))
    a = T.A.concat([cell("%s/trades/%s-sel" % (R, rid), "wc"), cell("%s/trades/%s-n1" % (R, rid), "n1")])
    lo, hi = T.sm.day_of(LO), T.sm.day_of(HI)
    inp = (a["eday"] >= lo) & (a["eday"] <= hi)
    a30 = {k: (v[inp] if isinstance(v, np.ndarray) and len(v) == len(inp) else v) for k, v in a.items()}    # окна шире набора (wc с 03.10): метрики — по суткам 26.10–24.11
    m, _p, _n = T.metrics(a30, lo, hi)
    pn, kd = np.asarray(a["pnl"])[inp], np.asarray(a["kind"])[inp]
    d1, d2 = T.sm.day_of(MID1), T.sm.day_of(MID2)
    h1 = (a["eday"] >= lo) & (a["eday"] <= d1)
    h2 = (a["eday"] >= d2) & (a["eday"] <= hi)
    halves = [dict(n=int(h1.sum()), sum=float(np.asarray(a["pnl"])[h1].sum())), dict(n=int(h2.sum()), sum=float(np.asarray(a["pnl"])[h2].sum()))]
    per = {}
    for w in WM:
        try:
            x = cell("%s/trades/%s-h1" % (R, rid), w)
            per[w] = dict(n=int(len(x["pnl"])), sum=float(np.asarray(x["pnl"]).sum()))
        except Exception as e:  # окно без сделок / нет файла — пишем явно
            per[w] = dict(n=0, sum=0.0, err=str(e)[:80])
    old = dict(n=sum(v["n"] for v in per.values()), sum=sum(v["sum"] for v in per.values()), per=per)
    return dict(id=rid, setups=f.get("n_setups"), cands=f.get("n_cand"), n=int(len(pn)), sum=float(pn.sum()), mean=float(pn.mean()) if len(pn) else None,
                pct_margin=float(pn.sum()) / T.STAKE_MARGIN * 100.0, wins=int((pn > 0).sum()), kinds=dict(collections.Counter(map(str, kd))),
                sharpe=m["sharpe"], rr=m["rr"], stops=m["stops"], loss_per_stop=m["loss_per_stop"], dd=m["dd"], dd_pct=m["dd_pct"], gap_longest=m["gap_longest"],
                gap_mean=m["gap_mean"], tail=m["tail"], halves=halves, old=old)


def verdict(r, b0):
    c = [r["sum"] > b0["sum"], r["n"] >= 2 * b0["n"], r["halves"][0]["sum"] > 0 and r["halves"][1]["sum"] > 0, r["old"]["sum"] > 0]
    return c, all(c)


def fmt(x, k=2):
    return "—" if x is None else ("%.*f" % (k, x))


def table(root, ids):
    rows = {i: row(root, i) for i in ids}
    b0 = rows.get("B0")
    out = ["найдено на этих данных (26.10–24.11), испытаний: 9 (T1…T9); B0, B1 — опорные строки. Ставка 500 $; маржа %s $.\n" % T.STAKE_MARGIN,
           "| строка | сетапов→канд.→сделок | Σ $ | среднее $ | % маржи | побед/всего | выходы | Шарп | R:R | стопов (убыток $) | просадка $ (% маржи) | перехай: длин./сред./хвост | половины Σ $ (сделок) | m01…m06 Σ $ (сделок) | правило 1·2·3·4 |",
           "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for i in ids:
        r = rows[i]
        v = ""
        if b0 and i.startswith("T"):
            c, ok = verdict(r, b0)
            v = "".join("✓" if x else "✗" for x in c) + (" ИНТЕРЕСНА" if ok else "")
        out.append("| %s | %s→%s→%d | %s | %s | %s | %d/%d | %s | %s | %s | %s (%s) | %s (%s) | %s / %s / %s | %s (%d) / %s (%d) | %s (%d) | %s |" % (
            i, r["setups"], r["cands"], r["n"], fmt(r["sum"]), fmt(r["mean"], 3), fmt(r["pct_margin"]), r["wins"], r["n"], ", ".join("%s %d" % kv for kv in sorted(r["kinds"].items())), fmt(r["sharpe"]),
            fmt(r["rr"]), r["stops"], fmt(r["loss_per_stop"]), fmt(r["dd"]), fmt(r["dd_pct"], 1), fmt(r["gap_longest"], 0), fmt(r["gap_mean"], 1), fmt(r["tail"], 0), fmt(r["halves"][0]["sum"]), r["halves"][0]["n"],
            fmt(r["halves"][1]["sum"]), r["halves"][1]["n"], fmt(r["old"]["sum"]), r["old"]["n"], v))
    out.append("\nпо прежним окнам (Σ $ / сделок): " + "; ".join("%s: %s" % (i, " ".join("%s %s/%d" % (w, fmt(rows[i]["old"]["per"][w]["sum"], 1), rows[i]["old"]["per"][w]["n"]) for w in WM)) for i in ids))
    json.dump(rows, open(os.path.join(root, "report.json"), "w", encoding="utf-8", newline="\n"), ensure_ascii=False)
    return "\n".join(out)


def main(argv):
    cmd = argv[0] if argv else "table"
    root = argv[1] if len(argv) > 1 else ROOT
    if cmd == "best":
        best = None
        for i in MAIN:
            f = json.load(open(os.path.join(root, i, "f749.json"), encoding="utf-8"))
            nr = 500 + 100 * (int(i[1]) - 1)
            if best is None or f["sum"] > best[0] + 1e-9:
                best = (f["sum"], nr)
        print(best[1])
        return 0
    ids = argv[2].split(",") if len(argv) > 2 else [i for i in ORDER if os.path.exists(os.path.join(root, i, "f749.json"))]
    print(table(root, ids))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
