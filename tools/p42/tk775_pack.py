#!/usr/bin/env python3
"""TK-775: переключатели правил входа «Сделок» — упаковка прогона `review_loop.sh --sw` (движок с `P42_SW=1`) в `res/sw.json` для страницы. Только srv.

  python3 tk775_pack.py <каталог прогона>      (после review_rows.py: нужны meta.json и res/trades.json прогона)
    → <каталог>/res/sw.json; печатает гейт «переключатели на своих значениях = набор движка» (сделка в сделку, Σ $).

Строка сигнала (`sw`, порядок движка: время, расстояние, монета, уровень) — сигнал с исходом сделки без ограничений портфеля и значениями переключателей
(минут от постановки, подход за 5 / 15 / 30 / 60 мин, цепь проторговки, отрыв). Сделка страницы (`tr`) — только у сигналов, чья сделка попадает в набор (сутки окна и периода),
в формате `data/trades/index.json` (признаки и кластер — как review_rows.py). Портфель страница ведёт сама (`lib/switches.ts`); здесь — тот же портфель для гейта.
"""
from __future__ import annotations

import csv
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import tk741_lib as T  # noqa: E402
import tk741_cluster as C  # noqa: E402
from review_cells import CID, WINS  # noqa: E402

MIN = 60000
COLS = ["ms", "dist", "si", "level", "wait", "ra5", "ra15", "ra30", "ra60", "fq", "fqd", "exit_ms", "hard", "tr"]
I_NEW = 100000          # № сделок, которых нет в наборе движка (графика сделки нет)


def r(v, k):
    return None if v is None or not np.isfinite(v) else round(float(v), k)


def passes(x, lv):
    """Те же условия, что `switches::pass` движка."""
    if x["wait"] == -1:
        return True
    w = x["wait"]
    if w < lv["fw"] or (lv["fx"] > 0 and w > lv["fx"]):
        return False
    if lv["fq"] > 0 and (x["fqd"] or x["fq"] < lv["fq"]):
        return False
    if lv["ra"]:
        v = x["ra%d" % lv["raw"]]
        if v is not None and v >= round(lv["ra"] * 1000):
            return False
    return True


def portfolio(rows, pc):
    """Портфель движка (`run_tick_xb` при pr = pw = 0, без ek / xb / mk; попытки `zn`): номера принятых строк."""
    busy, cool, cpause, streak = {}, {}, {}, {}
    gstops, gpause, consumed, opn, out, att = [], 0, set(), [], [], {}
    zn = pc.get("zn", 0)
    for k, x in enumerate(rows):
        t = x["ms"]
        while opn and opn[0][0] <= t:
            ex, si, key, hard = opn.pop(0)
            busy[si] = False
            cool[si] = ex + pc["cool_min"] * MIN
            if hard:
                if pc["reentry"] == 1:
                    consumed.add(key)
                if zn > 0 and 0 < att.get(key, 0) <= zn:       # TK-773 (`zn`): стоп оставляет уровень живым, пока попыток ≤ zn
                    consumed.discard(key)
                streak[si] = streak.get(si, 0) + 1
                if streak[si] >= pc["m_stops"]:
                    cpause[si] = ex + pc["mm_min"] * MIN
                    streak[si] = 0
                gstops.append(ex)
                while gstops and ex >= gstops[0] + pc["w_min"] * MIN:
                    gstops.pop(0)
                if len(gstops) >= pc["s_glob"]:
                    if pc["ww_min"] > 0:
                        gpause = ex + pc["ww_min"] * MIN
                    gstops = []
            else:
                streak[si] = 0
        si, key = x["si"], (x["si"], x["level"])
        if key in consumed or (pc["busy"] and busy.get(si)) or t < cool.get(si, 0) or t < cpause.get(si, 0) or t < gpause or len(opn) >= pc["p"]:
            continue
        if pc["reentry"] == 0:
            consumed.add(key)
        if zn > 0:
            att[key] = att.get(key, 0) + 1
        busy[si] = True
        opn.append((x["exit_ms"], si, key, x["hard"]))
        opn.sort(key=lambda o: o[0])
        out.append(k)
    return out


def feats(w, sym, t, lvl, first_bar):
    b, btc = C.bars(w, sym), C.bars(w, "BTCUSDT")
    if b is None or btc is None or t < 1441:
        return None
    f = C.features(b, btc, t, lvl, first_bar)
    v = [f[k] for k in C.FEATS]
    return v if np.isfinite(v).all() else None


def main(root):
    meta = json.load(open(root + "/meta.json", encoding="utf-8"))
    tag, lo, hi = meta["tag"], meta["lo"], meta["hi"]
    lo_d, hi_d = T.sm.day_of(lo), T.sm.day_of(hi)
    live_rows = json.load(open(root + "/res/trades.json", encoding="utf-8"))
    live_i = {(x["win"], x["sym"], int(x["sig_ms"])): x["i"] for x in live_rows}
    cl = json.load(open(T.RES + "/cluster.json", encoding="utf-8"))
    mu, sd = np.array(cl["mu"]), np.array(cl["sd"])
    cen = np.array([[c["z"][k] for k in C.FEATS] for c in cl["clusters"]])
    ids = [c["id"] for c in cl["clusters"]]
    out = dict(v=int(os.path.getmtime(root + "/res/trades.json")), cols=COLS, wins={}, trades=[], tag=tag, lo=lo, hi=hi, keys=meta.get("keys", ""))
    nxt, gate_rows = I_NEW, []
    for w in WINS:
        d = "%s/trades/%s-%s" % (root, tag, "sel" if w == "wc" else "n1")
        kd = os.path.join(d, w)
        t0 = int(json.load(open(d + "/t0.json", encoding="utf-8"))[w])
        lvj = json.load(open("%s/%d-sw-live.json" % (kd, CID), encoding="utf-8"))
        for k in ("live", "fqb", "raw", "fq_cap", "port"):
            if k in out and out[k] != lvj[k]:
                sys.exit("окна с разными ключами: %s" % k)
            out[k] = lvj[k]
        a = T.A.read_cell("%s/sw/%d-trades.csv" % (kd, CID), t0, w, lo if w == "wc" else None)      # TK-791: wc — с суток lo прогона, как в review_rows
        sx = {}
        with open("%s/sw/%d-sigsx.csv" % (kd, CID), encoding="utf-8", newline="") as f:
            for q in csv.DictReader(f):
                sx[(q["sym"], int(q["level"]), int(q["sig_ms"]))] = q
        inper = {}
        for i in range(len(a["pnl"])):
            if lo_d <= a["eday"][i] <= hi_d:
                inper[(a["sym"][i], int(a["level"][i]), int(a["sig_ms"][i]))] = i
        rows = []
        with open("%s/%d-sw.csv" % (kd, CID), encoding="utf-8", newline="") as f:
            for q in csv.DictReader(f):
                ra = {k: (None if q[k] == "" else int(q[k])) for k in ("ra5", "ra15", "ra30", "ra60")}
                x = dict(ms=int(q["sig_ms"]), dist=int(q["dist"]), si=int(q["si"]), level=int(q["level"]), wait=int(q["wait"]), fq=int(q["fq"]), fqd=int(q["fqd"]),
                         exit_ms=int(q["exit_ms"]), hard=int(q["hard"]), tr=-1, **ra)
                i = inper.get((q["sym"], x["level"], x["ms"] + t0))
                if i is not None:
                    s = sx[(q["sym"], x["level"], x["ms"])]
                    lvl, fb, natr = abs(int(s["level_px_e8"])) / 1e8, int(s["first_bar"]), int(s["natr_e8"]) / 1e8
                    fv = feats(w, q["sym"], int(a["sig_min"][i]), lvl, fb)
                    lab = 0
                    if fv is not None:
                        z = np.clip((C.transform(np.array([fv])) - mu) / np.where(sd > 0, sd, 1.0), -4.0, 4.0)
                        lab = ids[int(((z[:, None, :] - cen[None]) ** 2).sum(-1).argmin(1)[0])]
                    ex = a["entry_px_e8"][i] / 1e8
                    gi = live_i.get((w, q["sym"], x["ms"] + t0))
                    if gi is None:
                        gi, nxt = nxt, nxt + 1
                    out["trades"].append([gi, "D30", q["sym"], int(a["entry_ms"][i]), int(a["exit_ms"][i]), r(ex, 8), r(ex * (1.0 - a["gross"][i] / C.STAKE), 8), r(lvl, 8), str(a["kind"][i]),
                                          r(a["pnl"][i], 6), int(lab), [None] * len(C.FEATS) if fv is None else [r(v, 4) for v in fv], None, None,
                                          r(ex * (1.0 - a["fees"][i] / C.STAKE), 8), r(natr, 10)])
                    x["tr"] = len(out["trades"]) - 1
                rows.append(x)
        out["wins"][w] = [[x[c] for c in COLS] for x in rows]
        acc = portfolio([x for x in rows if passes(x, out["live"])], out["port"])
        sel = [x for x in rows if passes(x, out["live"])]
        gate_rows += [out["trades"][sel[k]["tr"]] for k in acc if sel[k]["tr"] >= 0]
        print("%s: сигналов с исходом %d, сделок набора %d" % (w, len(rows), sum(1 for x in rows if x["tr"] >= 0)))
    # гейт: переключатели на своих значениях → ровно набор движка (сделка в сделку: монета, вход, $)
    eng = sorted((x["sym"], int(x["entry_ms"]), round(x["pnl"], 6)) for x in live_rows)
    mine = sorted((x[2], int(x[3]), round(x[9], 6)) for x in gate_rows)
    ok = eng == mine
    out["gate"] = dict(ok=ok, n=len(mine), sum=round(sum(x[2] for x in mine), 6), engine_n=len(eng), engine_sum=round(sum(x[2] for x in eng), 6))
    os.makedirs(root + "/res", exist_ok=True)
    json.dump(out, open(root + "/res/sw.json", "w", encoding="utf-8", newline="\n"), ensure_ascii=False, separators=(",", ":"))
    print("ГЕЙТ переключателей (свои значения → набор движка): %s; набор %d сд. Σ %.2f $, движок %d сд. Σ %.2f $; сделок страницы всего %d, sw.json %d КБ"
          % ("PASS" if ok else "FAIL", len(mine), out["gate"]["sum"], len(eng), out["gate"]["engine_sum"], len(out["trades"]), os.path.getsize(root + "/res/sw.json") // 1024))
    if not ok:
        print("только движок:", sorted(set(eng) - set(mine))[:10])
        print("только страница:", sorted(set(mine) - set(eng))[:10])
    return 0 if ok else 5


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
