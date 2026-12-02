#!/usr/bin/env python3
"""TK-741 (В-192): данные страницы :8090 — вкладка «Сделки» и вариант «база без выхода по времени» в «Эквити». Только srv; движок не запускает.

  python3 tk741_pagedata.py trades <каталог страницы /data/pages/ml>   # data/trades/index.json (сделки, кластеры, описание), data/trades/<i>.json (минутки сделки: max(14 суток, старейший пивот сетапа + 1 сутки) до входа … 1 сутки после выхода, цепочка окон, целые столбцы; TK-742, TK-752;
                                                                       #   TK-745: + все заявки `ord` и уровни сетапа `lv` из журнала движка TK-743, формат — tk745_orders.py), data/trades/check.json (счёт заявок по CSV и история для клик-тестов);
                                                                       #   TK745_REVIEW=<каталог прогона review_loop.sh> — на странице только этот набор (период D30, № сделок с 1000; TK-767)
  python3 tk741_pagedata.py equity                                      # /data/p42-tk741/page/{wa,wb,wc}/short-{trades,daily}.csv для варианта s4nt (tk684_variants.json)

Входы — res/trades.json, res/cluster.json (`tk741_cluster.py run`) и БД /data/p42-tk741/tk741.sqlite.
"""
from __future__ import annotations

import csv
import json
import os
import shutil
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import position as P  # noqa: E402
import tk741_lib as T  # noqa: E402
import tk741_cluster as C  # noqa: E402
import tk745_orders as O  # noqa: E402
import tk727_lib as L727  # noqa: E402      # natr(): the engine's NATR30 formula (data.rs natr_of), checked against natr_bp on 100 of 100 (TK-727)

TK743 = os.environ.get("TK743_ROOT", "/data/p42-tk743/trades")
# TK-742: minute bars up to 1 day after the exit; TK-752: history before the entry — max(14 days, the oldest pivot / setup level + 1 day), on each timeframe
PRE_MIN, PRE_PAD, POST_MIN = 14 * 1440, 1440, 1440
RES = T.RES
KIND_RU = {"stop": "стоп", "trail": "трейл", "rt": "возврат за уровень", "tx": "по времени"}
PERIOD_RU = {"D30": "прогон review_loop", "Q3": "01.07–30.09", "FJ": "фев–июн", "SEL": "июл–13.11", "JAN": "январь", "N1": "14–24.11"}


def r(x, d):
    return None if x is None else round(float(x), d)


def pack_bars(b, m0, m1):
    """Минутки [m0, m1] окна одной монеты → компактный словарь целых столбцов (TK-742): цены — в шагах цены (НОД всех значений), открытие — к закрытию прошлой минуты,
    максимум — к max(откр., закр.), минимум — к min(откр., закр.), закрытие — к открытию; оборот q — в центах ($ = q/100); g — номера минут без сделок (там всё 0, цена = прошлое закрытие)."""
    sl = slice(m0, m1 + 1)
    pres = b[6][sl].astype(bool)
    o, h, l, c = (np.where(pres, b[k][sl], 0).astype(np.int64) for k in range(4))
    qv = np.where(pres, b[4][sl], 0).astype(np.int64)
    vals = np.concatenate([o[pres], h[pres], l[pres], c[pres]])
    tick = int(np.gcd.reduce(vals)) if len(vals) else 1
    tick = max(tick, 1)
    o, h, l, c = o // tick, h // tick, l // tick, c // tick
    prev = np.empty_like(c)          # close of the previous minute carried across the gaps
    cc = np.where(pres, c, 0)
    idx = np.where(pres, np.arange(len(c)), 0)
    np.maximum.accumulate(idx, out=idx)
    ff = np.where(np.cumsum(pres) > 0, cc[idx], 0)
    prev[0], prev[1:] = 0, ff[:-1]
    do = np.where(pres, o - prev, 0)
    dh = np.where(pres, h - np.maximum(o, c), 0)
    dl = np.where(pres, np.minimum(o, c) - l, 0)
    dc = np.where(pres, c - o, 0)
    q = np.where(pres, np.rint(qv / 1e6), 0).astype(np.int64)
    assert (dh >= 0).all() and (dl >= 0).all(), "минутка с max/min внутри тела"
    return dict(v=1, n=int(len(c)), tick=tick, o=do.tolist(), h=dh.tolist(), l=dl.tolist(), c=dc.tolist(), q=q.tolist(), g=np.nonzero(~pres)[0].tolist()), int(sl.start)


def setup_oldest_ms(srows, t0w):
    """Самое раннее время сетапа сделки (мс эпохи): пивоты-члены (T, G), версии цены (V), зона (Z) и первый пивот торгуемого уровня (L: first_bar — часы от начала окна). Прочие уровни монеты (O) не берутся."""
    best = None
    for r in O.pack_setup(srows, 0):      # times — ms from the start of the window
        k = r[0]
        v = (r[4] if k == "Z" else r[2]) if k in ("T", "G", "V", "Z") else (r[5] * 3600000 if k == "L" else None)
        if v is not None:
            best = v if best is None else min(best, v)
    return None if best is None else t0w + best


def chain_bars(sym, own, t0, lo_ms, hi_ms):
    """Минутки монеты на общей оси по цепочке окон (TK-752): все окна дерева с файлом монеты, чьи минуты пересекают [lo_ms, hi_ms]; окно сделки главнее — его минуты видел движок.
    Возвращает ((o, h, l, c, qv, cf, pres), t0 оси, сколько минут окон-соседей разошлось с окном сделки на общих минутах, окна цепочки)."""
    segs = []
    for v in T.ALLW:
        b = C.bars(v, sym)
        if b is None:
            continue
        s, e = t0[v], t0[v] + len(b[0]) * 60000
        if v != own and (e <= lo_ms or s >= hi_ms):
            continue
        segs.append((v, s, e, b))
    segs.sort(key=lambda z: (z[0] == own, z[1]))      # the trade's window goes last (it overrides its neighbours)
    a0, a1 = min(z[1] for z in segs), max(z[2] for z in segs)
    n = (a1 - a0) // 60000
    arr = np.zeros((5, n))
    have = np.zeros(n, bool)
    diff = 0
    for v, s, e, b in segs:
        i = (s - a0) // 60000
        sl = slice(i, i + len(b[0]))
        pr = b[6].astype(bool)
        both = have[sl] & pr
        if v == own and both.any():
            diff += int((np.stack([b[k] for k in range(5)])[:, both] != arr[:, sl][:, both]).any(axis=0).sum())
        for k in range(5):
            arr[k, sl] = np.where(pr, b[k], arr[k, sl])
        have[sl] |= pr
    c = np.where(have, arr[3], np.nan)
    idx = np.where(have, np.arange(n), 0)
    np.maximum.accumulate(idx, out=idx)
    cf = np.where(np.cumsum(have) > 0, c[idx], np.nan)
    return (arr[0], arr[1], arr[2], arr[3], arr[4], cf, have), a0, diff, [z[0] for z in segs]


def build_trades(page):
    rows = json.load(open(RES + "/trades.json", encoding="utf-8"))
    cl = json.load(open(RES + "/cluster.json", encoding="utf-8"))
    out0 = os.path.join(page, "data", os.environ.get("TK745_OUT", "trades"))      # TK-805: the second set (data/trades-q3, period 01.07–30.09)
    out = out0 + ".new"                       # built alongside, then the directory is swapped (the page is never left without data)
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    a = T.load("nt", T.ALLW, with_sigsx=True)
    t0 = {w: int(a["t0"][np.nonzero(a["win"] == w)[0][0]]) for w in T.ALLW}
    # TK-767: the page holds only the set of the `review_loop.sh` run (owner 29.11: «какие остальные мне два месяца нужны»); the old periods FJ/SEL/JAN/N1 and the TK-743 log are not taken
    rv = os.environ.get("TK745_REVIEW", "")
    if not rv:
        sys.exit("нет TK745_REVIEW=<каталог прогона review_loop.sh> — «Сделки» показывают только его набор (TK-767)")
    rv_meta = json.load(open(rv + "/meta.json", encoding="utf-8"))
    rows2 = json.load(open(rv + "/res/trades.json", encoding="utf-8"))
    srcs = [(rows2, O.load_orderlog(rv + "/trades", rv_meta["prefix"], rv_meta["cid"], t0, rv_meta["wins"]))]
    allrows = [(rw, lg) for rows_, lg in srcs for rw in rows_]
    trades, sizes, ocheck, nord, nlv = [], [], {}, 0, 0
    hist, dsum = {}, 0
    for rw, lg in allrows:
        w, sym = rw["win"], rw["sym"]
        # TK-745: all orders and setup levels of the trade from the engine log (the key as in tk741_lib.read_win)
        orows, srows = lg[(w, sym, int(rw["level"]), int(rw["sig_ms"]) - t0[w])]
        ent_ms = t0[w] + rw["entry_min"] * 60000
        old_ms = setup_oldest_ms(srows, t0[w])
        want = ent_ms - PRE_MIN * 60000
        if old_ms is not None:
            want = min(want, old_ms - PRE_PAD * 60000)
        b, a0, dif, wins = chain_bars(sym, w, t0, want, t0[w] + (rw["exit_min"] + POST_MIN + 1) * 60000)
        dsum += dif
        n = len(b[0])
        sh = (t0[w] - a0) // 60000                 # minutes from the start of the chain axis to the start of the trade window
        ent, ext, sig = sh + rw["entry_min"], sh + rw["exit_min"], sh + rw["sig_min"]
        first = int(np.argmax(b[6]))
        m0w = max(0, (want - a0) // 60000)
        m0, m1 = max(first, m0w), min(n - 1, ext + POST_MIN)
        pk, _ = pack_bars(b, m0, m1)
        pk["t0"] = a0 + m0 * 60000
        have_d, want_d = (ent - m0) / 1440.0, (ent_ms - want) / 86400000.0
        hist[str(rw["i"])] = dict(have_d=round(have_d, 2), want_d=round(want_d, 2), pivot_d=None if old_ms is None else round((ent_ms - old_ms) / 86400000.0, 2), wins=wins)
        # TK-742: NATR30 as in the engine, on whole windows (burn-in — minutes before m0), the value «known at minute k» = NATR30 of the closed minute k − 1 (the engine takes natr[sig_ms // 60000 − 1]);
        # nat — in units of 1e-5 of the price fraction (0.001 %), −1 — no value (no minute, the window is shorter than 15 present minutes); sg — the number of the signal minute in the file
        nv = L727.natr(dict(h=b[1], l=b[2], c=b[3], pres=b[6].astype(bool)), 30)
        known = np.concatenate([[np.nan], nv[:-1]])
        pk["nat"] = np.where(np.isfinite(known[m0:m1 + 1]), np.rint(known[m0:m1 + 1] * 1e5), -1).astype(np.int64).tolist()
        pk["sg"] = int(sig - m0)
        nsg = known[sig]
        assert np.isfinite(nsg) and abs(nsg - rw["natr"]) <= 3e-8, ("NATR30 сигнала не совпал с движком", rw["i"], nsg, rw["natr"])
        off = t0[w] - pk["t0"]
        pk["ord"], pk["lv"] = O.pack_orders(orows, off), O.pack_setup(srows, off)
        dg = O.pack_diag(srows, off)
        if dg:
            pk["dg"] = dg      # TK-747: breakdown rows (only with `lm`); the app does not draw them yet
        nord += len(pk["ord"])
        nlv += len(pk["lv"])
        ocheck[str(rw["i"])] = O.count_orderlog(orows, srows)
        fn = "%s/%d.json" % (out, rw["i"])
        json.dump(pk, open(fn, "w"), separators=(",", ":"))
        sizes.append(os.path.getsize(fn))
        f = rw["f"]
        trades.append([rw["i"], rw["per"], rw["sym"], rw["entry_ms"], rw["exit_ms"], r(rw["entry_px"], 8), r(rw["exit_px"], 8), r(rw["lvl"], 8), rw["kind"], r(rw["pnl"], 6), rw["cluster"],
                       [r(f[k], 4) for k in C.FEATS], pk["t0"], m1 - m0 + 1,
                       r(rw["entry_px"] * (1.0 - rw["fees"] / C.STAKE), 8),      # be_px: the trade's fees for the page (App: (1 − be_px / entry) × stake); valid as breakeven only for one lot at the entry price
                       r(rw["be"], 8) if "be" in rw else None])      # TK-810: be — breakeven over the lots that entered (fill_px.breakeven); the page's «breakeven» line
    ver = int(os.path.getmtime(RES + "/trades.json"))
    if rv_meta:
        ver = max(ver, int(os.path.getmtime(rv + "/res/trades.json")))
    index = dict(v=ver, feats=C.FEATS, kinds=KIND_RU, periods=PERIOD_RU, k=cl["k"], silhouette=cl["silhouette"], margin=P.MARGIN_USD, pos=P.POS_USD, scale=P.SCALE,      # В-238: pnl in the inventory is the engine's $, the page × scale
                 clusters=[dict(id=c["id"], name=c["name"], med={k: r(v, 3) for k, v in c["med"].items()}) for c in cl["clusters"]],
                 cols=["i", "per", "sym", "entry_ms", "exit_ms", "entry_px", "exit_px", "lvl", "kind", "pnl", "cluster", "f", "c_t0", "c_n", "be_px", "be"], trades=trades)
    json.dump(index, open(out + "/index.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
    # TK-767: the cluster numbers are computed by the click test from index.json (the DB of old periods is not needed); here — only the order count and the history
    chk = {}
    chk["orders"] = ocheck
    chk["hist"] = hist
    json.dump(chk, open(out + "/check.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
    shutil.rmtree(out0 + ".old", ignore_errors=True)      # swap the directory: the previous one goes to .old, the new one takes its place
    if os.path.isdir(out0):
        os.rename(out0, out0 + ".old")
    os.rename(out, out0)
    shutil.rmtree(out0 + ".old", ignore_errors=True)
    out = out0
    hv = sorted(h["have_d"] for h in hist.values())
    short = [(i, h["have_d"], h["want_d"]) for i, h in hist.items() if h["have_d"] < h["want_d"] - 0.01]
    print("история до входа: сутки мин %.1f / медиана %.1f / макс %.1f; недотянули до желаемого %d из %d; разошлось минут окно сделки против соседей: %d" % (hv[0], hv[len(hv) // 2], hv[-1], len(short), len(hv), dsum))
    print("data/trades: сделок %d, заявок %d, строк уровней %d, кластеров %d, файлы сделок %.1f МБ (на сделку: среднее %d КБ, макс %d КБ), index.json %d КБ, v=%d" % (len(trades), nord, nlv, cl["k"], sum(sizes) / 1e6, sum(sizes) / len(sizes) / 1024, max(sizes) / 1024, os.path.getsize(out + "/index.json") // 1024, ver))
    return 0


def build_equity():
    """Каталоги окон wa / wb / wc для варианта s4nt: сделки V0nt (копия файла прогона) и суточный ряд по дню входа (охрана G7: Σ ряда == Σ net сделок)."""
    for w in T.SEL:
        d = "%s/page/%s" % (T.ROOT, w)
        os.makedirs(d, exist_ok=True)
        src = os.path.join(T.run_dir("nt", w), w, "%d-trades.csv" % T.CID["nt"])
        shutil.copyfile(src, d + "/short-trades.csv")
        rows = list(csv.DictReader(open(src, encoding="utf-8", newline="")))
        day = {}
        for x in rows:
            day[int(x["entry_day"])] = day.get(int(x["entry_day"]), 0.0) + float(x["net"])
        with open(d + "/short-daily.csv", "w", encoding="utf-8", newline="") as f:
            f.write("day,pnl\n")
            for k in sorted(day):
                f.write("%d,%.6f\n" % (k, day[k]))
        print(d, len(rows), "сделок")
    return 0


if __name__ == "__main__":
    cmd = sys.argv[1]
    sys.exit(build_trades(sys.argv[2]) if cmd == "trades" else build_equity())
