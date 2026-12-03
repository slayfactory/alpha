"""TK-849 phase 1, step 2: activity triggers on the tape for every approach of the price to a level the base could trade (descriptive, no verdict).

Runs on srv (numpy / pandas / numba; the tape reader is the proven tick-store reader /data/p42-tk816/code/tape.py). Input: engine signal dumps of
engine.sh (`eng/<w>/z100/short-sigsx.csv` = every valid minute with the price within 1.0 % above the level before touching it; `eng/<w>/b03/...` = the base's own
phase-1 signals, e = 0.3 %, color on) and the base rerun with orders (`/data/p42-coinwin/ord/<w>/base/`, trades byte-equal to TK-847 x4_t190_p3).

Episode = one level (sym, level) from its first z100 signal until the first print strictly below the level price (break), the end of the level, or 24 h.
Eligible print for a trigger: minute is a z100 signal minute (every base filter incl. nc24 holds at that minute), price above the level, no print at or below
the level earlier in the same minute (the engine's own rule), price within Z % above the level. Pace = prints in the last W s / (W * 24 h average per second),
the 24 h average is the count of prints in the 24 h before the episode start. One trigger per episode and rule = the first eligible print with pace >= K.
K = 0 is the touch-only rule (the first eligible print within Z, no activity condition).
Usage: ep.py <out dir> [window ...]
"""
import os
import sys
import datetime as dt

import numba
import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk816/code")
sys.path.insert(0, "/data/p42-tk822/code")
from tape import Tape  # noqa: E402
import lib822 as L  # noqa: E402

ENG = "/data/p42-tk849/eng"
ORD = "/data/p42-coinwin/ord"
DAY, MIN_MS = 86_400_000, 60_000
HORIZON_MS = DAY  # an episode is followed for at most 24 h from its first signal
PAD_MS = 11_000  # tape before the first signal (the longest window is 10 s)
LAT_MS = 4  # engine latency (В-162)
WS = (3, 5, 10)
KS = (0, 2, 3, 5, 8)
ZS = (1.0, 0.6, 0.3)
CHECK = []  # (name, n) sanity counters


@numba.njit(cache=True)
def scan(ts, ps, lv, valid, t_start):
    """-> (elig bool[n], brk index or -1): eligible prints before the first print strictly below the level."""
    n = len(ts)
    elig = np.zeros(n, np.bool_)
    cur = np.int64(-1)
    touched = False
    for i in range(n):
        if ts[i] < t_start:
            continue
        if ps[i] < lv[i]:
            return elig, i
        m = ts[i] // 60000
        if m != cur:
            cur = m
            touched = False
        if ps[i] <= lv[i]:
            touched = True
        elig[i] = (not touched) and valid[i] and ps[i] > lv[i]
    return elig, -1


def load_episodes(w):
    z = pd.read_csv(f"{ENG}/{w}/z100/short-sigsx.csv")
    b = pd.read_csv(f"{ENG}/{w}/b03/short-sigsx.csv")
    base = L.t0_ms(w)
    z["ams"] = z.sig_ms + base
    b["ams"] = b.sig_ms + base
    tr = pd.read_csv(f"{ORD}/{w}/base/short-trades.csv")
    st = pd.read_csv(f"{ORD}/{w}/base/short-setup.csv")
    lv = st[st.role == "level"][["sym", "level", "sig_ms", "px_e8"]].rename(columns={"px_e8": "lp"})
    tr = tr.merge(lv, on=["sym", "level", "sig_ms"], how="left")
    tr["ent"] = tr.entry_ms + base
    tr["ext"] = tr.exit_ms + base
    tr["sig_abs"] = tr.sig_ms + base
    tr["entry_date"] = pd.to_datetime(tr.ent, unit="ms").dt.date
    lo, hi = dt.date.fromisoformat(L.WIN[w][1]), dt.date.fromisoformat(L.WIN[w][2])
    tr["owned"] = (tr.entry_date >= lo) & (tr.entry_date <= hi)
    eps = []
    trk = {(r.sym, r.level): r for r in tr.itertuples()}
    bg = {k: g for k, g in b.groupby(["sym", "level"])}
    for (sym, level), g in z.groupby(["sym", "level"]):
        g = g.sort_values("ams")
        start = int(g.ams.iloc[0])
        d0 = dt.datetime.fromtimestamp(start / 1000, dt.timezone.utc).date()
        t = trk.get((sym, level))
        own_start = lo <= d0 <= hi
        if not own_start and not (t is not None and t.owned):
            continue
        end_min = int(g.end.iloc[-1])
        end_ms = base + end_min * MIN_MS if end_min < 2**31 else 2**62
        eps.append(dict(win=w, sym=sym, level=int(level), start=start, sig=g.ams.to_numpy(np.int64), lp=g.level_px_e8.to_numpy(np.int64),
                        dist=g.dist_e8.to_numpy(np.int64), end_ms=end_ms, own_start=own_start,
                        b03_first=int(bg[(sym, level)].ams.min()) if (sym, level) in bg else -1, trade=t, base_ms=base))
    return eps


def entry_px(ts, ps, bm, nxt, j):
    """Old-model entry (entry.rs `old_entry`): the first print of the entry side (short: seller aggressor, bm true) with time >= trigger + lat."""
    k = int(np.searchsorted(ts, ts[j] + LAT_MS, "left"))
    if k >= len(ts):
        return -1, -1
    q = nxt[k]
    if q >= len(ts):
        return -1, -1
    return int(q), int(ps[q])


def run_episode(ep, tp):
    start = ep["start"]
    t = ep["trade"]
    a = start - PAD_MS
    b = min(ep["end_ms"] + 2 * MIN_MS, start + HORIZON_MS)
    if t is not None and t.owned:
        b = max(b, int(t.ext) + 1000)
    ts, ps, _, bm = tp.span(a - DAY, b)
    if len(ts) == 0:
        return None, []
    n24 = int(np.searchsorted(ts, start, "left") - np.searchsorted(ts, start - DAY, "left"))
    k0 = int(np.searchsorted(ts, a, "left"))
    ts, ps, bm = ts[k0:], ps[k0:], bm[k0:]
    # n24 needs the tape before the pad: counted above on the longer span
    n = len(ts)
    if n < 2:
        return None, []
    rate = n24 / 86400.0
    mi = ts // MIN_MS
    valid = np.isin(mi, np.unique(ep["sig"] // MIN_MS))
    li = np.clip(np.searchsorted(ep["sig"], ts, "right") - 1, 0, len(ep["sig"]) - 1)
    lv = ep["lp"][li]
    elig, brk = scan(ts, ps, lv, valid, start)
    capped = brk < 0 and b >= start + HORIZON_MS
    # end of the followed path: break, else min(level end, tape end)
    if brk >= 0:
        end_i = brk
    else:
        end_i = int(np.searchsorted(ts, ep["end_ms"], "right")) if ep["end_ms"] < 2**61 else n
        end_i = min(end_i, n)
    nxt = np.where(bm, np.arange(n), n)
    nxt = np.minimum.accumulate(nxt[::-1])[::-1]
    dist = ps / lv - 1.0
    ep_row = dict(win=ep["win"], sym=ep["sym"], level=ep["level"], start=start, n_sigmin=int(len(np.unique(ep["sig"] // MIN_MS))), n24=n24, rate=rate,
                  brk_ms=int(ts[brk]) if brk >= 0 else -1, end_ms=int(min(ep["end_ms"], 2**61)), tape_end=int(ts[-1]), capped=bool(capped), own_start=ep["own_start"],
                  b03_first=ep["b03_first"], lvl_px=int(ep["lp"][0]), min_dist_bp=float(dist[elig].min() * 1e4) if elig.any() else np.nan)
    if t is not None:
        ep_row.update(has_trade=True, sig_abs=int(t.sig_abs), ent=int(t.ent), ext=int(t.ext), owned=bool(t.owned), kind=t.kind, net=float(t.net), entry_px=int(t.entry_px_e8),
                      tr_lp=int(t.lp))
        # crossing exactly as TK-847 cross.py: first print strictly below the setup level price at or after the entry, within the trade
        m = np.flatnonzero((ts >= t.ent) & (ts <= t.ext) & (ps < t.lp))
        ep_row["tr_brk_ms"] = int(ts[m[0]]) if len(m) else -1
    else:
        ep_row["has_trade"] = False
    rows = []

    def row(rule, W, K, Z, j):
        r = dict(win=ep["win"], sym=ep["sym"], level=ep["level"], rule=rule, W=W, K=K, Z=Z)
        if j is None:
            r.update(fired=False)
            return r
        e, pe = entry_px(ts, ps, bm, nxt, j)
        r.update(fired=True, trig_ms=int(ts[j]), trig_px=int(ps[j]), dist_bp=float(dist[j] * 1e4), ent_ms=int(ts[e]) if e >= 0 else -1, ent_px=pe)
        ref_px = pe if pe > 0 else int(ps[j])
        lo = e if e >= 0 else j
        seg = ps[lo:end_i] if end_i > lo else ps[lo:lo + 1]
        r["adv_bp"] = float(max(0.0, (seg.max() / ref_px - 1) * 1e4))
        c300 = int(np.searchsorted(ts, ts[j] + 300_000, "right"))
        seg3 = ps[lo:min(end_i, c300)] if min(end_i, c300) > lo else ps[lo:lo + 1]
        r["adv300_bp"] = float(max(0.0, (seg3.max() / ref_px - 1) * 1e4))
        if t is not None and t.owned:
            # adverse move over the base trade's own life: entry (rule) -> min(break / level end, base exit)
            # not cut at the level end (the base stop can fire after it); cut at the break (crossed trades are never stopped in the base)
            hi_i = min(brk if brk >= 0 else n, int(np.searchsorted(ts, t.ext, "right")))
            seg4 = ps[lo:hi_i] if hi_i > lo else ps[lo:lo + 1]
            r["adv_tr_bp"] = float(max(0.0, (seg4.max() / ref_px - 1) * 1e4))
            r["adv_tr_max"] = int(seg4.max())
        r["brk_ms"] = int(ts[brk]) if brk >= 0 else -1
        r["gap_s"] = (ts[brk] - ts[j]) / 1000.0 if brk >= 0 else np.nan
        r["end_kind"] = "break" if brk >= 0 else ("cap" if capped else "level_end")
        return r

    # reference rows: the base's touch (the base trade's own signal, else the first b03 signal of the level)
    ref = ep["trade"].sig_abs if (t is not None) else ep["b03_first"]
    if ref is not None and ref > 0:
        # several prints share one ms: the engine's signal is the first print of that ms that fits the zone (first_signal), not simply the first of the ms
        j = int(np.searchsorted(ts, ref, "left"))
        j2 = int(np.searchsorted(ts, ref, "right"))
        fit = np.flatnonzero((ps[j:j2] > lv[j:j2]) & (dist[j:j2] <= 0.003))
        j = j + int(fit[0]) if len(fit) else j
        rows.append(row("ref_touch03", 0, 0, 0.3, j if j < n else None))
    else:
        rows.append(row("ref_touch03", 0, 0, 0.3, None))
    for Z in ZS:
        m = elig & (dist <= Z / 100.0)
        j = int(np.argmax(m)) if m.any() else None
        rows.append(row(f"touch_Z{Z}", 0, 0, Z, j))
    for W in WS:
        lo_i = np.searchsorted(ts, ts - W * 1000, "right")
        pace = (np.arange(n) - lo_i + 1) / (W * rate) if rate > 0 else np.zeros(n)
        for Z in ZS:
            mz = elig & (dist <= Z / 100.0)
            for K in KS:
                if K == 0:
                    continue
                m = mz & (pace >= K)
                j = int(np.argmax(m)) if m.any() else None
                rows.append(row(f"act_W{W}_K{K}_Z{Z}", W, K, Z, j))
    return ep_row, rows


def do_window(args):
    w, out = args
    eps = load_episodes(w)
    eps.sort(key=lambda e: (e["sym"], e["start"]))
    tp, cur = None, None
    E, R = [], []
    for ep in eps:
        if ep["sym"] != cur:
            tp, cur = Tape(ep["sym"], keep=4), ep["sym"]
        er, rr = run_episode(ep, tp)
        if er is None:
            continue
        E.append(er)
        R.extend(rr)
    pd.DataFrame(E).to_csv(f"{out}/ep_{w}.csv", index=False)
    pd.DataFrame(R).to_csv(f"{out}/trig_{w}.csv", index=False)
    return w, len(eps), len(E), len(R)


if __name__ == "__main__":
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    wins = sys.argv[2:] or list(L.WIN)
    from multiprocessing import Pool
    with Pool(4) as p:
        for r in p.imap_unordered(do_window, [(w, out) for w in wins]):
            print(*r, flush=True)
