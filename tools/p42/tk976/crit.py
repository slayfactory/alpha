#!/usr/bin/env python3
"""TK-976 critic kernel: the stop / timed exit of the funding receiver on Binance Vision aggTrades (prints WITH quantity),
for every stamp with |rate| ≥ 100 bps from 01.01.2025 — the 2025 era (not seen by the executor's search), the tick era
(replication of lat.md) and the days after it (forward).

  python3 crit.py list <table.npz> <pred.npz> <stamps.tsv>
  python3 crit.py win  <stamps.tsv> <SYM> <win_dir>          download the coin's daily zips, keep [T − 15 s, T + 125 s] per stamp
  python3 crit.py run  <stamps.tsv> <win_dir> <out.npz>
  python3 crit.py rep  <out.npz> <out.md>

Fill = walking the tape: the order arrives L ms after the trigger print and takes the quantities of the following prints of
its own aggressor side until Q $ is filled (Q = 0: the first such print, the executor's model). Entry = first own-side
aggressor print at / after T − 2 s (as stamp.py). Payment only if the exit fill is at / after T. Fee 3,5 + 3,5 bps (Bybit VIP 3).
"""
import datetime as dt
import glob
import io
import os
import subprocess
import sys
import zipfile

import numba
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

MIN = 60_000
URL = "https://data.binance.vision/data/futures/um/daily/aggTrades/{s}/{s}-aggTrades-{d}.zip"
PRE, POST = 15_000, 125_000
STOPS = np.array([15.0, 25.0, 50.0, 75.0, 100.0, 150.0])
LATS = np.array([-1, 0, 4, -4, 20, 50, 250], np.int64)    # −1 = executor (trigger print itself allowed), 0 = strictly the next print,
# −4 = 4 ms but never above the lowest opposite-aggressor print of [trigger, trigger + 4 ms] (no refill above the swept level)
QS = np.array([0.0, 1_500.0, 5_000.0, 10_000.0])
DELTAS = np.array([4, 25, 50, 100, 150, 200, 300, 500, 1_000, 16_000], np.int64)
PATH = np.array([-1, 4, 25, 50, 100, 250, 500, 1_000, 5_000], np.int64)
VOLW = np.array([0, 50, 100, 250, 500, 1_000], np.int64)
FEE = 7.0
E0 = dt.date(1970, 1, 1)


def cmd_list(tp, predp, out):
    import stamp as S
    syms, s, t, r, k, iv, _ = S.load_table(tp)
    pred = np.nan_to_num(np.load(predp)["pred"])
    pr = S.prev_rate(s, r)
    a0 = S.aday(dt.date(2025, 1, 1)) * S.D
    sel = np.nonzero((t >= a0) & ((np.abs(r) >= 100e4) | (np.abs(pred) >= 100e4) | (np.abs(pr) >= 100e4)))[0]
    with open(out, "w") as f:
        for i in sel:
            f.write(f"{syms[s[i]]}\t{int(t[i]) * MIN}\t{r[i] / 1e4:.4f}\t{pred[i] / 1e4:.4f}\t{pr[i] / 1e4:.4f}\t{k[i]}\t{iv[i]}\n")
    print("stamps", len(sel), "coins", len(set(s[sel])))


def load_stamps(p):
    rows = [x.rstrip("\n").split("\t") for x in open(p)]
    return [(a, int(b), float(c), float(d), float(e), int(f), int(g)) for a, b, c, d, e, f, g in rows]


def read_day(sym, date, tmp):
    """→ (t ms, price, qty, aggressor ±1) of one daily aggTrades zip, or None (404 / broken)."""
    import pyarrow.csv as pc
    z = f"{tmp}/{sym}-{date}.zip"
    r = subprocess.run(["curl", "-sL", "--retry", "3", "-o", z, "-w", "%{http_code}", URL.format(s=sym, d=date)], capture_output=True, text=True, timeout=900)
    try:
        if r.stdout.strip() != "200":
            return None
        with zipfile.ZipFile(z) as zf:
            b = zf.read(zf.namelist()[0])
        head = not b[:1].isdigit()
        tb = pc.read_csv(io.BytesIO(b), read_options=pc.ReadOptions(autogenerate_column_names=not head, skip_rows=0),
                         convert_options=pc.ConvertOptions(include_columns=None))
        c = tb.columns
        t = c[5].to_numpy().astype(np.int64)
        p = c[1].to_numpy().astype(np.float64)
        q = c[2].to_numpy().astype(np.float64)
        bm = c[6].to_numpy(zero_copy_only=False)
        if bm.dtype != bool:
            bm = np.array([str(x).lower() == "true" for x in bm])
        return t, p, q, np.where(bm, -1, 1).astype(np.int8)
    except Exception as e:  # noqa: BLE001
        print("ERR", sym, date, repr(e)[:200], flush=True)
        return None
    finally:
        if os.path.exists(z):
            os.remove(z)


def cmd_win(sp, sym, outd):
    st = [x for x in load_stamps(sp) if x[0] == sym]
    os.makedirs(outd, exist_ok=True)
    tmp = outd + "/tmp"
    os.makedirs(tmp, exist_ok=True)
    need = {}
    for x in st:
        T = x[1]
        for a in {(T - PRE) // 86_400_000, (T + POST - 1) // 86_400_000}:
            need.setdefault(a, []).append(T)
    parts = {x[1]: [] for x in st}
    miss = set()
    for a in sorted(need):
        v = read_day(sym, (E0 + dt.timedelta(days=int(a))).isoformat(), tmp)
        if v is None:
            miss.update(need[a])
            continue
        t, p, q, sd = v
        for T in need[a]:
            i, j = np.searchsorted(t, T - PRE, "left"), np.searchsorted(t, T + POST, "left")
            parts[T].append((t[i:j], p[i:j], q[i:j], sd[i:j]))
    Ts = sorted(parts)
    off, tt, pp, qq, ss, ok = [0], [], [], [], [], []
    for T in Ts:
        good = T not in miss and parts[T]
        ok.append(bool(good))
        if good:
            for k, dst in enumerate((tt, pp, qq, ss)):
                dst.append(np.concatenate([x[k] for x in parts[T]]))
        off.append(off[-1] + (sum(len(x[0]) for x in parts[T]) if good else 0))
    cat = lambda v, ty: np.concatenate(v).astype(ty) if v else np.zeros(0, ty)  # noqa: E731
    np.savez_compressed(f"{outd}/{sym}.npz", T=np.array(Ts, np.int64), ok=np.array(ok), off=np.array(off, np.int64),
                        t=cat(tt, np.int64), p=cat(pp, np.float64), q=cat(qq, np.float64), sd=cat(ss, np.int8))
    print(sym, "stamps", len(Ts), "ok", int(sum(ok)), "days", len(need), flush=True)


@numba.njit(cache=True)
def _walk(t, p, v, sd, k0, t0, side, Q):
    """Order of side `side` arriving at t0 (scan from index k0): takes own-aggressor prints until Q $ → (vwap, first fill ms, last fill ms)."""
    n = t.shape[0]
    k = k0
    while k < n and t[k] < t0:
        k += 1
    got = 0.0
    qty = 0.0
    tf = -1
    tl = -1
    last = np.nan
    while k < n:
        if sd[k] == side:
            if tf < 0:
                tf = t[k]
            tl = t[k]
            if Q <= 0.0:
                return p[k], tf, tl
            take = min(p[k] * v[k], Q - got)
            got += take
            qty += take / p[k]
            last = p[k]
            if got >= Q - 1e-9:
                return got / qty, tf, tl
        k += 1
    if got > 0.0:
        qty += (Q - got) / last
        return Q / qty, tf, tl
    return np.nan, -1, -1


@numba.njit(cache=True)
def _kern(t, p, v, sd, T, d, stops, lats, qs, deltas, path, volw, o_stop, o_paid, o_trig, o_dur, o_time, o_tpaid, o_path, o_vol, o_misc):
    n = t.shape[0]
    i = 0
    while i < n and (t[i] < T - 2_000 or sd[i] != d):
        i += 1
    if i >= n or t[i] >= T:
        return False
    pe = p[i]
    o_misc[0] = pe
    o_misc[1] = t[i] - T
    # own-side entry tape until T: $ available
    a = 0.0
    for k in range(i, n):
        if t[k] >= T:
            break
        if sd[k] == d:
            a += p[k] * v[k]
    o_misc[2] = a
    for q in range(path.shape[0]):
        j = -1
        for k in range(n):
            if t[k] <= T + path[q]:
                j = k
            else:
                break
        o_path[q] = np.nan if j < 0 else d * (p[j] / pe - 1.0) * 1e4
    for q in range(volw.shape[0]):
        hi = T + (volw[q + 1] if q + 1 < volw.shape[0] else 5_000)
        a = 0.0
        for k in range(n):
            if t[k] >= T + volw[q] and t[k] < hi and sd[k] == -d:
                a += p[k] * v[k]
        o_vol[q] = a
    for arm in range(2):
        for si in range(stops.shape[0]):
            trig = -1
            for j in range(i + 1, n):
                if t[j] >= T + 60_000:
                    break
                if arm == 1 and t[j] < T:
                    continue
                if d * (p[j] / pe - 1.0) * 1e4 <= -stops[si]:
                    trig = j
                    break
            o_trig[arm, si] = -10**9 if trig < 0 else t[trig] - T
            for li in range(lats.shape[0]):
                for qi in range(qs.shape[0]):
                    if trig < 0:
                        px, tf, tl = _walk(t, p, v, sd, i + 1, T + 60_000, -d, qs[qi])
                    elif lats[li] == -1:
                        px, tf, tl = _walk(t, p, v, sd, trig, t[trig], -d, qs[qi])
                    elif lats[li] == -4:
                        px, tf, tl = _walk(t, p, v, sd, trig + 1, t[trig] + 4, -d, qs[qi])
                        k = trig
                        while k < n and t[k] <= t[trig] + 4:
                            if sd[k] == -d and d * (p[k] - px) < 0:
                                px = p[k]
                            k += 1
                    else:
                        px, tf, tl = _walk(t, p, v, sd, trig + 1, t[trig] + lats[li], -d, qs[qi])
                    o_stop[arm, si, li, qi] = np.nan if tf < 0 else d * (px / pe - 1.0) * 1e4
                    o_paid[arm, si, li, qi] = tf >= T
                    o_dur[arm, si, li, qi] = tl - tf
    for di in range(deltas.shape[0]):
        for qi in range(qs.shape[0]):
            px, tf, tl = _walk(t, p, v, sd, i + 1, T + deltas[di], -d, qs[qi])
            o_time[di, qi] = np.nan if tf < 0 else d * (px / pe - 1.0) * 1e4
            o_tpaid[di, qi] = tf >= T
    return True


def cmd_run(sp, wd, out):
    st = load_stamps(sp)
    by = {}
    for x in st:
        by.setdefault(x[0], []).append(x)
    n = len(st)
    sh = (n, 2)
    O = dict(stop=np.full(sh + (2, len(STOPS), len(LATS), len(QS)), np.nan, np.float32), paid=np.zeros(sh + (2, len(STOPS), len(LATS), len(QS)), bool),
             trig=np.full(sh + (2, len(STOPS)), -10**9, np.int64), dur=np.zeros(sh + (2, len(STOPS), len(LATS), len(QS)), np.int64),
             time=np.full(sh + (len(DELTAS), len(QS)), np.nan, np.float32), tpaid=np.zeros(sh + (len(DELTAS), len(QS)), bool),
             path=np.full(sh + (len(PATH),), np.nan, np.float32), vol=np.zeros(sh + (len(VOLW),)), misc=np.zeros(sh + (3,)))
    ok = np.zeros(sh, bool)
    have = np.zeros(n, bool)
    q = 0
    meta = []
    for sym in by:
        f = f"{wd}/{sym}.npz"
        z = np.load(f) if os.path.exists(f) else None
        pos = {int(T): k for k, T in enumerate(z["T"])} if z is not None else {}
        for x in by[sym]:
            meta.append(x)
            k = pos.get(x[1])
            if k is not None and z["ok"][k]:
                a, b = z["off"][k], z["off"][k + 1]
                t, p, v, sd = z["t"][a:b], z["p"][a:b], z["q"][a:b], z["sd"][a:b]
                have[q] = True
                for di, d in enumerate((1, -1)):
                    ok[q, di] = _kern(t, p, v, sd, np.int64(x[1]), np.int64(d), STOPS, LATS, QS, DELTAS, PATH, VOLW,
                                      O["stop"][q, di], O["paid"][q, di], O["trig"][q, di], O["dur"][q, di], O["time"][q, di], O["tpaid"][q, di],
                                      O["path"][q, di], O["vol"][q, di], O["misc"][q, di])
            q += 1
    np.savez_compressed(out, sym=np.array([m[0] for m in meta]), T=np.array([m[1] for m in meta], np.int64), r=np.array([m[2] for m in meta]),
                        pred=np.array([m[3] for m in meta]), prev=np.array([m[4] for m in meta]), mark=np.array([m[5] for m in meta], np.int64),
                        iv=np.array([m[6] for m in meta]), ok=ok, have=have, **O)
    print("stamps", n, "with tape", int(have.sum()), "entered long/short", ok.sum(0))


# ---------------------------------------------------------------- report

ERAS = [("2025 (new dates)", dt.date(2025, 1, 1), dt.date(2025, 12, 11)), ("tick era 12.12.25-07.12.26", dt.date(2025, 12, 12), dt.date(2026, 12, 7)),
        ("forward 08-09.12.26", dt.date(2026, 12, 8), dt.date(2026, 12, 9))]


def cmd_rep(zp, outp):
    import report as RP
    import stamp as S
    z = np.load(zp)
    T, r, pred, prev, mark = z["T"], z["r"], z["pred"], z["prev"], z["mark"].astype(float) / 1e8
    day = (T // 86_400_000).astype(int)
    mon = np.array([RP.ym(x) for x in day])
    rng = np.random.default_rng(976)
    L = []

    def cell(mv, paid, sig, lo, hi, era, stop_kind):
        """mv, paid: [n, side]; receiver side by the sign of sig."""
        d0, d1 = S.aday(era[1]), S.aday(era[2])
        side = np.where(sig < 0, 0, 1)
        ar = np.arange(len(T))
        m = mv[ar, side].astype(float)
        pe = z["misc"][ar, side, 0]
        dd = np.where(side == 0, 1, -1)
        q = np.nonzero((np.abs(sig) >= lo) & (np.abs(sig) < hi) & (day >= d0) & (day <= d1) & ~np.isnan(m) & (pe > 0))[0]
        if len(q) == 0:
            return None
        q = q[np.lexsort((z["sym"][q], T[q]))]
        pay = -dd[q] * r[q] * np.where(mark[q] > 0, mark[q] / pe[q], 1) * paid[ar, side][q]
        net = pay + m[q] - FEE
        months_all = sorted({RP.ym(x) for x in range(d0, d1 + 1)})
        tr = {"day": day[q], "mon": mon[q], "T": T[q], "coin": z["sym"][q], "net": net, "kind": stop_kind[ar, side][q] if stop_kind is not None else np.zeros(len(q)),
              "sig": sig[q]}
        return RP.metrics(tr, d0, d1, months_all, rng, stop_kind is not None), net, q

    def line(name, res):
        if res is None:
            return
        m, net, q = res
        usd = net * 1500 / 1e4
        loss = net < 0
        L.append(f"| {name} | {m['n']} | {m['wr'] * 100:.0f} % | {m['mean_bps']:+.1f} | [{m['ci_lo']:+.1f}; {m['ci_hi']:+.1f}] | {m['months_pos']} / {m['months']} | "
                 f"{m['max_days_new_high']} | {m['worst_bps']:+.0f} | {m['max_losses_row']} | {loss.sum()} · {usd[loss].sum():+.0f} | {m['sum_usd']:+.0f} | {m['p1_sum_usd']:+.0f} | "
                 f"{m['top_coin']} {m['top_coin_share'] * 100:.0f} % |")

    HEAD = ["| cell | n | WR | mean net bps | day-CI | months + | max days to high | worst | max L row | losers n · $ | Σ $ (1 500 $) | p=1 Σ $ | top coin |",
            "|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    lname = {-1: "exec 0 ms", 0: "next print", 4: "4 ms", -4: "4 ms floor", 20: "20 ms", 50: "50 ms", 250: "250 ms"}
    sigs = {"ORACLE": r, "PRED": pred, "PREV": prev}
    for era in ERAS:
        for sn, sig in sigs.items():
            if sn == "PRED" and era[0][:4] != "tick":
                continue
            for bn, lo, hi in [("ge100", 100, 1e9), ("100-200", 100, 200), ("ge200", 200, 1e9)]:
                L.append(f"\n### {era[0]} · signal {sn} · |rate| {bn} · entry T − 2 s · Bybit VIP 3\n")
                L += HEAD
                for arm in (0, 1):
                    for si, sv in enumerate(STOPS):
                        if bn != "ge100" and sv not in (50.0, 100.0):
                            continue
                        for li, lv in enumerate(LATS):
                            for qi, qv in enumerate(QS):
                                if qv not in (0.0, 1500.0) and lv not in (4, -4):
                                    continue
                                if bn != "ge100" and not (lv in (-1, 4, -4) and qv in (0.0, 1500.0)):
                                    continue
                                kind = np.where(z["trig"][:, :, arm, si] > -10**9, 2, 0)
                                line(f"stop {sv:.0f} {'armed at T' if arm else 'armed at entry'} · {lname[int(lv)]} · {'print' if qv == 0 else f'{qv / 1000:g} k$'}",
                                     cell(z["stop"][:, :, arm, si, li, qi], z["paid"][:, :, arm, si, li, qi], sig, lo, hi, era, kind))
                for di, dv in enumerate(DELTAS):
                    for qi, qv in enumerate(QS):
                        if bn != "ge100" and qv not in (0.0, 1500.0):
                            continue
                        line(f"timed exit T + {dv} ms · {'print' if qv == 0 else f'{qv / 1000:g} k$'}", cell(z["time"][:, :, di, qi], z["tpaid"][:, :, di, qi], sig, lo, hi, era, None))
    # diagnostics on ORACLE ge100
    L.append("\n### Diagnostics (ORACLE |rate| ≥ 100): trigger time of stop 100 (armed at entry), path, opposite-side tape $ after T\n")
    L.append("| era | n | entered | trig before T | trig p10 / p50 / p90 ms | path bps at " + " / ".join(str(x) for x in PATH) + " ms | exit-side tape $ median in windows from "
             + " / ".join(str(x) for x in VOLW) + " ms | entry-side tape $ T−2 s…T p25 / p50 / p75 | 1,5 k$ stop-100 4-ms walk duration p50 / p90 ms |")
    L.append("|---|---|---|---|---|---|---|---|---|")
    ar = np.arange(len(T))
    side = np.where(r < 0, 0, 1)
    for era in ERAS:
        d0, d1 = S.aday(era[1]), S.aday(era[2])
        q = np.nonzero((np.abs(r) >= 100) & (day >= d0) & (day <= d1))[0]
        e = q[z["ok"][q, side[q]]]
        if len(e) == 0:
            continue
        tg = z["trig"][e, side[e], 0, 4]
        aft = tg[tg >= 0]
        du = z["dur"][e, side[e], 0, 4, 2, 1]  # stop 100, 4 ms, 1,5 k$
        L.append(f"| {era[0]} | {len(q)} | {len(e)} | {((tg < 0) & (tg > -10**9)).sum()} | " + " / ".join(f"{np.percentile(aft, x):.0f}" for x in (10, 50, 90)) + " | "
                 + " / ".join(f"{np.nanmean(z['path'][e, side[e], k]):+.1f}" for k in range(len(PATH))) + " | "
                 + " / ".join(f"{np.median(z['vol'][e, side[e], k]):.0f}" for k in range(len(VOLW))) + " | "
                 + " / ".join(f"{np.percentile(z['misc'][e, side[e], 2], x):.0f}" for x in (25, 50, 75)) + " | "
                 + f"{np.percentile(du, 50):.0f} / {np.percentile(du, 90):.0f} |")
    open(outp, "w").write("\n".join(L) + "\n")
    print("ok", len(L))


if __name__ == "__main__":
    {"list": cmd_list, "win": cmd_win, "run": cmd_run, "rep": cmd_rep}[sys.argv[1]](*sys.argv[2:])
