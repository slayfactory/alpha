#!/usr/bin/env python3
"""TK-976 SAFE rows (coordinator 10.12): the receiver is NOT closed before T + 16 s, so the payment does not depend on the
«15-second deviation» of the funding transaction time. Input = the critic's Binance Vision windows (crit.py win: prints with quantity
and aggressor, [T − 15 s, T + 125 s]); both eras (2025 + tick era).

  python3 safe.py run <stamps.tsv> <win_dir> <out.npz>
  python3 safe.py rep <out.npz>[,<out2.npz>...] <out.md>
  python3 safe.py rep50 <crit_out.npz>[,...] <out.md>       critic FIX 5: 50–100 bps bucket from crit.py run outputs (stop armed at T / entry)

Entry: taker from T − 2 s walking own-side-aggressor prints until Q $, must complete before T (else skipped and counted);
for 10 k$ a second entry «print + book»: first own-side print + 10,1 bps (cap.csv median book slippage of 10 k$ at T − 2 s), never skipped.
Exits (order = walk of opposite-aggressor prints until Q $; a stop order arrives 4 ms after the trigger print; timed orders at the time itself):
  X16 / X30 / X60 — timed taker at T + 16 / 30 / 60 s, emergency stop 1 000 bps armed from the entry;
  S50 / S100 / S150 — stop vs the entry price armed only from T + 16 s (a print ≥ T + 16 s beyond the level triggers at once),
                      emergency 1 000 before that, else timed at T + 60 s.
  E100 / T50 / T100 (NOT safe, reference) — stop armed at the entry / at T, exits inside the jump; paid if the exit order starts ≥ T.
Payment: only if the exit order starts at / after T + 16 s (emergency exits earlier — unpaid, conservative). Fee Bybit VIP 3 3,5 + 3,5 bps.
"""
import datetime as dt
import os
import sys

import numba
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

LAT = 4
EMERG = 1_000.0                                     # far emergency stop before T + 16 s (300 fired on 17 % of ≥ 100 stamps: the jump itself)
SAFE_T = 16_000
H = 60_000
EXITS = ["X16", "X30", "X60", "S50", "S100", "S150", "E100 (not safe)", "T50 (not safe)", "T100 (not safe)"]
XT = np.array([16_000, 30_000, 60_000, 60_000, 60_000, 60_000, 60_000, 60_000, 60_000], np.int64)
XS = np.array([0.0, 0.0, 0.0, 50.0, 100.0, 150.0, 100.0, 50.0, 100.0])
XARM = np.array([16_000, 16_000, 16_000, 16_000, 16_000, 16_000, -10**9, 0, 0], np.int64)   # stop live from T + XARM (−1e9 = from the entry)
# the last three rows are the stop-inside-the-jump variant (exits < T + 16 s; payment assumed if the exit order starts ≥ T), for the
# 10 k$ «print + book» entry without skipping (critic FIX 4); no emergency stop there
ENTRIES = ["1500", "10000", "10000 print+book"]
EQ = np.array([1_500.0, 10_000.0, 0.0])
XQ = np.array([1_500.0, 10_000.0, 10_000.0])
BOOK_SLIP = 10.1                                    # bps, cap.csv median in_slip_10000 (66 stamps)
FEE = 7.0
NF = 4                                              # move bps, paid, kind (0 timed, 1 stop, 2 emergency), exit start ms − T


@numba.njit(cache=True)
def _walk(t, p, v, sd, k0, t0, side, Q):
    """order arriving at t0 (scan from k0) takes own-aggressor prints until Q $ (Q ≤ 0: first print) → (vwap, first fill ms, complete)."""
    n = t.shape[0]
    k = k0
    while k < n and t[k] < t0:
        k += 1
    got = 0.0
    qty = 0.0
    tf = -1
    while k < n:
        if sd[k] == side:
            if tf < 0:
                tf = t[k]
            if Q <= 0.0:
                return p[k], tf, True
            take = min(p[k] * v[k], Q - got)
            got += take
            qty += take / p[k]
            if got >= Q - 1e-9:
                return got / qty, tf, True
        k += 1
    if got > 0.0:
        return got / qty, tf, False
    return np.nan, -1, False


@numba.njit(cache=True)
def _safe(t, p, v, sd, T, d, eq, xq, xt, xs, xarm, out, ent):
    """out[e, x, :] per entry e and exit x; ent[e, :] = entry price, complete flag."""
    n = t.shape[0]
    for e in range(eq.shape[0]):
        k0 = 0
        while k0 < n and t[k0] < T - 2_000:
            k0 += 1
        if eq[e] > 0:
            # entry walk, must complete before T
            got = 0.0
            qty = 0.0
            k = k0
            last = -1
            while k < n and t[k] < T:
                if sd[k] == d:
                    take = min(p[k] * v[k], eq[e] - got)
                    got += take
                    qty += take / p[k]
                    last = k
                    if got >= eq[e] - 1e-9:
                        break
                k += 1
            if last < 0 or got < eq[e] - 1e-9:
                ent[e, 1] = 0.0
                continue
            pe = got / qty
        else:
            k = k0
            while k < n and t[k] < T and sd[k] != d:
                k += 1
            if k >= n or t[k] >= T:
                ent[e, 1] = 0.0
                continue
            last = k
            pe = p[k] * (1.0 + d * BOOK_SLIP / 1e4)
        ent[e, 0] = pe
        ent[e, 1] = 1.0
        for x in range(xt.shape[0]):
            # emergency before T + 16 s, then the stop (if any) until the timed exit
            trig = -1
            kind = 0
            for j in range(last + 1, n):
                if t[j] >= T + xt[x]:
                    break
                mv = d * (p[j] / pe - 1.0) * 1e4
                if xarm[x] == SAFE_T and t[j] < T + SAFE_T:
                    if mv <= -EMERG:
                        trig = j
                        kind = 2
                        break
                elif t[j] >= T + xarm[x] and xs[x] > 0 and mv <= -xs[x]:
                    trig = j
                    kind = 1
                    break
            if trig >= 0:
                t0 = t[trig] + LAT
                k1 = trig + 1
            else:
                t0 = T + xt[x]
                k1 = last + 1
            px, tf, cx = _walk(t, p, v, sd, k1, t0, -d, xq[e])
            if tf < 0:
                out[e, x, 0] = np.nan
                continue
            out[e, x, 0] = d * (px / pe - 1.0) * 1e4
            out[e, x, 1] = 1.0 if t0 >= T + (SAFE_T if xarm[x] == SAFE_T else 0) else 0.0
            out[e, x, 2] = kind
            out[e, x, 3] = t0 - T


def cmd_run(sp, wd, out):
    import crit as C
    st = C.load_stamps(sp)
    by = {}
    for x in st:
        by.setdefault(x[0], []).append(x)
    n = len(st)
    O = np.full((n, 2, len(EQ), len(XT), NF), np.nan)
    E = np.zeros((n, 2, len(EQ), 2))
    meta = []
    q = 0
    for sym in by:
        f = f"{wd}/{sym}.npz"
        z = np.load(f) if os.path.exists(f) else None
        pos = {int(T): k for k, T in enumerate(z["T"])} if z is not None else {}
        for x in by[sym]:
            meta.append(x)
            k = pos.get(x[1])
            if k is not None and z["ok"][k]:
                a, b = z["off"][k], z["off"][k + 1]
                for di, d in enumerate((1, -1)):
                    _safe(z["t"][a:b], z["p"][a:b], z["q"][a:b], z["sd"][a:b], np.int64(x[1]), np.int64(d), EQ, XQ, XT, XS, XARM, O[q, di], E[q, di])
            q += 1
    np.savez_compressed(out, sym=np.array([m[0] for m in meta]), T=np.array([m[1] for m in meta], np.int64), r=np.array([m[2] for m in meta]),
                        pred=np.array([m[3] for m in meta]), mark=np.array([m[5] for m in meta], np.int64), out=O, ent=E)
    print("stamps", n, "entered", int((E[:, :, 0, 1] == 1).sum()))


ERAS = [("2025", dt.date(2025, 1, 1), dt.date(2025, 12, 11)), ("tick era", dt.date(2025, 12, 12), dt.date(2026, 12, 7))]


def stats(day, mon, net, stop, usd_pos, d0, d1, months_all, rng):
    import report as RP
    usd = net * usd_pos / 1e4
    pm = np.array([usd[mon == m].sum() for m in months_all])
    pnl = np.zeros(d1 - d0 + 1)
    np.add.at(pnl, day - d0, usd)
    eq = np.cumsum(pnl)
    hi, last, longest = 0.0, -1, 0
    for i, x in enumerate(eq):
        if x > hi + 1e-12:
            hi, last = x, i
        longest = max(longest, i - last)
    lo, hi_ = RP.boot_ci(day, net, rng)
    neg = net < 0
    st = stop & neg
    sm = neg & ~st
    win = net > 0
    rr = (net[win].mean() / -net[neg].mean()) if win.any() and neg.any() else float("nan")
    sd = pm.std(ddof=1)
    return dict(n=len(net), wr=win.mean() * 100, mean=net.mean(), lo=lo, hi=hi_, mpos=int((pm > 0).sum()), mn=len(months_all), high=longest,
                sharpe=pm.mean() / sd * np.sqrt(12) if sd > 0 else float("nan"), lrow=RP.max_run(neg), srow=RP.max_run(st), negn=int(neg.sum()),
                stn=int(st.sum()), stu=usd[st].sum(), smn=int(sm.sum()), smu=usd[sm].sum(), rr=rr, sum=usd.sum(), usd=usd, st=st, sm=sm)


def cmd_rep(zps, outp):
    import report as RP
    import stamp as S
    zs = [np.load(p) for p in zps.split(",")]
    cat = lambda k: np.concatenate([z[k] for z in zs])  # noqa: E731
    T, r, pred, mark, O, E, sym = cat("T"), cat("r"), cat("pred"), cat("mark").astype(float) / 1e8, cat("out"), cat("ent"), cat("sym")
    key = np.array([f"{a}|{b}" for a, b in zip(sym, T)])
    _, first = np.unique(key, return_index=True)
    keep = np.zeros(len(T), bool)
    keep[first] = True
    day = (T // 86_400_000).astype(int)
    mon = np.array([RP.ym(x) for x in day])
    sig = np.where(pred != 0, pred, r)                      # PRED where available (tick era), realized in 2025
    side = np.where(sig < 0, 0, 1)
    dd = np.where(side == 0, 1, -1)
    ar = np.arange(len(T))
    rng = np.random.default_rng(976)
    L = ["SAFE rows: no exit before T + 16 s except an emergency stop 1 000 bps (unpaid); signal PRED (tick era) / realized (2025); "
         "Bybit VIP 3 7 bps; $ on the row's size. «stops» = stop / emergency exits with net < 0, «small» = other losers.\n",
         "| era | bucket | entry | exit | n | skipped | WR | mean net bps | day-CI | months + | Sharpe | max days to a new high | max losses / stops in a row | "
         "losers n | stops n · $ | small n · $ | R:R | Σ $ | emergency n |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    monthly = []
    for era in ERAS:
        d0, d1 = S.aday(era[1]), S.aday(era[2])
        months_all = sorted({RP.ym(x) for x in range(d0, d1 + 1)})
        for bn, lo, hi in [("ge100", 100, 1e9), ("50-100", 50, 100)]:
            sel = keep & (np.abs(sig) >= lo) & (np.abs(sig) < hi) & (day >= d0) & (day <= d1)
            for e, en in enumerate(ENTRIES):
                for x, xn in enumerate(EXITS):
                    if bn != "ge100" and xn not in ("X16", "S100", "T50 (not safe)"):
                        continue
                    o = O[ar, side, e, x]
                    okE = E[ar, side, e, 1] == 1
                    q = np.nonzero(sel & okE & ~np.isnan(o[:, 0]))[0]
                    if len(q) == 0:
                        continue
                    q = q[np.lexsort((sym[q], T[q]))]
                    pe = E[q, side[q], e, 0]
                    pay = -dd[q] * r[q] * np.where(mark[q] > 0, mark[q] / pe, 1) * o[q, 1]
                    net = pay + o[q, 0] - FEE
                    m = stats(day[q], mon[q], net, o[q, 2] > 0, XQ[e], d0, d1, months_all, rng)
                    skip = int((sel & ~okE).sum())
                    L.append(f"| {era[0]} | {bn} | {en} | {xn} | {m['n']} | {skip} | {m['wr']:.0f} % | {m['mean']:+.1f} | [{m['lo']:+.1f}; {m['hi']:+.1f}] | "
                             f"{m['mpos']} / {m['mn']} | {m['sharpe']:.1f} | {m['high']} | {m['lrow']} / {m['srow']} | {m['negn']} | {m['stn']} · {m['stu']:+.0f} | "
                             f"{m['smn']} · {m['smu']:+.0f} | {m['rr']:.2f} | {m['sum']:+.0f} | {int((o[q, 2] == 2).sum())} |")
                    if bn == "ge100" and e == 0 and xn in ("X16", "S100"):
                        mq = mon[q]
                        monthly.append(f"\n{era[0]} ≥ 100 · 1 500 $ · {xn} — month n · Σ $ · WR · stops n · $ · small n · $: " + " | ".join(
                            f"{mo[2:]} {(mq == mo).sum()} · {m['usd'][mq == mo].sum():+.0f} · {np.mean(net[mq == mo] > 0) * 100 if (mq == mo).any() else 0:.0f} % · "
                            f"{(m['st'] & (mq == mo)).sum()} · {m['usd'][m['st'] & (mq == mo)].sum():+.0f} · {(m['sm'] & (mq == mo)).sum()} · {m['usd'][m['sm'] & (mq == mo)].sum():+.0f}"
                            for mo in months_all))
    open(outp, "w").write("\n".join(L + monthly) + "\n")
    print("ok", len(L))


def cmd_rep50(zps, outp):
    """50–100 bps bucket (and ≥ 100 for reference) on crit.py run outputs: stop 15 / 25 / 50 / 100 armed at T or at the entry,
    4 ms tape walk / 4 ms «floor» / 250 ms, print and 1 500 $; payment as crit.py (exit fill ≥ T)."""
    import crit as C
    import report as RP
    import stamp as S
    zs = [np.load(p) for p in zps.split(",")]
    cat = lambda k: np.concatenate([z[k] for z in zs])  # noqa: E731
    T, r, pred, mark, sym = cat("T"), cat("r"), cat("pred"), cat("mark").astype(float) / 1e8, cat("sym")
    stop, paid, trig, misc = cat("stop"), cat("paid"), cat("trig"), cat("misc")
    key = np.array([f"{a}|{b}" for a, b in zip(sym, T)])
    _, first = np.unique(key, return_index=True)
    keep = np.zeros(len(T), bool)
    keep[first] = True
    day = (T // 86_400_000).astype(int)
    mon = np.array([RP.ym(x) for x in day])
    sig = np.where(pred != 0, pred, r)
    side = np.where(sig < 0, 0, 1)
    dd = np.where(side == 0, 1, -1)
    ar = np.arange(len(T))
    pe = misc[ar, side, 0]
    rng = np.random.default_rng(976)
    lname = {4: "4 ms", -4: "4 ms floor", 250: "250 ms"}
    L = ["Stop exits inside the jump (NOT safe: exits < T + 16 s, payment assumed if the exit fill is ≥ T), crit.py kernel on Vision prints; "
         "entry = first own-side print ≥ T − 2 s; signal PRED (tick era) / realized (2025); Bybit VIP 3 7 bps; $ on 1 500 $.\n",
         "| era | bucket | stop | armed | fill | size | n | WR | mean net bps | day-CI | months + | Sharpe | max days to a new high | max losses / stops in a row | "
         "losers n | stops n · $ | small n · $ | R:R | Σ $ |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    monthly = []
    for era in ERAS:
        d0, d1 = S.aday(era[1]), S.aday(era[2])
        months_all = sorted({RP.ym(x) for x in range(d0, d1 + 1)})
        for bn, lo, hi in [("50-100", 50, 100), ("ge100", 100, 1e9)]:
            sel = keep & (np.abs(sig) >= lo) & (np.abs(sig) < hi) & (day >= d0) & (day <= d1) & (pe > 0)
            for sv in (15.0, 25.0, 50.0, 100.0):
                si = int(np.nonzero(C.STOPS == sv)[0][0])
                for arm in (1, 0):
                    for lv in (4, -4, 250):
                        li = int(np.nonzero(C.LATS == lv)[0][0])
                        for qv in (1500.0,) if lv != 4 else (0.0, 1500.0):
                            if bn == "ge100" and not (sv in (50.0, 100.0) and lv == 4 and qv == 1500.0):
                                continue
                            qi = int(np.nonzero(C.QS == qv)[0][0])
                            mv = stop[ar, side, arm, si, li, qi]
                            q = np.nonzero(sel & ~np.isnan(mv))[0]
                            if len(q) == 0:
                                continue
                            q = q[np.lexsort((sym[q], T[q]))]
                            pay = -dd[q] * r[q] * np.where(mark[q] > 0, mark[q] / pe[q], 1) * paid[q, side[q], arm, si, li, qi]
                            net = pay + mv[q] - FEE
                            m = stats(day[q], mon[q], net, trig[q, side[q], arm, si] > -10**9, 1500.0, d0, d1, months_all, rng)
                            L.append(f"| {era[0]} | {bn} | {sv:.0f} | {'T' if arm else 'entry'} | {lname[lv]} | {'print' if qv == 0 else '1 500 $'} | {m['n']} | "
                                     f"{m['wr']:.0f} % | {m['mean']:+.1f} | [{m['lo']:+.1f}; {m['hi']:+.1f}] | {m['mpos']} / {m['mn']} | {m['sharpe']:.1f} | {m['high']} | "
                                     f"{m['lrow']} / {m['srow']} | {m['negn']} | {m['stn']} · {m['stu']:+.0f} | {m['smn']} · {m['smu']:+.0f} | {m['rr']:.2f} | {m['sum']:+.0f} |")
                            if bn == "50-100" and arm == 1 and qv == 1500.0 and lv in (4, -4) and sv in (25.0, 50.0):
                                mq = mon[q]
                                monthly.append(f"\n{era[0]} 50–100 · stop {sv:.0f} armed at T · {lname[lv]} · 1 500 $ — month n · Σ $ · WR · stops n · $ · small n · $: " + " | ".join(
                                    f"{mo[2:]} {(mq == mo).sum()} · {m['usd'][mq == mo].sum():+.0f} · {np.mean(net[mq == mo] > 0) * 100 if (mq == mo).any() else 0:.0f} % · "
                                    f"{(m['st'] & (mq == mo)).sum()} · {m['usd'][m['st'] & (mq == mo)].sum():+.0f} · {(m['sm'] & (mq == mo)).sum()} · "
                                    f"{m['usd'][m['sm'] & (mq == mo)].sum():+.0f}" for mo in months_all))
            n_m = (sel.sum() / len(months_all))
            L.append(f"| {era[0]} | {bn} | stamps a month {n_m:.0f} | coins {len(set(sym[sel]))} |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |")
    open(outp, "w").write("\n".join(L + monthly) + "\n")
    print("ok", len(L))


if __name__ == "__main__":
    {"run": cmd_run, "rep": cmd_rep, "rep50": cmd_rep50}[sys.argv[1]](*sys.argv[2:])
