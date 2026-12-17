#!/usr/bin/env python3
"""TK-1125 Bybit tape pass (seen data, descriptive replicate, NOT a trial, no engine): the wick_sample.py limit-at-the-wick pass on the SAME coin-days on two tapes — Binance (tick store) and Bybit (public trade CSV).

Fill logic = wick_sample.py unchanged (centre = EMA of the 100-ms last price, half-life 30 s; d = 1.4826 x rolling median |last - centre| over 300 s, floored at 2 bps and one tick; quote lag 0; level = centre -/+ k d on the tick;
virtual fill = first print STRICTLY through the level while the previous print was not). NO stop. The exit is a limit at the centre frozen at the fill, ARMED at fill + L ms and filled by the first print at >= L ms through the centre
(L = 0: the first reading of the card, = the nostop line; L = 2 / 4: the owner's latency), else the print after 600 s. Fees (model) maker 1.4 / taker 3.5 bps a side (Bybit VIP 3, В-269) on both tapes, return = 2 maker, time-out = maker + taker.
Reading rule per cell (L x k x side), by code, fixed before the run (card section «Bybit tape pass»): holds = fills Bybit / Binance in [0.5, 2] AND return share within 0.10 AND net per fill of one sign with the 90 % coin-day bootstrap intervals overlapping;
partly = two of the three; differs = fewer.

  NORPI=1 in front of `run` drops the Bybit prints flagged RPI (a robustness cut; out dir out-norpi).
  srv: nice -n 19 /data/tk592/venv/bin/python bybit_pass.py fetch <coindays.json> <root>      (download + parse, parallel, write cap 5 GB)
       nice -n 19 /data/tk592/venv/bin/python bybit_pass.py run <coindays.json> <root> <out dir>   (scan both tapes + report)
       ... agg <coindays.json> <root> <out dir>   (report only)
"""
import concurrent.futures as cf
import datetime as dt
import gzip
import hashlib
import json
import math
import os
import shutil
import sys
import time
import urllib.request

import numba
import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ev_tape import DAY_MS, read_day_file   # noqa: E402

TICKS = "/data/p42-tk599/tick-store"
STORED = "/data/tk1125/out-nostop"          # the earlier Binance no-stop events, for the reconciliation
URL = "https://public.bybit.com/trading/{s}/{s}{d}.csv.gz"
KS = (4.0, 8.0, 16.0)
ARMS = (0, 2, 4)
BIN, HL, MADW, RNGW = 100, 300, 3000, 36000
MK, TK = float(os.environ.get("FEE_MK", "1.4")), float(os.environ.get("FEE_TK", "3.5"))
WRITE_CAP = 5e9
MIN_FREE = 10e9
NCOL = 13   # 0 side 1 k 2 arm 3 ti 4 PL 5 d bps 6 rng60 % 7 cls (1 return, 3 time-out) 8 exit_p 9 exit_dt 10 farthest 11 first through-centre dt at any time 12 centre; then 13 coin-day, 14 venue (0 Binance, 1 Bybit)


@numba.njit(cache=True)
def scan(t, p, c, d, rng, t0, tick, side, k, arm, out):
    n = t.shape[0]
    nb = c.shape[0]
    ne = 0
    i = 1
    while i < n and ne < out.shape[0]:
        q = (t[i] - t0) // 100 - 1
        if q < 0 or q >= nb:
            i += 1
            continue
        cq = c[q]
        dq = d[q]
        if not (cq == cq and dq == dq):
            i += 1
            continue
        if side > 0:
            PL = math.floor((cq - k * dq) / tick + 1e-9) * tick
            hit = p[i] < PL - 0.5 * tick and p[i - 1] > PL - 0.5 * tick
        else:
            PL = math.ceil((cq + k * dq) / tick - 1e-9) * tick
            hit = p[i] > PL + 0.5 * tick and p[i - 1] < PL + 0.5 * tick
        if not hit or PL <= 0.0:
            i += 1
            continue
        ti = t[i]
        target = cq
        ext = p[i]
        cls = 0
        exit_p = np.nan
        exit_dt = 0
        ret0 = np.nan
        j = i + 1
        while j < n:
            tj = t[j]
            pj = p[j]
            dtj = tj - ti
            thr = side * (pj - target) > 0.5 * tick
            if thr and ret0 != ret0:
                ret0 = dtj
            if thr and dtj >= arm:
                cls = 1
                exit_p = target
                exit_dt = dtj
                break
            if dtj > 600000:
                cls = 3
                exit_p = pj
                exit_dt = dtj
                break
            if side * (pj - ext) < 0:
                ext = pj
            j += 1
        if cls != 0:
            o = out[ne]
            o[0] = side
            o[1] = k
            o[2] = arm
            o[3] = ti
            o[4] = PL
            o[5] = dq / PL * 1e4
            o[6] = rng[q]
            o[7] = cls
            o[8] = exit_p
            o[9] = exit_dt
            o[10] = ext
            o[11] = ret0
            o[12] = target
            ne += 1
        i = j + 1
    return ne


def prep(t, pe8, day):
    """Identical to wick_sample.process lines up to the centre / d / range: returns (p, tick, t0, c, dev, rng, last) or None."""
    u = np.unique(pe8)
    if len(u) < 3:
        return None
    tick = float(np.gcd.reduce(np.diff(u))) / 1e8
    p = pe8.astype(np.float64) / 1e8
    t0 = day * DAY_MS
    nb = DAY_MS // BIN
    b = (t - t0) // BIN
    li = np.searchsorted(b, np.arange(nb), side="right") - 1
    last = np.where(li >= 0, p[np.maximum(li, 0)], np.nan)
    s = pd.Series(last)
    c = s.ewm(halflife=HL, adjust=False, ignore_na=True).mean()
    dev = (s - c).abs().rolling(MADW, min_periods=MADW).median().to_numpy() * 1.4826
    dev = np.maximum(dev, np.maximum(2e-4 * last, tick))
    rng = ((s.rolling(RNGW, min_periods=6000).max() / s.rolling(RNGW, min_periods=6000).min() - 1) * 100).to_numpy()
    return p, tick, t0, c.to_numpy(), dev, rng, last


def scan_day(t, pe8, day, buf):
    pr = prep(t, pe8, day)
    if pr is None:
        return None
    p, tick, t0, c, dev, rng, last = pr
    parts = []
    for arm in ARMS:
        for k in KS:
            for side in (1, -1):
                ne = scan(t, p, c, dev, rng, t0, tick, side, k, arm, buf)
                if ne:
                    parts.append(buf[:ne].copy())
    return (np.concatenate(parts) if parts else np.empty((0, NCOL))), tick, float(np.nanmedian(last))


# ---------------------------------------------------------------- fetch

def tape_path(root, sym, date):
    return f"{root}/tape/{sym}-{date}.npz"


def parse_csv(gz_path):
    df = pd.read_csv(gz_path, usecols=["timestamp", "side", "price", "foreignNotional", "RPI"],
                     dtype={"timestamp": "float64", "side": "category", "price": "float64", "foreignNotional": "float64", "RPI": "int8"})
    x = np.round(df["timestamp"].to_numpy() * 1e4).astype(np.int64)      # 0.1 ms, exact integer
    t = x // 10                                                          # ms
    tbuy = (df["side"] == "Buy").to_numpy()
    mono = bool(np.all(np.diff(x) >= 0))
    o = np.argsort(x, kind="stable") if not mono else slice(None)
    return dict(t=t[o], pe8=np.round(df["price"].to_numpy()[o] * 1e8).astype(np.int64), nv=df["foreignNotional"].to_numpy()[o],
                tb=tbuy[o], rpi=df["RPI"].to_numpy()[o]), mono, len(df)


def fetch_one(cd, root):
    sym, date = cd["sym"], cd["date"]
    if date > "2026-11-13":
        return dict(sym=sym, date=date, status="refused: day after 13.11.2026")
    raw = f"{root}/raw/{sym}/{sym}{date}.csv.gz"
    os.makedirs(os.path.dirname(raw), exist_ok=True)
    os.makedirs(f"{root}/tape", exist_ok=True)
    free = shutil.disk_usage(root).free
    if free < MIN_FREE:
        return dict(sym=sym, date=date, status=f"stopped: free {free / 1e9:.1f} GB < {MIN_FREE / 1e9:.0f} GB")
    tmp = raw + ".part"
    h = hashlib.sha256()
    t1 = time.time()
    with urllib.request.urlopen(URL.format(s=sym, d=date), timeout=60) as r, open(tmp, "wb") as f:
        while True:
            b = r.read(1 << 20)
            if not b:
                break
            h.update(b)
            f.write(b)
    os.replace(tmp, raw)
    size = os.path.getsize(raw)
    t2 = time.time()
    arr, mono, nrows = parse_csv(raw)
    np.savez(tape_path(root, sym, date), **arr)
    return dict(sym=sym, date=date, status="ok", gz_bytes=size, sha256=h.hexdigest(), rows=nrows, monotonic=mono, rpi_rows=int(arr["rpi"].sum()),
                t_first_ms=int(arr["t"][0]), t_last_ms=int(arr["t"][-1]), dl_s=round(t2 - t1, 1), parse_s=round(time.time() - t2, 1),
                npz_bytes=os.path.getsize(tape_path(root, sym, date)))


def fetch(cds, root):
    os.makedirs(root, exist_ok=True)
    log, written = [], 0.0
    with cf.ThreadPoolExecutor(4) as ex:
        futs = []
        for cd in cds:
            futs.append(ex.submit(fetch_one, cd, root))
        for f in futs:
            r = f.result()
            written += r.get("gz_bytes", 0) + r.get("npz_bytes", 0)
            log.append(r)
            print(json.dumps({k: v for k, v in r.items() if k != "sha256"}), flush=True)
            if written > WRITE_CAP:
                for g in futs:
                    g.cancel()
                print("write cap reached, stopping", flush=True)
                break
    json.dump(dict(files=log, written_bytes=written), open(f"{root}/fetch-manifest.json", "w"), indent=1)


# ---------------------------------------------------------------- run

def run(cds, root, out):
    os.makedirs(out, exist_ok=True)
    buf = np.empty((20000, NCOL))
    evs, meta, drops = [], [], []
    t_start = time.time()
    log = open(os.path.join(out, "run.log"), "w")
    for n, cd in enumerate(cds):
        sym, date = cd["sym"], cd["date"]
        day = (dt.date.fromisoformat(date) - dt.date(1970, 1, 1)).days
        bn = read_day_file(f"{TICKS}/{sym}/{sym}-{date}.tk", day)
        z = np.load(tape_path(root, sym, date)) if os.path.exists(tape_path(root, sym, date)) else None
        if bn is None or z is None:
            drops.append(dict(sym=sym, date=date, why="missing tape: binance %s, bybit %s" % (bn is not None, z is not None)))
            continue
        res = []
        keep = (z["rpi"] == 0) if os.environ.get("NORPI") == "1" else np.ones(len(z["t"]), bool)    # NORPI=1: Bybit prints flagged RPI (retail price improvement) dropped
        for v, (t, pe8) in enumerate(((bn[0], bn[1]), (z["t"][keep], z["pe8"][keep]))):
            r = scan_day(t, pe8, day, buf) if len(t) >= 5000 else None
            res.append(r)
        if res[0] is None or res[1] is None:
            drops.append(dict(sym=sym, date=date, why="too few prints or < 3 price levels: binance %d, bybit %d" % (len(bn[0]), len(z["t"]))))
            continue
        ratio = res[1][2] / res[0][2]
        m = dict(sym=sym, date=date, grp=cd["grp"], prints=[int(len(bn[0])), int(len(z["t"]))], tick=[res[0][1], res[1][1]], med_price=[res[0][2], res[1][2]], price_ratio=ratio,
                 bybit_rpi_share=float(z["rpi"].mean()) if len(z["rpi"]) else 0.0)
        if abs(ratio - 1) > 0.05:
            m["dropped"] = "median price ratio %.3f outside 1 +/- 5 %%" % ratio
            drops.append(dict(sym=sym, date=date, why=m["dropped"]))
        meta.append(m)
        idx = len(meta) - 1
        if "dropped" not in m:
            for v in (0, 1):
                ev = res[v][0]
                evs.append(np.hstack([ev, np.full((len(ev), 1), idx, np.float64), np.full((len(ev), 1), v, np.float64)]))
        log.write(f"{n} {sym} {date} binance prints {len(bn[0])} events {len(res[0][0])} | bybit prints {len(z['t'])} events {len(res[1][0])} | ratio {ratio:.3f} | {time.time() - t_start:.0f} s\n")
        log.flush()
    E = np.concatenate(evs) if evs else np.empty((0, NCOL + 2))
    np.savez_compressed(os.path.join(out, "events.npz"), E=E)
    json.dump(dict(meta=meta, drops=drops, wall=round(time.time() - t_start, 1), planned=len(cds)), open(os.path.join(out, "meta.json"), "w"), indent=1)
    agg(cds, root, out)


# ---------------------------------------------------------------- report

def netof(E):
    side, PL, cls, exit_p = E[:, 0], E[:, 4], E[:, 7], E[:, 8]
    gross = side * (exit_p - PL) / PL * 1e4
    return gross, gross - np.where(cls == 1, 2 * MK, MK + TK)


def boot(net, cdid, rs):
    """90 % interval of sum(net) / n over coin-days (resampled with replacement)."""
    ids = np.unique(cdid)
    if len(ids) < 2:
        return (float("nan"), float("nan"))
    s = np.array([net[cdid == i].sum() for i in ids])
    n = np.array([(cdid == i).sum() for i in ids])
    v = []
    for _ in range(2000):
        pick = rs.integers(0, len(ids), len(ids))
        d = n[pick].sum()
        if d:
            v.append(s[pick].sum() / d)
    return (float(np.percentile(v, 5)), float(np.percentile(v, 95)))


def cellstats(E, rs):
    if len(E) == 0:
        return None
    gross, net = netof(E)
    cdid = E[:, 13].astype(int)
    cls = E[:, 7]
    g = pd.Series(net).groupby(cdid).sum()
    lo, hi = boot(net, cdid, rs)
    return dict(n=len(E), ret=int((cls == 1).sum()), to=int((cls == 3).sum()), rshare=float((cls == 1).mean()), gross=float(gross.mean()), net=float(net.mean()), nsum=float(net.sum()),
                pos=int((g > 0).sum()), cdays=len(g), lo=lo, hi=hi, inst2=float(((E[:, 11] <= 2)).mean()), inst4=float(((E[:, 11] <= 4)).mean()), dist=float(np.median(E[:, 5] * E[:, 1])))


def label(a, b):
    if a is None or b is None:
        return "no fills on one tape"
    ratio = b["n"] / a["n"] if a["n"] else float("inf")
    c1 = 0.5 <= ratio <= 2
    c2 = abs(a["rshare"] - b["rshare"]) <= 0.10
    c3 = (np.sign(a["net"]) == np.sign(b["net"])) and (a["lo"] <= b["hi"]) and (b["lo"] <= a["hi"])
    s = int(c1) + int(c2) + int(bool(c3))
    return {3: "holds", 2: "partly"}.get(s, "differs") + f" ({int(c1)}{int(c2)}{int(bool(c3))})"


def fmt(c):
    if c is None:
        return "0 | | | | | | |"
    return f"{c['n']} | {c['ret']} / {c['to']} | {c['rshare']:.2f} | {c['gross']:+.1f} | {c['net']:+.1f} [{c['lo']:+.0f}, {c['hi']:+.0f}] | {c['pos']} of {c['cdays']} | {c['inst2']:.2f} / {c['inst4']:.2f}"


def agg(cds, root, out):
    E = np.load(os.path.join(out, "events.npz"))["E"]
    M = json.load(open(os.path.join(out, "meta.json")))
    meta = M["meta"]
    rs = np.random.default_rng(1125)
    arm, k, side, ven = E[:, 2], E[:, 1], E[:, 0], E[:, 14]
    f = open(os.path.join(out, "report.md"), "w", encoding="utf-8")
    kept = [m for m in meta if "dropped" not in m]
    f.write(f"# TK-1125 Bybit tape pass: Binance and Bybit on the same coin-days (measured, seen data ≤ 13.11.2026, descriptive; fees maker {MK:g} / taker {TK:g} bps a side)\n\n"
            f"coin-days planned {M['planned']}, scanned {len(meta)}, kept {len(kept)}, dropped {len(M['drops'])}: {M['drops']}; events {len(E)}; wall {M['wall']} s\n\n")
    f.write("Columns per tape: fills · returns / time-outs · return share · gross bps / fill · net bps / fill [90 % coin-day bootstrap] · positive coin-days · share of fills whose first through-centre print came within 2 ms / 4 ms of the fill (any arming).\n"
            "Last column: the reading label by code (fills ratio · return share · sign + interval overlap; 1 = met).\n")
    for a_ in ARMS:
        f.write(f"\n## Exit armed at fill + {a_} ms{' (the first reading of the card: any later print through the centre)' if a_ == 0 else ''}\n\n"
                "| k · side | Binance: fills | ret / to | ret share | gross | net [90 %] | + coin-days | ≤2 / ≤4 ms | Bybit: fills | ret / to | ret share | gross | net [90 %] | + coin-days | ≤2 / ≤4 ms | label |\n|" + "---|" * 16 + "\n")
        for kk in KS:
            for sd, nm in ((0, "all"), (1, "buy under"), (-1, "sell over")):
                m = (arm == a_) & (k == kk) & ((side == sd) if sd else True)
                cb = cellstats(E[m & (ven == 0)], rs)
                cy = cellstats(E[m & (ven == 1)], rs)
                f.write(f"| k {kk:g} · {nm} | {fmt(cb)} | {fmt(cy)} | {label(cb, cy)} |\n")
    # per coin-day
    f.write("\n## Per coin-day (L = 4 ms, k = 8, both sides): prints, fills, net sum\n\n| coin-day | grp | prints Binance / Bybit | price ratio | tick Binance / Bybit | Bybit RPI share | fills B / Y (k 4) | fills B / Y (k 8) | fills B / Y (k 16) | net sum bps B / Y (k 8) |\n|" + "---|" * 10 + "\n")
    for i, m in enumerate(meta):
        if "dropped" in m:
            f.write(f"| {m['sym']} {m['date']} | {m['grp']} | {m['prints'][0]} / {m['prints'][1]} | {m['price_ratio']:.3f} | | | dropped: {m['dropped']} | | | |\n")
            continue
        cells = []
        for kk in KS:
            mm = (arm == 4) & (k == kk) & (E[:, 13] == i)
            cells.append(f"{int((mm & (ven == 0)).sum())} / {int((mm & (ven == 1)).sum())}")
        mm = (arm == 4) & (k == 8) & (E[:, 13] == i)
        s = [netof(E[mm & (ven == v)])[1].sum() if (mm & (ven == v)).any() else 0.0 for v in (0, 1)]
        f.write(f"| {m['sym']} {m['date']} | {m['grp']} | {m['prints'][0]} / {m['prints'][1]} | {m['price_ratio']:.3f} | {m['tick'][0]:g} / {m['tick'][1]:g} | {m['bybit_rpi_share']:.3f} | {cells[0]} | {cells[1]} | {cells[2]} | {s[0]:+.0f} / {s[1]:+.0f} |\n")
    # reconciliation with the stored Binance no-stop events
    st = os.path.join(STORED, "events.npz")
    f.write("\n## Reconciliation: Binance, L = 0, against the stored no-stop events of the first pass (`/data/tk1125/out-nostop`), same coin-days\n\n")
    if os.path.exists(st):
        S = np.load(st)["E"]
        SM = json.load(open(os.path.join(STORED, "meta.json")))["meta"]
        key = {(m["sym"], m["date"]): j for j, m in enumerate(SM)}
        ok = tot = 0
        bad = []
        for i, m in enumerate(meta):
            if "dropped" in m or (m["sym"], m["date"]) not in key:
                continue
            j = key[(m["sym"], m["date"])]
            for kk in KS:
                for sd in (1, -1):
                    a = E[(E[:, 2] == 0) & (E[:, 14] == 0) & (E[:, 13] == i) & (E[:, 1] == kk) & (E[:, 0] == sd)]
                    b = S[(S[:, 36] == j) & (S[:, 1] == kk) & (S[:, 0] == sd)]
                    tot += 1
                    same = len(a) == len(b) and np.allclose(a[:, 8], b[:, 8], equal_nan=True) and np.allclose(a[:, 3], b[:, 3]) and np.array_equal(a[:, 7], b[:, 7])
                    ok += int(same)
                    if not same:
                        bad.append((m["sym"], m["date"], kk, sd, len(a), len(b)))
        f.write(f"cells (coin-day × k × side) identical in fill times, exit prices and classes: {ok} of {tot}; mismatches (sym, date, k, side, mine, stored): {bad[:12]}\n")
    else:
        f.write("stored events not found\n")
    f.close()


if __name__ == "__main__":
    cmd = sys.argv[1]
    cds = json.load(open(sys.argv[2]))
    root = sys.argv[3]
    if cmd == "fetch":
        fetch(cds, root)
    elif cmd == "run":
        run(cds, root, sys.argv[4])
    elif cmd == "agg":
        agg(cds, root, sys.argv[4])
