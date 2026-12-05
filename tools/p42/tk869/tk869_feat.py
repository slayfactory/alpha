#!/usr/bin/env python3
"""TK-869: price-step / activity / «holey chart» features + post-signal breakout outcome for EVERY candidate of the base (TK-867 dumps) and the 436 traded trades.

  /data/tk592/venv/bin/python tk869_feat.py        (srv; env TK869_OUT, TK869_JOBS)

Rows = unique (sym, abs signal ms) of the signals-only dumps `/data/tk867/cells/dump/<w>/c0/short-sigsx.csv` (T0 of each window + sig_ms), dumps from 2026-01-01 GMT+4 on; `traded` = the page trade whose
entry_ms is 0…2 s after the signal. All pre-signal numbers use ONLY prints before the signal (hole measures: closed 1m bars of the last 1440 / 60 minutes); outcome numbers use prints after the signal.
Step = the exchange price step in force at the signal (`/data/p42-tk751/tick-sizes.csv`, the engine's `bt` file; equals the page `tick` of the traded trades).
Holes (1m bars, N = 1440 / 60 closed minutes before the signal; tick = step):
  h_empty  share of the N minutes with no print;           h_flat  share of the traded minutes with high == low;
  h_small  share of the traded minutes with range <= 1 step;  h_any = (empty minutes + traded minutes with range <= 1 step) / N  (the composite used for the 2D tables, fixed before reading P&L)
  h_gapc   mean |close_t - close_t-1| in steps over consecutive traded minutes whose close changed;  h_gapp  the same over consecutive PRINTS with a changed price (tick store only)
  5 s bars: h5_empty / h5_flat / h5_small / h5_any - the same four measures on 5-second bars (17 280 bars per 24 h, 720 per 60 min), tick store only.
Step used for holes and outcomes = tick_gcd, the greatest common divisor of all prints of the 24 h before the signal (what the chart really shows; causal); tick_file = exchange file; they differ for some coins.
Outcome (prints at/after the signal; level L = dump level price): t_L = minutes to the first print <= L; t_thr = to the first print <= L - 1 step (through the level); t_tk = to <= L * (1 - 0.003) (first-take proxy);
  t_nat = to <= L * (1 - natr30 / 100) (1 x NATR30 below the level); t_up = to the first print >= px_sig * 1.025 (the stop side).  NaN = not within 240 minutes (or no data).
"""
import csv
import datetime as dt
import os
import sys
from multiprocessing import Pool

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.environ.get("TK869_TAPE", os.path.join(HERE, "..", "tk864")))
import tape as TP  # noqa: E402

OUT = os.environ.get("TK869_OUT", "/data/tk869/out")
REST = "/data/tk866/rest"
TICKS = "/data/p42-tk751/tick-sizes.csv"
DUMP = "/data/tk867/cells"
MIN, DAY = 60_000, 86_400_000
T0 = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25",
      "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}
START_MS = int(dt.datetime(2025, 12, 31, 20, 0, tzinfo=dt.timezone.utc).timestamp() * 1000)   # 01.01.2026 00:00 GMT+4
HOR = 240                                                                                     # minutes after the signal


def t0ms(s):
    return int(dt.datetime.strptime(s, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def load_ticks():
    d = {}
    for r in csv.DictReader(open(TICKS)):
        d.setdefault(r["symbol"], []).append((int(r["from_ms"]), int(r["tick_e8"])))
    for v in d.values():
        v.sort()
    return d


def tick_at(tk, sym, ms):
    v = tk.get(sym)
    if not v:
        return 0
    x = v[0][1]
    for f, t in v:
        if f <= ms:
            x = t
    return x


def build_candidates():
    tk = load_ticks()
    rows = []
    for w, d0 in T0.items():
        base = t0ms(d0)
        ft = pd.read_csv(f"{DUMP}/ftab_{w}.csv").set_index(["sym", "sig_ms"])
        for r in csv.DictReader(open(f"{DUMP}/dump/{w}/c0/short-sigsx.csv")):
            ms = base + int(r["sig_ms"])
            if ms < START_MS:
                continue
            try:
                nat = float(ft.loc[(r["sym"], int(r["sig_ms"])), "natr30"])
            except KeyError:
                nat = float("nan")
            rows.append({"w": w, "sym": r["sym"], "sig_ms": ms, "level_e8": int(r["level_px_e8"]), "lvl_id": r["level"], "born": r["born"], "natr30": nat, "tick_e8": tick_at(tk, r["sym"], ms)})
    df = pd.DataFrame(rows).drop_duplicates(["sym", "sig_ms"]).sort_values(["sym", "sig_ms"]).reset_index(drop=True)
    # traded flag from the page index
    ix = __import__("json").load(open("/data/pages/ml/data/trades-b25/index.json"))
    cols = ix["cols"]
    tr = [dict(zip(cols, t)) for t in ix["trades"]]
    df["traded"] = 0
    df["trade_i"] = 0
    key = {}
    for i, r in df.iterrows():
        key.setdefault(r["sym"], []).append((r["sig_ms"], i))
    miss = 0
    for t in tr:
        best = None
        for s, i in key.get(t["sym"], []):
            if 0 <= t["entry_ms"] - s <= 2000:
                best = i
        if best is None:
            miss += 1
            continue
        df.loc[best, "traded"] = 1
        df.loc[best, "trade_i"] = t["i"]
    print("candidates", len(df), "traded matched", int(df.traded.sum()), "unmatched trades", miss, flush=True)
    return df


# ------------------------------------------------------------------ bars
def bars_from_prints(t, p, q, m0, n, bin_ms=MIN):
    cnt = np.zeros(n, np.int64)
    hi = np.full(n, np.nan)
    lo = np.full(n, np.nan)
    cl = np.full(n, np.nan)
    qv = np.zeros(n)
    if len(t) == 0:
        return cnt, hi, lo, cl, qv
    mm = t // bin_ms - m0
    ok = (mm >= 0) & (mm < n)
    mm, pp, qq = mm[ok], p[ok], q[ok]
    if len(mm) == 0:
        return cnt, hi, lo, cl, qv
    st = np.flatnonzero(np.r_[True, mm[1:] != mm[:-1]])
    idx = mm[st]
    cnt[idx] = np.diff(np.r_[st, len(mm)])
    hi[idx] = np.maximum.reduceat(pp, st)
    lo[idx] = np.minimum.reduceat(pp, st)
    cl[idx] = pp[np.r_[st[1:] - 1, len(mm) - 1]]
    qv[idx] = np.add.reduceat(pp.astype(np.float64) * qq / 1e8, st)
    return cnt, hi, lo, cl, qv


def bars_from_klines(df, m0, n):
    cnt = np.zeros(n, np.int64)
    hi = np.full(n, np.nan)
    lo = np.full(n, np.nan)
    cl = np.full(n, np.nan)
    qv = np.zeros(n)
    i = (df["open_time"].to_numpy() // MIN - m0).astype(np.int64)
    ok = (i >= 0) & (i < n)
    i = i[ok]
    c = df["count"].to_numpy()[ok]
    cnt[i] = c
    hi[i] = np.rint(df["high"].to_numpy()[ok] * 1e8)
    lo[i] = np.rint(df["low"].to_numpy()[ok] * 1e8)
    cl[i] = np.rint(df["close"].to_numpy()[ok] * 1e8)
    qv[i] = df["qv"].to_numpy()[ok]
    z = cnt == 0
    hi[z] = lo[z] = cl[z] = np.nan
    return cnt, hi, lo, cl, qv


def holes(cnt, hi, lo, cl, tick):
    n = len(cnt)
    tr = cnt > 0
    nt = int(tr.sum())
    o = {"h_empty": (n - nt) / n}
    if nt == 0:
        o.update(h_flat=np.nan, h_small=np.nan, h_any=np.nan, h_gapc=np.nan)
        return o
    rng = (hi - lo)[tr]
    o["h_flat"] = float((rng == 0).mean())
    sm = rng <= tick
    o["h_small"] = float(sm.mean())
    o["h_any"] = ((n - nt) + int(sm.sum())) / n
    c = cl[tr]
    d = np.abs(np.diff(c))
    d = d[d > 0]
    o["h_gapc"] = float(d.mean() / tick) if len(d) else np.nan
    return o


def gap_prints(p, tick):
    if len(p) < 2:
        return np.nan
    d = np.abs(np.diff(p))
    d = d[d > 0]
    return float(d.mean() / tick) if len(d) else np.nan


def first_idx(mask):
    k = np.flatnonzero(mask)
    return int(k[0]) if len(k) else -1


# ------------------------------------------------------------------ one symbol
def rest_frame(sym):
    fs = [f for f in os.listdir(REST) if f.startswith(sym + "-")] if os.path.isdir(REST) else []
    if not fs:
        return None
    return pd.concat([pd.read_csv(f"{REST}/{f}") for f in fs]).drop_duplicates("open_time").sort_values("open_time")


def do_sym(args):
    sym, rows = args
    tape = TP.Tape(sym, keep=8)
    kl = None
    out = []
    for r in rows:
        sig, L, tick = r["sig_ms"], r["level_e8"], r["tick_e8"]
        o = {"sym": sym, "sig_ms": sig, "tick_file": tick}
        m_end = sig // MIN - 1
        d_lo, d_hi = (sig - 1440 * MIN) // DAY, (sig + HOR * MIN) // DAY
        avail = {d: tape.day(d) is not None for d in range(d_lo, d_hi + 1)}
        pre_days = [d for d in range(d_lo, sig // DAY + 1)]
        post_days = [d for d in range((sig) // DAY, d_hi + 1)]
        src = "tick" if all(avail[d] for d in pre_days) else None
        # young coin: days before the first available day missing, nothing after -> window starts at the first print
        a_pre = [d for d in pre_days if avail[d]]
        if src is None and a_pre and avail[sig // DAY] and all(avail[d] for d in range(a_pre[0], sig // DAY + 1)):
            src = "tick-young"
        o["src"] = src or "none"
        t = p = q = None
        if src:
            t, p, q, _ = tape.span(sig - 1440 * MIN, sig + HOR * MIN - 1)
        elif r["traded"]:
            if kl is None:
                kl = rest_frame(sym)
            if kl is not None:
                o["src"] = "rest"
        if o["src"] == "none":
            out.append(o)
            continue
        post_ok = all(avail[d] for d in post_days) if src else False
        if t is not None:
            pre = t < sig
            tp, pp_, qp = t[pre], p[pre], q[pre]
            if len(pp_):
                g = int(np.gcd.reduce(pp_))
                if g > 0:
                    tick = g
                o["tick_gcd"] = g
            n_av = 1440
            if src == "tick-young" and len(tp):
                n_av = int(min(1440, m_end - tp[0] // MIN + 1))
            o["nc24"] = int(len(tp))
            o["n60"] = int((tp >= sig - 60 * MIN).sum())
            o["qv24"] = float((pp_.astype(np.float64) * qp / 1e8).sum())
            o["px_sig"] = float(pp_[-1]) if len(pp_) else np.nan
            m0 = m_end - 1439
            cnt, hi, lo, cl, qv = bars_from_prints(tp, pp_, qp, m0, 1440)
            o["n_avail_min"] = n_av
            if tick > 0 and n_av >= 60:
                for N, nm in ((n_av, "24"), (min(60, n_av), "60")):
                    h = holes(cnt[-N:], hi[-N:], lo[-N:], cl[-N:], tick)
                    for k, v in h.items():
                        o[f"{k}_{nm}"] = v
                    pw = pp_[tp >= (m_end + 1) * MIN - N * MIN]
                    o[f"h_gapp_{nm}"] = gap_prints(pw, tick)
                    n5 = N * 12
                    m05 = (m_end + 1) * MIN // 5000 - n5
                    c5, h5, l5, _, _ = bars_from_prints(tp, pp_, qp, m05, n5, 5000)
                    h = holes(c5, h5, l5, np.full(n5, np.nan), tick)
                    for k in ("h_empty", "h_flat", "h_small", "h_any"):
                        o[k.replace("h_", "h5_") + f"_{nm}"] = h[k]
            # outcome
            if post_ok and len(pp_):
                post = t >= sig
                tt, ppost = t[post], p[post]
                if len(ppost):
                    mins = (tt - sig) / MIN
                    pxs = pp_[-1]
                    for nm, thr in (("L", L), ("thr", L - tick), ("tk", L * (1 - 0.003)),
                                    ("nat", L * (1 - r["natr30"] / 100) if np.isfinite(r["natr30"]) else -1)):
                        k = first_idx(ppost <= thr)
                        o[f"t_{nm}"] = float(mins[k]) if k >= 0 else np.nan
                    k = first_idx(ppost >= pxs * 1.025)
                    o["t_up"] = float(mins[k]) if k >= 0 else np.nan
                    o["min_post60"] = float(ppost[mins <= 60].min()) if (mins <= 60).any() else np.nan
                    o["out_ok"] = 1
        elif o["src"] == "rest":
            m0 = m_end - 1439
            cnt, hi, lo, cl, qv = bars_from_klines(kl, m0, 1440)
            allp = np.concatenate([x[np.isfinite(x)] for x in (hi, lo, cl)]).astype(np.int64)
            if len(allp):
                g = int(np.gcd.reduce(allp))
                if g > 0:
                    tick = g
                o["tick_gcd"] = g
            o["nc24"] = int(cnt.sum())
            o["n60"] = int(cnt[-60:].sum())
            o["qv24"] = float(qv.sum())
            o["n_avail_min"] = 1440
            if tick > 0:
                for N, nm in ((1440, "24"), (60, "60")):
                    h = holes(cnt[-N:], hi[-N:], lo[-N:], cl[-N:], tick)
                    for k, v in h.items():
                        o[f"{k}_{nm}"] = v
            # outcome from 1m lows of the minutes AFTER the signal minute
            ms0 = sig // MIN + 1
            cnt2, hi2, lo2, cl2, qv2 = bars_from_klines(kl, ms0, HOR)
            lo2 = np.where(cnt2 > 0, lo2, np.inf)
            hi2 = np.where(cnt2 > 0, hi2, -np.inf)
            for nm, thr in (("L", L), ("thr", L - tick), ("tk", L * (1 - 0.003)), ("nat", L * (1 - r["natr30"] / 100) if np.isfinite(r["natr30"]) else -1)):
                k = first_idx(lo2 <= thr)
                o[f"t_{nm}"] = float(k + 1) if k >= 0 else np.nan
            o["out_ok"] = 1
        out.append(o)
    return out


def main():
    os.makedirs(OUT, exist_ok=True)
    df = build_candidates()
    df.to_csv(f"{OUT}/cands.csv", index=False)
    jobs = [(s, g.to_dict("records")) for s, g in df.groupby("sym")]
    jobs.sort(key=lambda j: -len(j[1]))
    res = []
    with Pool(int(os.environ.get("TK869_JOBS", "5"))) as pool:
        for k, r in enumerate(pool.imap_unordered(do_sym, jobs, chunksize=1)):
            res += r
            if k % 50 == 0:
                print("sym", k, "/", len(jobs), flush=True)
    f = pd.DataFrame(res)
    m = df.merge(f, on=["sym", "sig_ms"], how="left")
    m.to_csv(f"{OUT}/features_all.csv", index=False)
    print("done", len(m), "rows; src:", m["src"].value_counts(dropna=False).to_dict(), flush=True)


if __name__ == "__main__":
    main()
