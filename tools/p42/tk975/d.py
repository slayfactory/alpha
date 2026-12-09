#!/usr/bin/env python3
"""TK-975 D1 / D2 / D3 (prereg «Prereg D1 / D2 / D3», kb/task/TK-975.md): the fixed 30-day-extreme cell (take +200 beyond the level,
stop 150, 30 min) on 2025 minute bars (D1) and on ranks 101–250 with ticks (D2); R38 / R80 = 60-s move cap (D3).

  python3 d.py ranks <out.csv>                             monthly point-in-time ranks by 90-day quote volume (m42), all coins
  python3 d.py slip <v2b ev dir>                           tick entry slip over the zone price (bps) per rule, calibration set
  python3 d.py bars <SYM> <rankpit.csv> <out_dir> <slip38> <slip80>     bar model, 13.12.2024 … 06.12.2026, top-100
  python3 d.py ticks <SYM> <ranks.csv> <out_dir>           tick kernel, ranks 101–250, E5 and E250
  python3 d.py report <dir> <out.txt> bars|ticks
"""
import csv
import datetime as dt
import glob
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk975 as T  # noqa: E402

W, AGE, Z, TAKE, STOP, HOLD_MIN = 43_200, 4_320, 10, 200.0, 150.0, 30
BUSY_MS = 1_830_000
CAPS = {"R38": 38.0, "R80": 80.0}
FEES = {"VIP3": (3.5, 1.4), "VIP0": (5.5, 2.0)}
USD = 500.0
D0 = dt.date(2024, 12, 12)
CAL0 = dt.date(2025, 12, 13)          # tick era start = calibration period
Y25 = (dt.date(2025, 1, 1), dt.date(2025, 12, 12))


def cmd_ranks(out):
    vol = {}
    for f in sorted(glob.glob(f"{T.M42}/*.m42")):
        sym = os.path.basename(f)[:-4]
        b, days, _ = T.B.read_store(f)
        v = {}
        for d, off, ln in days:
            v[d] = float(T.B.decode_day(b[off:off + ln])[4].sum())
        vol[sym] = v
    rows = []
    m = dt.date(2025, 1, 1)
    while m <= dt.date(2026, 12, 1):
        a1 = T.aday(m)
        tot = sorted(((sum(x for d, x in v.items() if a1 - 90 <= d < a1), s) for s, v in vol.items()), reverse=True)
        for r, (q, s) in enumerate(tot[:300], 1):
            if q > 0:
                rows.append((f"{m.year}-{m.month:02d}", r, s, int(q)))
        m = (m.replace(day=28) + dt.timedelta(days=4)).replace(day=1)
    with open(out, "w") as f:
        f.write("month,rank,sym,quote_volume_90d\n")
        for r in rows:
            f.write(",".join(map(str, r)) + "\n")


def cmd_slip(evdir):
    """slip = qe / zone − 1 from rows whose smallest take (o +30) filled: g = (take − qe) / qe."""
    out = {k: [] for k in CAPS}
    for f in glob.glob(f"{evdir}/*.npz"):
        a = np.load(f)
        if "li" not in a.files:
            continue
        k1 = a["kind"][:, 0] == 1           # cell 0 = o 30
        g = a["g"][:, 0]
        slip = ((1 + 30 / 1e4) / (1 + g / 1e4) / (1 - Z / 1e4) - 1) * 1e4
        top = a["rank"] <= 100
        out["R38"] += list(slip[k1 & top & (a["li"] == 1)])
        out["R80"] += list(slip[k1 & top & (a["li"] == 2) & (a["m60"] <= 80)])
    for k, v in out.items():
        v = np.array(v)
        print(k, "n", len(v), "mean %.2f median %.2f p90 %.2f" % (v.mean(), np.median(v), np.percentile(v, 90)))


def cmd_bars(sym, rankpit, out, s38, s80):
    slip = {"R38": float(s38), "R80": float(s80)}
    ranks = T.rank_months(rankpit, sym)
    m0, o, h, l, ok = T.load_bars(sym, d0=D0)
    c = None
    b, days, _ = T.B.read_store(f"{T.M42}/{sym}.m42")
    n = len(o)
    c = np.zeros(n, np.int64)
    a0 = T.aday(D0)
    for d, off, ln in days:
        if a0 <= d < a0 + n // T.D:
            c[(d - a0) * T.D:(d - a0 + 1) * T.D] = T.B.decode_day(b[off:off + ln])[3]
    m_lo, m_hi = T.aday(Y25[0]) * T.D - m0, (T.aday(T.EV1) + 1) * T.D - m0
    x = T.x_events(o, h, l, ok, m_lo, m_hi, W, AGE)[Z]
    rows = []
    busy = {}
    for m, d, px, _ in sorted(x):
        if m + HOLD_MIN >= n or m < 2:
            continue
        ms = (m0 + m) * 60_000
        rk = ranks.get(T.ym_of_ms(ms), 999)
        if rk > 100:
            continue
        if not ok[m - 1:m + HOLD_MIN + 1].all() or c[m + HOLD_MIN] <= 0:   # closes only from m42 (≤ 24.11.2026)
            continue
        lq = float(d * px)
        zq = lq - abs(lq) * Z / 1e4
        sp = (zq - d * o[m - 1]) / abs(zq) * 1e4
        for rule, cap in CAPS.items():
            if sp > cap or ms < busy.get((rule, d), -1):
                continue
            qe = zq + abs(zq) * slip[rule] / 1e4
            qt = lq + abs(lq) * TAKE / 1e4
            qs = qe - abs(qe) * STOP / 1e4
            kind, g, k_exit = 3, None, m + HOLD_MIN
            for k in range(m + 1, m + HOLD_MIN + 1):
                fav, adv = (h[k], l[k]) if d == 1 else (-l[k], -h[k])
                if adv <= qs:
                    kind, g, k_exit = 2, -STOP, k
                    break
                if fav >= qt:
                    kind, g, k_exit = 1, (qt - qe) / abs(qe) * 1e4, k
                    break
            if g is None:
                g = (d * c[m + HOLD_MIN] - qe) / abs(qe) * 1e4
            busy[(rule, d)] = ms + BUSY_MS
            rows.append((0 if rule == "R38" else 1, d, ms, (m0 + k_exit) * 60_000, kind, g, sp, rk))
    arr = np.array(rows, np.float64).reshape(-1, 8)
    np.save(f"{out}/{sym}.npy", arr)
    print(sym, len(rows), flush=True)


def cmd_ticks(sym, rankcsv, out):
    T.OS, T.SS, T.TAUS = [TAKE], [STOP], [HOLD_MIN * 60]
    T.SARR, T.TARR = np.array(T.SS, np.float64), np.array(T.TAUS, np.int64)
    T.CELLS = [(TAKE, STOP, HOLD_MIN * 60)]
    T.NC = 1
    T.ENTRIES = ["E5", "E250"]
    T.SPAN_MS = 60_000 + 10_000 + HOLD_MIN * 60_000 + 20_000
    ranks = {}
    with open(rankcsv) as f:
        for r in csv.DictReader(f):
            if r["sym"] == sym:
                ranks[r["month"]] = int(r["rank"])
    if not any(101 <= v <= 250 for v in ranks.values()):
        print(sym, "no months in 101-250")
        return
    try:
        tk = T.Ticks(sym)
    except Exception as e:  # noqa: BLE001
        print(sym, "no ticks", e)
        return
    m0, o, h, l, ok = T.load_bars(sym, d0=dt.date(2025, 10, 15))
    m_lo, m_hi = T.aday(T.EV0) * T.D - m0, (T.aday(T.EV1) + 1) * T.D - m0
    x = T.x_events(o, h, l, ok, m_lo, m_hi, W, AGE)[Z]
    rows, busy, lost = [], {}, {}
    for m, d, px, _ in sorted(x):
        ms = (m0 + m) * 60_000
        rk = ranks.get(T.ym_of_ms(ms), 999)
        if not 101 <= rk <= 250:
            continue
        if all(ms < busy.get((r, d), -1) for r in CAPS):
            continue
        r = T.run_event(tk, ms, d, px, Z)
        if isinstance(r, str):
            lost[r] = lost.get(r, 0) + 1
            continue
        for ri, (rule, cap) in enumerate(CAPS.items()):
            if r["m60"] > cap or r["t0"] < busy.get((rule, d), -1) or r["E5"] is None:
                continue
            busy[(rule, d)] = r["t0"] + BUSY_MS
            e5, e250 = r["E5"], r["E250"]
            ok250 = e250 is not None and e250["kind"][0] >= 1
            rows.append((ri, d, e5["t_e"], e5["t_e"] + int(e5["off"][0]), int(e5["kind"][0]), float(e5["g"][0]), r["m60"], rk,
                         int(e250["kind"][0]) if ok250 else -1, float(e250["g"][0]) if ok250 else np.nan))
    arr = np.array(rows, np.float64).reshape(-1, 10)
    np.save(f"{out}/{sym}.npy", arr)
    print(sym, len(rows), lost, flush=True)


def net_of(kind, g, fee):
    tk, mk = FEES[fee]
    return g - tk - np.where(kind == 1, mk, tk)


def stats(a, label, kcol=4, gcol=5):
    if len(a) == 0:
        return f"{label}: n 0\n"
    kind, g, te = a[:, kcol], a[:, gcol], a[:, 3].astype(np.int64)
    nt = net_of(kind, g, "VIP3")
    n0 = net_of(kind, g, "VIP0")
    day = te // T.DAY_MS
    ud, inv = np.unique(day, return_inverse=True)
    s, cnt = np.bincount(inv, weights=nt), np.bincount(inv)
    rng = np.random.default_rng(975)
    k = rng.integers(0, len(ud), size=(2000, len(ud)))
    lo, hi = np.quantile(s[k].sum(1) / cnt[k].sum(1), [0.025, 0.975])
    o = np.argsort(te)
    best = cur = bs = cs = 0
    for v, kd in zip(nt[o], kind[o]):
        cur = cur + 1 if v <= 0 else 0
        cs = cs + 1 if kd == 2 else 0
        best, bs = max(best, cur), max(bs, cs)
    full = np.zeros(int(ud.max() - ud.min() + 1))
    full[(ud - ud.min()).astype(int)] = s
    cum = np.cumsum(full)
    hiv, last, longest = -1e18, 0, 0
    for i, v in enumerate(cum):
        if v > hiv + 1e-9:
            hiv, last = v, i
        longest = max(longest, i - last)
    w, ls = nt[nt > 0], nt[nt <= 0]
    st, sm = kind == 2, (kind != 2) & (nt <= 0)
    half = te < np.median(te)
    usd = nt / 1e4 * USD
    sharpe = full.mean() / full.std() * np.sqrt(365) if full.std() > 0 else 0
    mo = np.array([dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m") for t in te])
    months = sorted(set(mo))
    mpos = sum(1 for m in months if nt[mo == m].sum() > 0)
    txt = (f"{label}: n {len(a)} | net VIP3 {nt.mean():+.2f} bps [{lo:+.2f}; {hi:+.2f}] | VIP0 {n0.mean():+.2f} | halves {nt[half].mean():+.2f} / "
           f"{nt[~half].mean():+.2f} | win {100 * (nt > 0).mean():.0f} % | R:R {w.mean() / -ls.mean():.2f} | wins {len(w)} · {usd[nt > 0].sum():+.0f} $ | "
           f"stops {int(st.sum())} · {usd[st].sum():+.0f} $ | small losses {int(sm.sum())} · {usd[sm].sum():+.0f} $ | max days to a new high {longest} | "
           f"max minuses / stops in a row {best} / {bs} | Sharpe {sharpe:.2f} | months + {mpos} / {len(months)} | longs {int((a[:, 1] == 1).sum())} "
           f"{nt[a[:, 1] == 1].mean() if (a[:, 1] == 1).any() else 0:+.2f} shorts {int((a[:, 1] == -1).sum())} {nt[a[:, 1] == -1].mean() if (a[:, 1] == -1).any() else 0:+.2f}\n")
    txt += "| month | n | net VIP3 | Σ $ | wins n · $ | stops n · $ | small losses n · $ |\n|---|---|---|---|---|---|---|\n"
    for m in months:
        q = mo == m
        txt += (f"| {m} | {int(q.sum())} | {nt[q].mean():+.1f} | {usd[q].sum():+.0f} | {int((q & (nt > 0)).sum())} · {usd[q & (nt > 0)].sum():+.0f} | "
                f"{int((q & st).sum())} · {usd[q & st].sum():+.0f} | {int((q & sm).sum())} · {usd[q & sm].sum():+.0f} |\n")
    return txt + "\n"


def cmd_report(src, out, mode):
    parts = [np.load(f) for f in sorted(glob.glob(f"{src}/*.npy"))]
    A = np.concatenate([p for p in parts if len(p)])
    res = []
    if mode == "bars":
        cal = T.aday(CAL0) * T.DAY_MS
        y1 = (T.aday(Y25[1]) + 1) * T.DAY_MS
        for ri, rule in enumerate(CAPS):
            r = A[A[:, 0] == ri]
            res.append(stats(r[(r[:, 2] >= cal)], f"{rule} CALIBRATION 13.12.2025 – 06.12.2026 (bars)"))
            res.append(stats(r[(r[:, 2] < y1)], f"{rule} 2025 (01.01 – 12.12.2025, bars)"))
    else:
        for ri, rule in enumerate(CAPS):
            r = A[A[:, 0] == ri]
            res.append(stats(r, f"{rule} ranks 101–250 E5"))
            r2 = r[r[:, 8] >= 1]
            res.append(stats(r2, f"{rule} ranks 101–250 E250", kcol=8, gcol=9))
            both = r[r[:, 8] >= 1]
            res.append(f"{rule} E250 cost on the same trades: {(net_of(both[:, 8], both[:, 9], 'VIP3') - net_of(both[:, 4], both[:, 5], 'VIP3')).mean():+.2f} bps "
                       f"(n {len(both)})\n\n")
    open(out, "w").write("".join(res))
    print("".join(res))


if __name__ == "__main__":
    c = sys.argv[1]
    if c == "ranks":
        cmd_ranks(sys.argv[2])
    elif c == "slip":
        cmd_slip(sys.argv[2])
    elif c == "bars":
        cmd_bars(*sys.argv[2:7])
    elif c == "ticks":
        cmd_ticks(*sys.argv[2:5])
    else:
        cmd_report(*sys.argv[2:5])
