#!/usr/bin/env python3
"""TK-856: page data of «Сделки» · «База (бот)» — the frozen base of the paper bot over 01.01.2026 … D (srv only; called by run.sh).

  python3 tk856_build.py <root /data/tk856> <D ISO> <page /data/pages/ml>
    → <page>/data/trades-base/index.json (the «Сделки» inventory format + columns mfe / mae), <root>/base-D.json (summary + check).

Rows: the 10 TK-847 windows (hist/<w>/f190), each on its owned entry days (lib824 L.WIN, UTC entry day), then the forward window
(fwd/w-D/f190, T0 05.11) on 25.11 … D. МПП / МПУ (mfe / mae, engine $ at the 500 $ nominal; the page × scale) — the best / the worst P&L of
the position on every aggTrade entry … exit of the coin: lots already exited at their fill prices + open lots marked at the trade price
(1 − p / lot entry), lot sizes as filled (`size_u`), exit fills are points of the path; MINUS the trade's fees and funding (constant over the
path), so the last point = the trade's P&L after fees and МПП ≥ P&L ≥ МПУ. Cache <root>/mpp.json (key: sym|absolute signal ms).
TK-861 (В-255): env from run.sh — TK_LINE (engine line, f190), TK_SUB (page dir, trades-base), TK_PER / TK_PNAME (period id / name, BASE / «База (бот)»),
TK_LEV (page leverage of this run, index `lev`; empty = the page's), TK_STOP (key `s`; empty = the graph's 4 %).
"""
from __future__ import annotations

import csv
import datetime as dt
import json
import os
import shutil
import sys
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fill_px as FP  # noqa: E402
import tape as TP  # noqa: E402      # TK-816 tick-store reader (tools/p42/tk816/tape.py)
import bars42 as BARS  # noqa: E402      # TK-899 B2 merged minute store reader (tools/p42/bars42.py)
import zipfile  # noqa: E402
import numpy as np  # noqa: E402
sys.path.insert(1, "/data/p42-review/code")      # the «Сделки» packers of the page (tk745_orders, tk727_lib; tk741_pagedata.pack_bars copied as PB below)
import tk745_orders as O  # noqa: E402
import tk727_lib as L727  # noqa: E402

E8 = 1e8
WIN = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24")]       # = lib824 L.WIN (T0, first and last owned entry day) — TK-847 eval.py
FWD_T0, FWD_LO = "2026-11-05", "2026-11-25"
LINE, SUB, PER, PNAME = (os.environ.get(k) or d for k, d in (("TK_LINE", "f190"), ("TK_SUB", "trades-base"), ("TK_PER", "BASE"), ("TK_PNAME", "База (бот)")))
LEV, STOP = os.environ.get("TK_LEV", ""), os.environ.get("TK_STOP", "")
KIND_RU = {"stop": "стоп", "trail": "трейл", "rt": "возврат за уровень", "tx": "по времени", "forced": "открыта на конец суток"}


def ms(day):
    return int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def day_src(agg, sym, day):
    base = os.path.join(agg, sym, f"{sym}-aggTrades-{day}")
    if os.path.exists(base + ".zip"):
        return f"unzip -p '{base}.zip'"
    return f"cat '{base}.csv'" if os.path.exists(base + ".csv") else None


def tree_day(agg, sym, day):
    """aggTrades of a day from a window tree: zip (empty / zero-filled → None) or the live .csv; (t ms, px e8)."""
    base = os.path.join(agg, sym, f"{sym}-aggTrades-{day}")
    try:
        if os.path.exists(base + ".zip") and os.path.getsize(base + ".zip") > 0:
            with zipfile.ZipFile(base + ".zip") as zf:
                raw = zf.read(zf.namelist()[0])
        elif os.path.exists(base + ".csv"):
            raw = open(base + ".csv", "rb").read()
        else:
            return None
    except (zipfile.BadZipFile, OSError, IndexError):
        return None
    t, p = [], []
    for ln in raw.decode().splitlines():
        v = ln.split(",")
        if len(v) > 5 and v[5].isdigit():
            t.append(int(v[5]))
            p.append(round(float(v[1]) * E8))
    return (np.array(t, np.int64), np.array(p, np.int64)) if t else None


def path_ext(agg, sym, ods, a, b):
    """(max, min, last) of the position's gross P&L (engine $) on every aggTrade a ≤ t ≤ b and every fill; 0 before the entry."""
    fills = sorted((o for o in ods if o["event"] == "fill"), key=lambda o: (int(o["ms"]), 0 if FP.is_entry(o["role"]) else 1))
    ent, rem, st = {}, {}, {"real": 0.0, "hi": 0.0, "lo": 0.0, "i": 0, "v": 0.0, "miss": 0, "n": 0}

    def mark(p):
        v = st["real"] + sum(q * (1 - p / ent[k]) for k, q in rem.items() if q > 0)
        st["v"] = v
        st["hi"], st["lo"] = max(st["hi"], v), min(st["lo"], v)

    def apply(upto, p):
        while st["i"] < len(fills) and fills[st["i"]]["ms"] <= upto:
            f = fills[st["i"]]
            st["i"] += 1
            lot, px, sz = int(f["lot"]), int(f["px_e8"]) / E8, int(f["size_u"]) / 1e6
            if FP.is_entry(f["role"]):
                ent[lot], rem[lot] = px, rem.get(lot, 0.0) + sz
            else:
                q = min(sz, rem[lot])
                st["real"] += q * (1 - px / ent[lot])
                rem[lot] -= q
            mark(px if p is None else p)
    last, npr = None, 0
    for d in range(a // 86_400_000, b // 86_400_000 + 1):      # tick store first (TK-816 tape.py); else the tree's zip / live .csv (forward and bot days); zero-filled zips = no data
        v = TP.read_day(sym, d)
        if v is None or not len(v[0]):
            v = tree_day(agg, sym, day_of(d * 86_400_000))
        if v is None:
            st["miss"] += 1
            continue
        t, px = v[0], v[1]
        m = (t >= a) & (t <= b)
        for tt, pp in zip(t[m].tolist(), (px[m] / E8).tolist()):
            last = pp
            npr += 1
            apply(tt, last)
            if ent:
                mark(last)
    st["n"] = npr
    apply(b + 10_000, None)      # the exit fills (a few ms after their trigger trade) — at their own prices
    mark_final = st["real"]
    st["hi"], st["lo"] = max(st["hi"], mark_final), min(st["lo"], mark_final)
    return st["hi"], st["lo"], mark_final, st["n"], st["miss"]


def load(run, t0, lo, hi):
    base = ms(t0)
    orders = {}
    for r in csv.DictReader(open(os.path.join(run, "short-orders.csv"))):
        orders.setdefault((r["sym"], r["sig_ms"]), []).append(r)
    setup = {}
    if os.path.exists(os.path.join(run, "short-setup.csv")):
        for r in csv.DictReader(open(os.path.join(run, "short-setup.csv"))):
            setup.setdefault((r["sym"], r["sig_ms"]), []).append(r)
    out = []
    for r in csv.DictReader(open(os.path.join(run, "short-trades.csv"))):
        ent = base + int(r["entry_ms"])
        if not (lo <= day_of(ent) <= hi):
            continue
        ods = orders[(r["sym"], r["sig_ms"])]
        srows = setup.get((r["sym"], r["sig_ms"]), [])
        lvl = next((int(o["px_e8"]) / E8 for o in ods if o["role"] == "main_pierce"), None)
        if lvl is None:
            lvl = next((abs(int(o["px_e8"])) / E8 for o in srows if o["role"] == "level" and o["reason"].startswith("traded")), None)
        fills = [dict(o, ms=base + int(o["ms"])) for o in ods if o["event"] == "fill"]
        out.append(dict(r=r, sym=r["sym"], sig=base + int(r["sig_ms"]), ent=ent, ext=base + int(r["exit_ms"]), lvl=lvl, fills=fills, ods=ods, srows=srows, base=base))
    return out


def PB(b, m0, m1):      # = tk741_pagedata.pack_bars (copy: that module imports the TK-741 window store)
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


KDIRS = ["/data/klines/binance", "/data/tk855/bot/tree/klines"]      # forward kline csv (days ≥ FWD_T0): the forward store, the bot tree
B42_MAGIC, B42_REF, B42_N = b"B42\x01", b"B42\x02", 115_200      # = breakout::data MAGIC / bars42 MAGIC_REF / N_MIN (80 days from the window's T0)
WCACHE = {w: (ms(t0), f"/data/p42-tk621/{w}/cache") for w, t0, _, _ in WIN}      # TK-899 (В-258): the windows' minute caches are the kept form of historical klines
PRE_D, PRE_MAX_D, POST_D = 3, 14, 1      # chart minutes: from min(entry − 3 d, oldest setup point − 1 d), not earlier than entry − 14 d, to exit + 1 d
_B42: dict = {}


def b42(w, sym):
    """Columns o, h, l, c (×1e8), qv (×1e5) of the coin's `.b42` in window w as a read-only map (5 × B42_N); None — no file."""
    k = (w, sym)
    if k not in _B42:
        f = f"{WCACHE[w][1]}/{sym}.b42"
        m = None
        if os.path.exists(f):
            with open(f, "rb") as fh:
                hd = fh.read(8)
            assert hd[:4] in (B42_MAGIC, B42_REF) and int.from_bytes(hd[4:8], "little") == B42_N, f"{f}: not a .b42 of {B42_N} minutes"
            m = np.memmap(f, dtype="<i8", mode="r", offset=8, shape=(5, B42_N)) if hd[:4] == B42_MAGIC else BARS.load(f)      # TK-899 B2: reference into the merged store
        _B42[k] = m
    return _B42[k]


def minutes(sym, a0, a1, own):
    """1m bars of the coin on [a0, a1) (ms, minute grid). Per UTC day: the trade's window cache first, then the other windows' caches (a day with
    no minute bar there = absent), then for days ≥ FWD_T0 the daily kline csv of the forward store / the bot. q — quote turnover ×1e8 (cache: ×1e5 · 1000)."""
    n = (a1 - a0) // 60000
    o, h, l, c, q = (np.zeros(n, np.int64) for _ in range(5))
    pres = np.zeros(n, bool)
    d = a0 - a0 % 86_400_000
    while d < a1:
        day = day_of(d)
        d0, d = d, d + 86_400_000
        lo, hi = max(d0, a0), min(d, a1)      # the day's part inside [a0, a1)
        k0, k1 = (lo - a0) // 60000, (hi - a0) // 60000
        hit = False
        for w in ([own] if own else []) + [w for w in WCACHE if w != own]:
            t0 = WCACHE[w][0]
            j0, j1 = (lo - t0) // 60000, (hi - t0) // 60000
            if j0 < 0 or j1 > B42_N:
                continue
            m = b42(w, sym)
            if m is None:
                continue
            dj0, dj1 = (d0 - t0) // 60000, (d0 - t0) // 60000 + 1440
            if dj1 > B42_N or not m[0, dj0:dj1].any():
                continue
            blk = np.asarray(m[:, j0:j1])
            o[k0:k1], h[k0:k1], l[k0:k1], c[k0:k1] = blk[0], blk[1], blk[2], blk[3]
            q[k0:k1], pres[k0:k1] = blk[4] * 1000, blk[0] != 0
            hit = True
            break
        if hit or day < FWD_T0:
            continue
        for kd in KDIRS:
            f = f"{kd}/{sym}/{day}.csv"
            if os.path.exists(f):
                text = open(f).read()
                break
        else:
            continue
        for ln in text.splitlines()[1:]:
            v = ln.split(",")
            k = (int(v[0]) - a0) // 60000
            if 0 <= k < n:
                o[k], h[k], l[k], c[k] = (round(float(v[j]) * E8) for j in (1, 2, 3, 4))
                q[k], pres[k] = round(float(v[7]) * E8), True
    return o, h, l, c, q, pres


def chart(x, own, now_ms):      # own — the trade's window (WIN name), "" for forward / live
    """The trade's chart file in the «Сделки» format (tk741_pagedata.build_trades): packed minutes, NATR30, signal minute, orders and setup lines."""
    so = O.pack_setup(x["srows"], 0) if x["srows"] else []
    old = None
    for r in so:      # the oldest setup point (as tk741_pagedata.setup_oldest_ms)
        k = r[0]
        v = (r[4] if k == "Z" else r[2]) if k in ("T", "G", "V", "Z") else (r[5] * 3600000 if k == "L" else None)
        if v is not None:
            old = v if old is None else min(old, v)
    want = x["ent"] - PRE_D * 86_400_000
    if old is not None:
        want = min(want, x["base"] + old - 86_400_000)
    want = max(want, x["ent"] - PRE_MAX_D * 86_400_000)
    a0 = want - want % 60000
    a1 = min(x["ext"] + POST_D * 86_400_000, now_ms)
    a1 = a1 - a1 % 60000 + 60000
    o, h, l, c, q, pres = minutes(x["sym"], a0, a1, own)
    first, last = int(np.argmax(pres)), len(pres) - 1 - int(np.argmax(pres[::-1]))
    b = (o, h, l, c, q, None, pres)
    pk, _ = PB(b, first, last)
    pk["t0"] = a0 + first * 60000
    nv = L727.natr(dict(h=h.astype(float), l=l.astype(float), c=c.astype(float), pres=pres), 30)
    known = np.concatenate([[np.nan], nv[:-1]])[first:last + 1]
    pk["nat"] = np.where(np.isfinite(known), np.rint(known * 1e5), -1).astype(np.int64).tolist()
    pk["sg"] = int((x["sig"] // 60000 * 60000 - pk["t0"]) // 60000)
    off = x["base"] - pk["t0"]
    pk["ord"] = O.pack_orders(x["ods"], off)
    pk["lv"] = O.pack_setup(x["srows"], off) if x["srows"] else []
    return pk


def main(root, D, page):
    items = []
    for w, t0, lo, hi in WIN:
        items += [dict(x, agg=f"/data/p42-tk621/{w}/aggtrades", win=w) for x in load(f"{root}/hist/{w}/{LINE}", t0, lo, hi)]
    items += [dict(x, agg=f"/data/p42-tk803/w-{D}/n2/tree/aggtrades") for x in load(f"{root}/fwd/w-{D}/{LINE}", FWD_T0, FWD_LO, D)]
    live_hi = None
    if os.path.exists(f"{root}/live/short-trades.csv"):      # live days after D: the paper bot's closed trades (same binary, line f190, T0 05.11), marked live
        nxt = (dt.date.fromisoformat(D) + dt.timedelta(days=1)).isoformat()
        lv = [dict(x, agg="/data/tk855/bot/tree/aggtrades", live=1) for x in load(f"{root}/live", FWD_T0, nxt, "2099-12-31") if x["r"]["kind"] != "forced"]
        items += lv
        live_hi = day_of(int(os.path.getmtime(f"{root}/live/short-trades.csv") * 1000))      # the bot snapshot day (UTC)
    items.sort(key=lambda x: x["ent"])
    cf = f"{root}/mpp2.json"      # v2: tick store (v1 read zero-filled window zips — TK-858)
    cache = json.load(open(cf)) if os.path.exists(cf) else {}

    def one(x):
        k = f'{x["sym"]}|{x["sig"]}|{x["ext"]}|{x["r"]["net"]}'
        if k not in cache:
            cache[k] = list(path_ext(x["agg"], x["sym"], x["fills"], x["ent"], x["ext"]))
        return k
    with ThreadPoolExecutor(6) as ex:
        keys = list(ex.map(one, items))
    json.dump(cache, open(cf + ".tmp", "w"))
    os.replace(cf + ".tmp", cf)
    cdir = f"{root}/charts"
    os.makedirs(cdir, exist_ok=True)
    now_ms = int(dt.datetime.now(dt.timezone.utc).timestamp() * 1000)
    out0 = os.path.join(page, "data", SUB)
    out = out0 + ".new"
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    trades, bad, gdev, empty = [], [], 0.0, []
    for i, (x, k) in enumerate(zip(items, keys), 1):
        r = x["r"]
        hi, lo, last, npr, miss = cache[k]
        if npr == 0 or miss:
            empty.append((i, x["sym"], npr, miss))
        cost = float(r["fees"]) + float(r["funding"])
        net = float(r["net"])
        gdev = max(gdev, abs(last - float(r["gross"])))
        xp, g, nlots = FP.exit_px([dict(o) for o in x["fills"]])
        mfe, mae = round(max(hi - cost, net), 6), round(min(lo - cost, net), 6)      # the path ends at the trade's P&L (|end − gross| ≤ 1e-6, checked: max_gross_dev); 6-digit rounding of net
        if not (mfe >= round(net, 6) >= mae) or abs(last - float(r["gross"])) > 1e-5:
            bad.append(i)
        # the trade's chart file (the «Сделки» format); closed trades with the whole post-exit day present are cached (charts/<key>.json)
        cf_ = f'{cdir}/{k.replace("|", "_")}.json'
        if os.path.exists(cf_):
            pk = json.load(open(cf_))
        else:
            pk = chart(x, x.get("win", ""), now_ms)
            if x["ext"] + POST_D * 86_400_000 < now_ms - 3 * 3_600_000 and not x.get("live"):
                json.dump(pk, open(cf_, "w"), separators=(",", ":"))
        json.dump(pk, open(f"{out}/{i}.json", "w"), separators=(",", ":"))
        fees = float(r["fees"])
        be = FP.breakeven([dict(o) for o in x["fills"]], fees)
        ep = int(r["entry_px_e8"]) / E8
        trades.append([i, PER, x["sym"], x["ent"], x["ext"], round(ep, 8), round(xp, 8), x["lvl"], r["kind"], round(net, 6), 0, [], pk["t0"], pk["n"],
                       round(ep * (1.0 - fees / 500.0), 8), round(be, 8), mfe, mae, x.get("live", 0), nlots])
    first, last_d = day_of(items[0]["ent"]), D
    v = int(os.path.getmtime(f"{root}/fwd/w-{D}/{LINE}/short-trades.csv"))
    if os.path.exists(f"{root}/live/short-trades.csv"):
        v = max(v, int(os.path.getmtime(f"{root}/live/short-trades.csv")))
    index = dict(v=v, feats=[], kinds=KIND_RU, periods={PER: PNAME}, k=0, silhouette=None, clusters=[], lo="2026-01-01", hi=D, live_hi=live_hi,
                 live_ms=int(os.path.getmtime(f"{root}/live/short-trades.csv") * 1000) if live_hi else None,
                 note=os.environ.get("TK_NOTE") or "база бота (f190: ключи R2 L-567 + nc24=190000, граф 0221, 4 мс%s), Binance; 01.01–24.11 — окна TK-847, 25.11 — окно вперёд TK-803" % (f", стоп {STOP.replace('.', ',')} %" if STOP else ""),      # TK-887: TK_NOTE — своя подпись прогона
                 cols=["i", "per", "sym", "entry_ms", "exit_ms", "entry_px", "exit_px", "lvl", "kind", "pnl", "cluster", "f", "c_t0", "c_n", "be_px", "be", "mfe", "mae", "live", "lots"], trades=trades)
    pp = json.load(open(os.path.join(page, "data", "trades", "index.json")))      # position numbers of the page (В-238) — as the other periods
    index.update({kk: pp[kk] for kk in ("margin", "pos", "scale") if kk in pp})
    if LEV:
        index["lev"] = int(LEV)      # TK-861: the page's money of this run at this leverage (trades-app setLev); the other runs keep the page's
    json.dump(index, open(out + "/index.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
    shutil.rmtree(out0 + ".old", ignore_errors=True)
    if os.path.isdir(out0):
        os.rename(out0, out0 + ".old")
    os.rename(out, out0)
    shutil.rmtree(out0 + ".old", ignore_errors=True)
    s = sum(t[9] for t in trades)
    summ = dict(empty_paths=empty, D=D, first=first, n=len(trades), sum_engine=round(s, 6), hist=sum(1 for t in trades if day_of(t[3]) < FWD_LO), fwd=sum(1 for t in trades if day_of(t[3]) >= FWD_LO and not t[18]), live=sum(t[18] for t in trades), live_hi=live_hi,
                bad_order=bad, max_gross_dev=gdev)
    json.dump(summ, open(f"{root}/base-{D}.json", "w"), indent=1)
    print("base %s…%s (live to %s): trades %d (hist %d, fwd %d, live %d), Σ %.2f $ engine (page × POS.scale), МПП≥P&L≥МПУ violations %d, max |path end − gross| %.2e" % (
        first, last_d, live_hi, len(trades), summ["hist"], summ["fwd"], summ["live"], s, len(bad), gdev))
    print("trade paths without tape prints or with a missing day: %d %s" % (len(empty), empty[:10]))
    return 0 if not bad and not empty else 3


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
