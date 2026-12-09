#!/usr/bin/env python3
"""TK-956 step 3: the trade-outcome table (one row per trade, signal-time causal features) of the P-42 engine cells c0z (TK-957) and c5n (TK-903 / TK-904).

  python3 outcome_rows.py <out.csv> [--only w1,w2,...] [--no-check]        (srv, venv python with numpy / numba / pyarrow / pandas)

Builds a table only: no model, no P&L comparison.

Trades (as tools/p42/tk906/causes.py join()): ent = T0 ms of the window + entry_ms, owned entry days lo..hi (UTC), pnl = engine net × 5 (500 $ margin, lev 5), simple P&L.
  c0z  /data/tk957/run/<w>/c0z      windows m01..m06 wa wb wc n1 (2026) and y08..y12 (2025; В-266); short only
  c5n  2026 /data/tk903/gate/hist/<w>/c5n, 2025 /data/tk904/run/hist/<w>/c5n      (the K5N base of the prereg; NOTE: for m01 m03 m04 m05 TK-947 / TK-957 rebuilt the universe,
       their own c5n differs from this one — see the log line «c5n of the rebuilt windows»)
label: stop if kind == stop; minus if not stop and pnl <= 0; win if pnl > 0.

Features (causal; the key is (sym, sig_ms relative to T0), abs = T0 ms + sig_ms, s = sig_ms // 60000, e = s - 1 = the last closed minute):
  n60 nc24 qv60 qv24 l685_n   the TK-878 ftab tables (tools/p42/tk878/ftab_h3.py): prints with abs - 24 h <= t < abs; n = count, qv = sum price × qty; l685_n = n60 / (nc24 / 24).
                              Source 1 = the ftab table the TK-906 join used (2025 /data/tk904/run, 2026 /data/tk903/run for m06 / wa, else /data/tk878/batch);
                              source 2 = the same formulas on the tape (tick store of the window, else the aggTrades zip of the window tree), for the keys the tables do not cover.
                              Every table row is also recomputed from the tape (cross-check, mismatches are logged); the table value is written where there is one.
  natr30 coin240              tools/p42/tk867/ftab.py features() on the window minute bars (table value where there is one, else computed; cross-checked)
  m3                          tools/p42/tk881/ftab_ctx.py feats() (3-day move %)
  age_d btc24 btc_hot hour4   as causes.py join() (functions imported from causes.py; the window cache of BTCUSDT)
  dist_bps                    1e4 × (level px / close[e] - 1), level px = short-setup.csv role == level px_e8 of the cell's run, close[e] = the forward-filled 1m close of the last closed minute
                              (causal: replaces the entry-based dist of causes.py)
Provenance columns (appended): src_tape = ftab | tape | none, src_bars = ftab | bars | none, src_m3 = ctx | bars | none, nocoin = 1 if the coin has no bar file (any cache).
"""
import collections
import csv
import datetime as dt
import math
import os
import sys
import time

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
P42 = os.path.normpath(os.path.join(HERE, ".."))
for d in ("tk906", "tk881", "tk867", "tk864", "tk863"):
    sys.path.insert(0, os.path.join(P42, d))
sys.path.insert(0, P42)
import causes as K  # noqa: E402  (TK-906: window table, join helpers)
import dissect as D  # noqa: E402  (TK-863: Bars, natr)
import ftab as F867  # noqa: E402  (TK-867: natr30, coin240)
import ftab_ctx as F881  # noqa: E402  (TK-881: m3)
import tape as TP  # noqa: E402  (TK-864: tick store reader)

DAY, HOUR = 86_400_000, 3_600_000
WINS = [(w, t0, lo, hi) for w, t0, lo, hi in K.W25 + K.W26 if w != "fwd" and t0 >= "2025-06-28"]  # В-266 (amendment 09.12): y01–y07 out
YEAR = {w: "2025" for w, *_ in K.W25}
YEAR.update({w: "2026" for w, *_ in K.W26})
REBUILT = ["m01", "m02", "m03", "m04", "m05", "m06"]  # TK-947: new universe, /data/tk947/w/<w>/{cache,aggtrades}, ticks /data/tk947/w/ticks
OLD_TICKS = "/data/p42-tk599/tick-store"
FEAT_T = ["n60", "nc24", "qv60", "qv24", "l685_n"]
COLS = (["year", "w", "cell", "side", "sym", "sig_abs", "ent", "ext", "day", "kind", "pnl", "label"] + FEAT_T + ["natr30", "coin240", "m3", "age_d", "btc24", "btc_hot", "hour4", "dist_bps"]
        + ["src_tape", "src_bars", "src_m3", "nocoin"])


def cache_of(w):
    if YEAR[w] == "2025":
        return f"/data/tk904/w/{w}/cache"
    return f"/data/tk947/w/{w}/cache" if w in REBUILT else K.C26[w]


def caches_of(w):
    """primary first; an old cache as the fallback for a coin of the old universe that the rebuilt window does not hold."""
    c = [cache_of(w)]
    if w in REBUILT and K.C26[w] != c[0]:
        c.append(K.C26[w])
    return c


def trees_of(w):
    if YEAR[w] == "2025":
        return [f"/data/tk904/w/{w}/aggtrades"]
    if w in REBUILT:
        return [f"/data/tk947/w/{w}/aggtrades", f"/data/p42-tk621/{w}/aggtrades" if w != "m06" else "/data/p42-tk686/wj/aggtrades"]
    return {"wa": ["/data/tk897/fix-wa/aggtrades"], "wb": ["/data/tk897/fix-wb/aggtrades"], "wc": ["/data/tk897/fix-wc/aggtrades"], "n1": ["/data/tk897/fix-n1/aggtrades"]}[w]


def stores_of(w):
    if YEAR[w] == "2025":
        return ["/data/tk904/w/ticks"]
    if w in REBUILT:
        return ["/data/tk947/w/ticks", OLD_TICKS]
    return [OLD_TICKS]


CAND = os.environ.get("TK956_CAND")  # amendment 4: every K0z candidate (the c0z p=1000 run of run_cand.sh), short, warm-up days kept


def cell_dirs(w):
    """(cell, side, dir): c0z short (TK-957), c0z long (the TK-956 mirror batch, if run), c5n short."""
    if CAND:
        return [("cand", "short", f"{CAND}/{w}/c0z")]
    return [("c0z", "short", f"/data/tk957/run/{w}/c0z"), ("c0z", "long", f"/data/tk956/long/run/{w}/c0z"),
            ("c5n", "short", f"/data/tk904/run/hist/{w}/c5n" if YEAR[w] == "2025" else f"/data/tk903/gate/hist/{w}/c5n")]


def table_dir(w):
    if YEAR[w] == "2025":
        return "/data/tk904/run"
    return "/data/tk903/run" if w in ("m06", "wa") else "/data/tk878/batch"


def num(x):
    try:
        v = float(x)
        return v if math.isfinite(v) else float("nan")
    except (TypeError, ValueError):
        return float("nan")


def fmt(v):
    return "" if not (isinstance(v, (int, float, np.floating)) and math.isfinite(v)) else (str(int(v)) if float(v).is_integer() and abs(v) < 1e15 else f"{v:.10g}")


# ----------------------------------------------------------------------------------------------- the tape
def _read_zip(root, sym, d):
    import zipfile

    import pandas as pd
    date = TP.day_date(d)
    zp = f"{root}/{sym}/{sym}-aggTrades-{date}.zip"
    if not os.path.exists(zp):
        return None
    try:
        with zipfile.ZipFile(zp) as zf, zf.open(f"{sym}-aggTrades-{date}.csv") as fh:
            df = pd.read_csv(fh, usecols=["price", "quantity", "transact_time", "is_buyer_maker"], dtype={"price": np.float64, "quantity": np.float64, "transact_time": np.int64})
    except (OSError, zipfile.BadZipFile, KeyError):
        return None
    t = df["transact_time"].to_numpy()
    p = np.rint(df["price"].to_numpy() * 1e8).astype(np.int64)
    q = df["quantity"].to_numpy()
    col = df["is_buyer_maker"]
    bm = col.to_numpy() if col.dtype == bool else col.astype(str).str.lower().eq("true").to_numpy()
    if len(t) > 1 and np.any(np.diff(t) < 0):
        o = np.argsort(t, kind="stable")
        t, p, q, bm = t[o], p[o], q[o], bm[o]
    return t, p, q, bm


class Src:
    """the tape of the current window: stores (primary first, then the fallback stores), then the aggTrades zips of the window trees; the day source is counted."""
    stores, trees = [], []
    hits = collections.Counter()
    orig = TP.read_day

    @classmethod
    def read(cls, sym, d):  # replaces tape.read_day (Tape.day calls it by its global name)
        for i, st in enumerate(cls.stores):
            TP.STORE = st
            v = cls.orig(sym, d)
            if v is not None:
                cls.hits["store" if i == 0 else "store2"] += 1
                return v
        for root in cls.trees:
            v = _read_zip(root, sym, d)
            if v is not None:
                cls.hits["zip"] += 1
                return v
        cls.hits["none"] += 1
        return None


TP.read_day = Src.read
TP.read_day_zip = lambda sym, d: None


def tape_feats(tape, sig):
    """ftab_h.feats(): prints in [sig - 24 h, sig) -> n60 nc24 qv60 qv24 l685_n, or None if there is no print."""
    t, p, q, _ = tape.span(sig - DAY, sig - 1)
    if len(t) == 0:
        return None
    notional = p.astype(np.float64) * q / 1e8
    k = int(np.searchsorted(t, sig - HOUR, "left"))
    n24, n60 = float(len(t)), float(len(t) - k)
    return {"n60": n60, "nc24": n24, "qv60": float(notional[k:].sum()), "qv24": float(notional.sum()), "l685_n": n60 / (n24 / 24)}


# ----------------------------------------------------------------------------------------------- trades
def load_trades(w, t0, lo, hi):
    base = K.ms(t0)
    out = []
    for cell, side, d in cell_dirs(w):
        p = f"{d}/{side}-trades.csv"
        if not os.path.exists(p):
            print(f"MISSING {p}", flush=True)
            continue
        lvl = {(r["sym"], int(r["sig_ms"])): int(r["px_e8"]) for r in csv.DictReader(open(f"{d}/{side}-setup.csv")) if r["role"] == "level"}
        for r in csv.DictReader(open(p)):
            ent = base + int(r["entry_ms"])
            day = K.day_of(ent)
            if not (lo <= day <= hi) and cell != "cand":
                continue
            pnl = float(r["net"]) * 5
            out.append(dict(year=YEAR[w], w=w, cell=cell, side=side, sym=r["sym"], sig_ms=int(r["sig_ms"]), sig_abs=base + int(r["sig_ms"]), ent=ent, ext=base + int(r["exit_ms"]), day=day,
                            kind=r["kind"], pnl=pnl, label="stop" if r["kind"] == "stop" else ("minus" if pnl <= 0 else "win"), lvl=lvl.get((r["sym"], int(r["sig_ms"])))))
    return out


def close(a, b):
    return (math.isnan(a) and math.isnan(b)) or abs(a - b) <= 1e-9 * max(abs(a), abs(b)) + 1e-12


def main(out_path, only=None, check=True):
    t_start = time.time()
    on = K.ages()
    rows = []
    stat = collections.Counter()
    mism = collections.Counter()
    for w, t0, lo, hi in WINS:
        if only and w not in only:
            continue
        base = K.ms(t0)
        trades = load_trades(w, t0, lo, hi)
        td = table_dir(w)
        ft = {(r["sym"], int(r["sig_ms"])): r for r in csv.DictReader(open(f"{td}/ftab_{w}.csv"))}
        cp = f"{td}/ctx_{w}.csv" if os.path.exists(f"{td}/ctx_{w}.csv") else f"/data/tk881/ctx/ctx_{w}.csv"
        ctx = {(r["sym"], int(r["sig_ms"])): r for r in csv.DictReader(open(cp))}
        Src.stores, Src.trees = stores_of(w), trees_of(w)
        TP.STORE = Src.stores[0]
        cs = caches_of(w)
        btc, bq = K.btc_close(cs[0])
        bf = F867.closes(f"{cs[0]}/BTCUSDT.b42")
        keys = sorted({(r["sym"], r["sig_ms"]) for r in trades})
        feat = {}
        tape = None
        for sym, sg in keys:
            if tape is None or tape.sym != sym:
                tape = TP.Tape(sym, keep=4)
                path = next((f"{c}/{sym}.b42" for c in cs if os.path.exists(f"{c}/{sym}.b42")), None)
                b = cf = None
                if path:
                    try:
                        b = D.Bars.get(path)
                        cf = F867.closes(path)
                    except Exception as ex:  # noqa: BLE001
                        print(f"BARS ERROR {path}: {ex!r}", flush=True)
                        b = cf = None
            sig = base + sg
            s = sg // 60000
            e = s - 1
            f = {c: float("nan") for c in FEAT_T + ["natr30", "coin240", "m3", "close_e"]}
            f["nocoin"] = 0 if b is not None else 1
            # ---- tape features (computed for every key; the table value, if any, is written)
            tf = tape_feats(tape, sig)
            row = ft.get((sym, sg))
            tab = {c: num(row[c]) for c in FEAT_T} if row is not None else None
            if tab is not None and not all(math.isfinite(v) for v in tab.values()):
                tab = None  # the table row has an empty n60 (no print in 24 h) -> not a source
            if tab is not None:
                f.update(tab)
                f["src_tape"] = "ftab"
                if tf is not None:
                    for c in FEAT_T:
                        if not close(tab[c], tf[c]):
                            mism[("tape", w if w in REBUILT else YEAR[w], c)] += 1
                    stat["tape_cmp"] += 1
                else:
                    stat["tape_none_but_table"] += 1
                    mism[("tape", "table has value, tape has none", w)] += 1
            elif tf is not None:
                f.update(tf)
                f["src_tape"] = "tape"
            else:
                f["src_tape"] = "none"
            # ---- bar features
            if b is not None:
                bfe = F867.features(b, cf, bf, s)
                m3c = F881.feats(b, cf, s)["m3"]
                ce = float(cf[e]) if 0 <= e < len(cf) and math.isfinite(cf[e]) else float("nan")
                f["close_e"] = ce
                for c in ("natr30", "coin240"):
                    tv = num(row[c]) if row is not None else float("nan")
                    if row is not None and math.isfinite(tv):
                        stat["bars_cmp"] += 1
                        if not close(tv, bfe[c]):
                            mism[("bars", w if w in REBUILT else YEAR[w], c)] += 1
                        f[c], f["src_bars"] = tv, "ftab"
                    else:
                        f[c], f["src_bars"] = bfe[c], ("bars" if math.isfinite(bfe[c]) else "none")
                cx = ctx.get((sym, sg))
                tv = num(cx["m3"]) if cx is not None else float("nan")
                if cx is not None and math.isfinite(tv):
                    stat["bars_cmp"] += 1
                    if not close(tv, m3c):
                        mism[("bars", w if w in REBUILT else YEAR[w], "m3")] += 1
                    f["m3"], f["src_m3"] = tv, "ctx"
                else:
                    f["m3"], f["src_m3"] = m3c, ("bars" if math.isfinite(m3c) else "none")
            else:
                f["src_bars"] = f["src_m3"] = "none"
            feat[(sym, sg)] = f
        print(f"{w}: {len(trades)} trades, {len(keys)} keys, tape days {dict(Src.hits)}, {time.time() - t_start:.0f} s", flush=True)
        Src.hits.clear()
        for r in trades:
            f = feat[(r["sym"], r["sig_ms"])]
            sig, s = r["sig_abs"], r["sig_ms"] // 60000
            e = s - 1
            b24 = 100 * (btc[e] / btc[e - 1440] - 1) if 1440 <= e < len(btc) else float("nan")
            bh = (bq[e + 1] - bq[e - 59]) / ((bq[e + 1] - bq[e - 1439]) / 24) if 1440 <= e < len(btc) and bq[e + 1] > bq[e - 1439] else float("nan")
            od = on.get(r["sym"]) or "2024-12-01"
            age = (dt.date.fromisoformat(K.day_of(sig)) - dt.date.fromisoformat(od)).days
            ce = f["close_e"]
            dist = 1e4 * (r["lvl"] / 1e8 / ce - 1) if r["lvl"] and math.isfinite(ce) and ce > 0 else float("nan")
            o = {c: r[c] for c in ("year", "w", "cell", "side", "sym", "sig_abs", "ent", "ext", "day", "kind", "label")}
            o.update(pnl=fmt(r["pnl"]), **{c: fmt(f[c]) for c in FEAT_T + ["natr30", "coin240", "m3"]}, age_d=age, btc24=fmt(b24), btc_hot=fmt(bh),
                     hour4=((sig // 3_600_000) + 4) % 24, dist_bps=fmt(dist), src_tape=f["src_tape"], src_bars=f.get("src_bars", "none"), src_m3=f.get("src_m3", "none"), nocoin=f["nocoin"])
            rows.append(o)
    with open(out_path, "w", newline="") as fo:
        wr = csv.DictWriter(fo, COLS)
        wr.writeheader()
        wr.writerows(rows)
    print(f"{len(rows)} rows -> {out_path} in {time.time() - t_start:.0f} s")
    print("== comparisons done", dict(stat))
    report(rows, mism)
    if check and not only:
        check_vs_causes(rows)


def report(rows, mism):
    print("\n== rows per cell x year")
    cnt = collections.Counter((r["cell"], r["year"]) for r in rows)
    for k in sorted(cnt):
        print(k, cnt[k])
    print("== kinds", dict(collections.Counter((r["cell"], r["kind"]) for r in rows)))
    print("== labels", dict(collections.Counter((r["cell"], r["label"]) for r in rows)))
    print("== coverage (% non-empty) per cell x year")
    for k in sorted(cnt):
        xs = [r for r in rows if (r["cell"], r["year"]) == k]
        print(k, len(xs), {c: round(100 * sum(1 for r in xs if str(r[c]) != "") / len(xs), 1) for c in FEAT_T + ["natr30", "coin240", "m3", "age_d", "btc24", "btc_hot", "hour4", "dist_bps"]})
    print("== provenance (cell, year, src_tape/src_bars/src_m3)")
    for k in sorted(cnt):
        xs = [r for r in rows if (r["cell"], r["year"]) == k]
        print(k, dict(collections.Counter(r["src_tape"] for r in xs)), dict(collections.Counter(r["src_bars"] for r in xs)), dict(collections.Counter(r["src_m3"] for r in xs)), "nocoin", sum(r["nocoin"] for r in xs))
    print("== table vs recomputed mismatches (kind, window group, feature): count", dict(mism) or "none")
    z = {(r["w"], r["sym"], r["sig_abs"]) for r in rows if r["cell"] == "c0z"}
    c5 = [r for r in rows if r["cell"] == "c5n"]
    out = collections.Counter(r["w"] for r in c5 if (r["w"], r["sym"], r["sig_abs"]) not in z)
    print(f"== c5n trades whose (w, sym, sig_abs) is not a c0z trade: {sum(out.values())} of {len(c5)}", dict(out))
    for cell in ("c0z", "c5n"):
        k = collections.Counter((r["w"], r["sym"], r["sig_abs"]) for r in rows if r["cell"] == cell)
        print(f"== {cell}: duplicate (w, sym, sig_abs) trades {sum(v - 1 for v in k.values() if v > 1)}")
    print("== per window rows c0z / c5n:", {w: (sum(1 for r in rows if r["w"] == w and r["cell"] == "c0z"), sum(1 for r in rows if r["w"] == w and r["cell"] == "c5n")) for w, *_ in WINS})


def check_vs_causes(rows):
    """c5n must reproduce causes.py join() (TK-906 /data/tk906/trades.csv): per-year counts, then the set of (w, sym, sig_abs, ent, day) and the shared features."""
    p = "/data/tk906/trades.csv"
    if not os.path.exists(p):
        print("== no /data/tk906/trades.csv")
        return
    ref = [r for r in csv.DictReader(open(p)) if r["cell"] == "c5n"]
    mine = [r for r in rows if r["cell"] == "c5n"]
    for y in ("2025", "2026"):
        a, b = [r for r in ref if r["year"] == y and r["w"] != "fwd"], [r for r in mine if r["year"] == y]
        print(f"== c5n {y}: causes.py {len(a)} (fwd excluded; with fwd {sum(1 for r in ref if r['year'] == y)}) vs mine {len(b)}")
    ka = {(r["w"], r["sym"], int(r["sig_abs"]), int(r["ent"]), r["day"]) for r in ref if r["w"] != "fwd"}
    kb = {(r["w"], r["sym"], int(r["sig_abs"]), int(r["ent"]), r["day"]) for r in mine}
    print(f"== c5n (w, sym, sig_abs, ent, day) sets: common {len(ka & kb)}, only causes {len(ka - kb)}, only mine {len(kb - ka)}")
    bw = collections.Counter(k[0] for k in ka - kb)
    cw = collections.Counter(k[0] for k in kb - ka)
    print("   only causes per window", dict(bw), "| only mine per window", dict(cw))
    ra = {(r["w"], r["sym"], int(r["sig_abs"]), int(r["ent"])): r for r in ref}
    d = collections.Counter()
    n = 0
    for r in mine:
        x = ra.get((r["w"], r["sym"], r["sig_abs"], r["ent"]))
        if x is None:
            continue
        n += 1
        for c in ("pnl", "n60", "nc24", "l685_n", "qv60", "qv24", "natr30", "coin240", "m3", "age_d", "btc24", "btc_hot", "hour4"):
            a_, b_ = num(x[c]), num(r[c])
            if not close(a_, b_) and abs(a_ - b_) > 1e-6 * max(1.0, abs(a_)):
                d[(c, "rebuilt" if r["w"] in REBUILT else r["year"])] += 1
    print(f"== c5n shared trades {n}, feature differences vs causes.py (feature, group): count", dict(d) or "none")


if __name__ == "__main__":
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--only", default="", help="comma-separated windows (test run)")
    ap.add_argument("--no-check", action="store_true")
    ap.add_argument("--no-long", action="store_true", help="allow building without the finished long mirror run")
    a = ap.parse_args()
    # amendment 09.12: the step-3 rows need the long mirror; refuse while /data/tk956/long has not finished (guards the old tk956-pipe tail)
    if not a.no_long and not (os.path.exists("/data/tk956/long/run.log") and "run done" in open("/data/tk956/long/run.log").read()):
        sys.exit("long mirror not finished (/data/tk956/long/run.log has no «run done»)")
    main(a.out, a.only.split(",") if a.only else None, check=not a.no_check)
