#!/usr/bin/env python3
"""TK-1000 (copy of tk999/page_build.py): «Сделки» + «Эквити» of the :8090 page for 01.08.2025 – 10.12.2026 of one engine cell at POSITION = DEPOSIT (lev 1, В-274) — the 15 stored windows of the TK-999 batch
+ the extended forward window `fwd` (Binance archive, T0 05.11.2026, owned entry days 25.11 – 10.12, built by tk794_n2_prep.sh, run by tk1000/run.sh); trades open at the end of the data («forced») are not counted.

  /data/tk592/venv/bin/python page_build.py <run root /data/tk1000/p/run> <cell> <tag> "<line name>" "<note>" [--lev 1] [--dry]       (srv only; numpy + numba + pyarrow)
    → /data/pages/ml/data/runs/<tag>/trades/{index.json, <i>.json}   (the «прогон» format of the page: #trades/<tag>, the same files as data/trades-k0n, built by tk856_build's functions)
    → /data/pages/ml/data/equity/runs/<tag>.json + an entry appended to runs.json (NOT first: the tab keeps opening on its default line)

The trade set is exactly the report's: `ev_tape.load_cell` rows of the cell with the first-come flag (position = deposit, TK-983) and entry day ≤ 10.12.2026; n and Σ are asserted against it.
Per trade: orders / setup levels of the engine run (`--keep-orders` files), МПП / МПУ (tick store of the window's year; 2025 windows /data/tk904/w/ticks, the others /data/p42-tk599/tick-store, a day missing
in one root is looked up in the other, then the window's aggTrades tree), minute chart (the window's `.b42` caches). Money = engine net (500 $ nominal); the page scales it by `lev` (1: position = the deposit, no leverage, В-274; the other lines of the equity page keep their lev 5 and say so in their names).
Functions of tools/p42/tk856/tk856_build.py are imported (flat code dir /data/tk891/code on srv), not copied.
"""
from __future__ import annotations

import csv
import datetime as dt
import inspect
import json
import os
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.environ.get("TK999_CODE", "/data/tk891/code"))
sys.path.insert(1, "/data/tk985/code-s1b-a3")
import numpy as np  # noqa: E402
import tk856_build as B  # noqa: E402
import ev_tape as T  # noqa: E402
import fill_px as FP  # noqa: E402

E8 = 1e8
LAST_DAY = "2026-12-10"
WINSH = "/data/tk1000/code/windows1000.sh"
T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", LAST_DAY)      # the extended forward window; the stored `fwd` of the bot tree is not used
T.FWD_FORCED_AFTER = "2026-11-24"      # ev_tape drops `forced` rows of `fwd` entered after this day: a position still open at the end of the data has no outcome
PAGE = os.environ.get("PAGE", "/data/pages/ml")
WORK = os.environ.get("TK1000_WORK", "/data/tk1000/page")
ST25, ST26 = "/data/tk904/w/ticks", "/data/p42-tk599/tick-store"
# a run page filters its rows by the period list of the page's default tab (App.tsx `perOf(S.per)[2]`, TR_SHOW = ['c5n'] since TK-892): the rows carry that tab's id, else the table is empty
PER = "C5N"
KIND_RU = dict(B.KIND_RU, sb="выход застрявшей (60 с, занятая монета)")


def window_maps() -> dict:
    """window -> (T0, cache dir, aggTrades tree) from the batch's own windows.sh."""
    sh = '. %s; for w in %s; do echo "$w ${P42_WT0[$w]} ${P42_CACHE[$w]} ${P42_TRADES[$w]}"; done' % (WINSH, " ".join(T.WINDOWS))
    out = subprocess.run(["bash", "-c", sh], capture_output=True, text=True, check=True).stdout.split("\n")
    return {v[0]: tuple(v[1:]) for v in (ln.split() for ln in out) if len(v) == 4}


def patch_tape() -> None:
    """tape.read_day reads the module-global STORE; a version with the root as an argument + the lookup order of ev_tape (the year's root first, the other one when the day is missing)."""
    TP = B.TP
    src = inspect.getsource(TP.read_day).replace("def read_day(sym, d):", "def read_day_s(sym, d, STORE):")
    exec(src, TP.__dict__)
    jan = (dt.date(2025, 12, 12) - TP.EPOCH).days

    def rd(sym, d):
        a, b = (ST25, ST26) if d < jan else (ST26, ST25)
        v = TP.read_day_s(sym, d, a)
        return v if v is not None else TP.read_day_s(sym, d, b)
    TP.read_day = rd


def items_of(root: str, cell: str, maps: dict) -> list:
    rows = T.load_cell(root, cell)
    keep = {(r["w"], r["sym"], r["level"], r["sig"]) for r in rows if r["fc"] and r["day"] <= LAST_DAY}
    want_n, want_sum = len(keep), sum(r["pnl"] for r in rows if r["fc"] and r["day"] <= LAST_DAY)
    items = []
    for w, (t0, lo, hi) in T.WINDOWS.items():
        p = f"{root}/{w}/{cell}"
        if not os.path.exists(f"{p}/short-trades.csv"):
            continue
        base = B.ms(t0)
        orders, setup = {}, {}
        for r in csv.DictReader(open(f"{p}/short-orders.csv", encoding="utf-8")):
            orders.setdefault((r["sym"], r["level"], r["sig_ms"]), []).append(r)
        for r in csv.DictReader(open(f"{p}/short-setup.csv", encoding="utf-8")):
            setup.setdefault((r["sym"], r["level"], r["sig_ms"]), []).append(r)
        first = {}      # (sym, level id) -> (level price, setup rows) of the first signal of the level: a re-entry is a copy of it and carries no setup rows of its own
        for r in csv.DictReader(open(f"{p}/short-trades.csv", encoding="utf-8")):
            k3 = (r["sym"], r["level"], r["sig_ms"])
            ods, srows = orders[k3], setup.get(k3, [])
            lvl = next((int(o["px_e8"]) / E8 for o in ods if o["role"] == "main_pierce"), None)
            if lvl is None:
                lvl = next((abs(int(o["px_e8"])) / E8 for o in srows if o["role"] == "level" and o["reason"].startswith("traded")), None)
            if lvl is not None:
                first.setdefault((r["sym"], r["level"]), (lvl, srows))
            key = (w, r["sym"], int(r["level"]), base + int(r["sig_ms"]))
            if key not in keep:
                continue
            if lvl is None and (r["sym"], r["level"]) in first:
                lvl, srows = first[(r["sym"], r["level"])][0], first[(r["sym"], r["level"])][1]
            fills = [dict(o, ms=base + int(o["ms"])) for o in ods if o["event"] == "fill"]
            items.append(dict(r=r, sym=r["sym"], sig=base + int(r["sig_ms"]), ent=base + int(r["entry_ms"]), ext=base + int(r["exit_ms"]), lvl=lvl, fills=fills, ods=ods, srows=srows,
                              base=base, agg=maps[w][2], win=w))
    items.sort(key=lambda x: (x["ent"], x["sym"]))
    got = sum(float(x["r"]["net"]) * 5 for x in items)
    assert len(items) == want_n and abs(got - want_sum) < 1e-6, ("trade set != the report's rows", len(items), want_n, got, want_sum)
    return items


def build(root: str, cell: str, tag: str, name: str, note: str, lev: int, dry: bool) -> int:
    assert lev == 1, "position = deposit (В-274)"
    maps = window_maps()
    B.WCACHE = {w: (B.ms(t0), maps[w][1]) for w, (t0, _, _) in T.WINDOWS.items()}
    patch_tape()
    items = items_of(root, cell, maps)
    os.makedirs(WORK, exist_ok=True)
    cf = f"{WORK}/mpp.json"
    cache = json.load(open(cf)) if os.path.exists(cf) else {}

    def key(x):
        return f'{x["sym"]}|{x["sig"]}|{x["ext"]}|{x["r"]["net"]}'

    def one(x):
        k = key(x)
        if k not in cache:
            cache[k] = list(B.path_ext(x["agg"], x["sym"], x["fills"], x["ent"], x["ext"]))
        return k
    with ThreadPoolExecutor(6) as ex:
        keys = list(ex.map(one, items))
    json.dump(cache, open(cf + ".tmp", "w"))
    os.replace(cf + ".tmp", cf)
    print(f"{tag}: {len(items)} trades, paths done", flush=True)
    cdir = f"{WORK}/charts"
    os.makedirs(cdir, exist_ok=True)
    now_ms = int(dt.datetime.now(dt.timezone.utc).timestamp() * 1000)
    out0 = f"{PAGE}/data/runs/{tag}/trades"
    out = out0 + ".new"
    if dry:
        out = f"{WORK}/dry-{tag}"
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    trades, bad, empty, nolvl, gdev, ndev = [], [], [], 0, 0.0, 0.0
    for i, (x, k) in enumerate(zip(items, keys), 1):
        r = x["r"]
        hi, lo, last, npr, miss = cache[k]
        if npr == 0 or miss:
            empty.append((i, x["sym"], npr, miss))
        cost = float(r["fees"]) - float(r["funding"])      # engine CSV: net = gross − fees + funding (funding is signed, negative = paid): costs = gross − net
        net = float(r["net"])
        gdev = max(gdev, abs(last - float(r["gross"])))
        xp, g, nlots = FP.exit_px([dict(o) for o in x["fills"]])
        mfe, mae = round(max(hi - cost, net), 6), round(min(lo - cost, net), 6)
        if not (mfe >= round(net, 6) >= mae) or abs(last - float(r["gross"])) > 1e-5:
            bad.append(i)
        cf_ = f'{cdir}/{k.replace("|", "_")}.json'
        if os.path.exists(cf_):
            pk = json.load(open(cf_))
        else:
            pk = B.chart(x, x["win"], now_ms)
            json.dump(pk, open(cf_, "w"), separators=(",", ":"))
        json.dump(pk, open(f"{out}/{i}.json", "w"), separators=(",", ":"))
        fees = cost      # the page takes the trade's costs from the break-even (be = entry × (1 − costs / stake)) and checks Σ fills − costs = P&L: costs = fees − funding (signed), else a trade with funding shows a fills sum off its P&L
        ndev = max(ndev, abs(g - cost - net))
        be = FP.breakeven([dict(o) for o in x["fills"]], fees)
        ep = int(r["entry_px_e8"]) / E8
        lvl = x["lvl"]
        nolvl += lvl is None
        trades.append([i, PER, x["sym"], x["ent"], x["ext"], round(ep, 8), round(xp, 8), lvl, r["kind"], round(net, 6), 0, [], pk["t0"], pk["n"],
                       round(ep * (1.0 - fees / 500.0), 8), round(be, 8), mfe, mae, 0, nlots])
    pp = json.load(open(f"{PAGE}/data/trades/index.json"))
    v = int(dt.datetime.now(dt.timezone.utc).timestamp())
    index = dict(v=v, feats=[], kinds=KIND_RU, periods={PER: name}, k=0, silhouette=None, clusters=[], lo="2025-08-01", hi=LAST_DAY, live_hi=None, live_ms=None, note=note,
                 cols=["i", "per", "sym", "entry_ms", "exit_ms", "entry_px", "exit_px", "lvl", "kind", "pnl", "cluster", "f", "c_t0", "c_n", "be_px", "be", "mfe", "mae", "live", "lots"], trades=trades)
    index.update({kk: pp[kk] for kk in ("margin", "pos", "scale") if kk in pp})
    index["lev"] = lev
    json.dump(index, open(out + "/index.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
    s = sum(t[9] for t in trades)
    print(f"{tag}: trades {len(trades)}, Σ engine {s:.4f} $ (× lev {lev} = {s * lev:.2f}), МПП≥P&L≥МПУ violations {len(bad)}, empty paths {len(empty)} {empty[:6]}, no level {nolvl}, max |path end − gross| {gdev:.2e}, max |Σ fills − costs − net| {ndev:.2e}")
    assert ndev <= 1e-5, ("Σ fills − fees − funding != net", ndev)
    if dry:
        return 0 if not bad else 3
    os.makedirs(os.path.dirname(out0), exist_ok=True)
    shutil.rmtree(out0 + ".old", ignore_errors=True)
    if os.path.isdir(out0):
        os.rename(out0, out0 + ".old")
    os.rename(out, out0)
    shutil.rmtree(out0 + ".old", ignore_errors=True)
    equity(items, tag, name, lev)
    return 0 if not bad else 3


def equity(items: list, tag: str, name: str, lev: int) -> None:
    """data/equity/runs/<tag>.json in the format of tk887_eq.py (t = exit ms ascending, d = UTC entry day from lo, v = engine $ after fees, s = stop flag) + `lev`; appended to runs.json."""
    lo, hi = "2025-08-01", max(B.day_of(x["ext"]) for x in items)
    hi = max(hi, LAST_DAY)
    start = B.ms(lo)
    days = (dt.date.fromisoformat(hi) - dt.date.fromisoformat(lo)).days + 1
    rows = []
    for x in items:
        di = (x["ent"] - start) // 86_400_000
        assert 0 <= di < days, ("trade outside the window", x["sym"], x["ent"])
        rows.append((x["ext"], x["ent"], int(di), round(float(x["r"]["net"]), 6), int(x["r"]["kind"] == "stop")))
    rows.sort()
    out = dict(tag=tag, lo=lo, hi=hi, start_ms=start, days=days, lev=lev, n=len(rows), sum=round(sum(r[3] for r in rows), 6),
               t=[r[0] for r in rows], d=[r[2] for r in rows], v=[r[3] for r in rows], s=[r[4] for r in rows])
    root = f"{PAGE}/data/equity"
    os.makedirs(f"{root}/runs", exist_ok=True)

    def put(path, data):
        open(path + ".tmp", "w", encoding="utf-8").write(data)
        os.replace(path + ".tmp", path)
    p = f"{root}/runs/{tag}.json"
    put(p, json.dumps(out, ensure_ascii=False, separators=(",", ":"), allow_nan=False))
    lp = f"{root}/runs.json"
    lst = json.load(open(lp, encoding="utf-8")) if os.path.exists(lp) else []
    ent = dict(tag=tag, name=name, v=int(os.path.getmtime(p) * 1000))
    ix = [i for i, e in enumerate(lst) if e["tag"] == tag]
    if ix:
        lst[ix[0]] = ent
    else:
        lst.append(ent)
    put(lp, json.dumps(lst, ensure_ascii=False, separators=(",", ":")))
    print("equity %s: %d trades, Σ engine %+.6f $ × lev %d = %+.2f $, window %s–%s (%d days)" % (tag, out["n"], out["sum"], lev, out["sum"] * lev, lo, hi, days))


if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    lev = int(sys.argv[sys.argv.index("--lev") + 1]) if "--lev" in sys.argv else 1
    if "--lev" in sys.argv:
        a.remove(str(lev))
    sys.exit(build(a[0], a[1], a[2], a[3], a[4], lev, "--dry" in sys.argv))
