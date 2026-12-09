#!/usr/bin/env python3
"""TK-975 «Pools» (prereg PS-1321 / L-880, kb/task/TK-975.md «Prereg «Pools»»): where the fixed 30-day-extreme rule works.

  python3 pools.py ranks <out.csv>                                  monthly PIT ranks by 90-day quote volume, all m42 coins, all ranks
  python3 pools.py ticks <SYM> <ranks_all.csv> <out_dir>            2026 tick rows, ranks 101+, R38, E5 (+ slip)
  python3 pools.py slip <ticks_dir>                                 mean E5 slip per rank bucket (101–250, 251+) -> slip.json
  python3 pools.py bars <SYM> <ranks_all.csv> <slip.json> <out_dir> 2025 bar rows, ranks 101+, slip per bucket
  python3 pools.py traits <c539.txt> <exinfo.json> <ranks_all.csv> <out.json>   per coin / coin-month traits
  python3 pools.py report <d/bars> <v2b/ev> <bars101> <ticks101> <traits.json> <out.md>

Rows (both years): (d, t_entry ms, t_exit ms, kind, g gross bps, m60 / bar move, rank, slip).
"""
import csv
import datetime as dt
import glob
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import d as DD  # noqa: E402
import tk975 as T  # noqa: E402

W, AGE, Z, TAKE, STOP, HOLD_MIN, BUSY_MS, CAP = DD.W, DD.AGE, DD.Z, DD.TAKE, DD.STOP, DD.HOLD_MIN, DD.BUSY_MS, 38.0
Y25 = (dt.date(2025, 1, 1), dt.date(2025, 12, 12))
Y1_MS = (T.aday(Y25[1]) + 1) * T.DAY_MS
DAY = T.DAY_MS
BUCKET_SLIP = ((101, 250), (251, 10 ** 9))  # 99 999 = no rank that month (listed < 90 days, no volume) → 251+


def ranks_of(path, sym):
    out = {}
    with open(path) as f:
        next(f)
        for line in f:
            m, r, s, _ = line.strip().split(",")
            if s == sym:
                out[m] = int(r)
    return out


def cmd_ranks(out):
    vol = {}
    for f in sorted(glob.glob(f"{T.M42}/*.m42")):
        sym = os.path.basename(f)[:-4]
        b, days, _ = T.B.read_store(f)
        vol[sym] = {d: float(T.B.decode_day(b[off:off + ln])[4].sum()) for d, off, ln in days}
    rows = []
    m = dt.date(2025, 1, 1)
    while m <= dt.date(2026, 12, 1):
        a1 = T.aday(m)
        tot = sorted(((sum(x for d, x in v.items() if a1 - 90 <= d < a1), s) for s, v in vol.items()), reverse=True)
        for r, (q, s) in enumerate(tot, 1):
            if q > 0:
                rows.append((f"{m.year}-{m.month:02d}", r, s, int(q)))
        m = (m.replace(day=28) + dt.timedelta(days=4)).replace(day=1)
    with open(out, "w") as f:
        f.write("month,rank,sym,quote_volume_90d\n")
        for r in rows:
            f.write(",".join(map(str, r)) + "\n")


def cmd_ticks(sym, rankcsv, out):
    T.OS, T.SS, T.TAUS = [TAKE], [STOP], [HOLD_MIN * 60]
    T.SARR, T.TARR = np.array(T.SS, np.float64), np.array(T.TAUS, np.int64)
    T.CELLS = [(TAKE, STOP, HOLD_MIN * 60)]
    T.NC = 1
    T.ENTRIES = ["E5"]
    T.SPAN_MS = 60_000 + 10_000 + HOLD_MIN * 60_000 + 20_000
    ranks = ranks_of(rankcsv, sym)
    if not any(v > 100 for v in ranks.values()):
        print(sym, "no months > 100")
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
        rk = ranks.get(T.ym_of_ms(ms), 99_999)
        if rk <= 100:
            continue
        r = T.run_event(tk, ms, d, px, Z)
        if isinstance(r, str):
            lost[r] = lost.get(r, 0) + 1
            continue
        if r["m60"] > CAP or r["t0"] < busy.get(d, -1) or r["E5"] is None:
            continue
        busy[d] = r["t0"] + BUSY_MS
        e5 = r["E5"]
        lq = float(d * px)
        zq = lq - abs(lq) * Z / 1e4
        slip = (d * e5["e"] - zq) / abs(zq) * 1e4
        rows.append((d, e5["t_e"], e5["t_e"] + int(e5["off"][0]), int(e5["kind"][0]), float(e5["g"][0]), r["m60"], rk, slip))
    np.save(f"{out}/{sym}.npy", np.array(rows, np.float64).reshape(-1, 8))
    print(sym, len(rows), lost, flush=True)


def bucket_slip(rank):
    return next(i for i, (lo, hi) in enumerate(BUCKET_SLIP) if lo <= rank <= hi)


def cmd_slip(src, out="slip.json"):
    A = np.concatenate([a for a in (np.load(f) for f in sorted(glob.glob(f"{src}/*.npy"))) if len(a)])
    A = A[A[:, 3] >= 1]
    res = {}
    for i, (lo, hi) in enumerate(BUCKET_SLIP):
        s = A[(A[:, 6] >= lo) & (A[:, 6] <= hi), 7]
        res[str(i)] = dict(lo=lo, hi=hi, n=int(len(s)), mean=float(s.mean()), median=float(np.median(s)), p90=float(np.quantile(s, 0.9)))
    json.dump(res, open(out, "w"), indent=1)
    print(json.dumps(res))


def cmd_bars(sym, rankcsv, slipjson, out):
    sl = {int(k): v["mean"] for k, v in json.load(open(slipjson)).items()}
    ranks = ranks_of(rankcsv, sym)
    if not any(v > 100 for k, v in ranks.items() if k.startswith("2025")):
        print(sym, "no 2025 months > 100")
        return
    m0, o, h, l, ok = T.load_bars(sym, d0=DD.D0)
    b, days, _ = T.B.read_store(f"{T.M42}/{sym}.m42")
    n = len(o)
    c = np.zeros(n, np.int64)
    a0 = T.aday(DD.D0)
    for d, off, ln in days:
        if a0 <= d < a0 + n // T.D:
            c[(d - a0) * T.D:(d - a0 + 1) * T.D] = T.B.decode_day(b[off:off + ln])[3]
    m_lo, m_hi = T.aday(Y25[0]) * T.D - m0, (T.aday(Y25[1]) + 1) * T.D - m0
    x = T.x_events(o, h, l, ok, m_lo, m_hi, W, AGE)[Z]
    rows, busy = [], {}
    for m, d, px, _ in sorted(x):
        if m + HOLD_MIN >= n or m < 2:
            continue
        ms = (m0 + m) * 60_000
        rk = ranks.get(T.ym_of_ms(ms), 99_999)
        if rk <= 100:
            continue
        if not ok[m - 1:m + HOLD_MIN + 1].all() or c[m + HOLD_MIN] <= 0:
            continue
        lq = float(d * px)
        zq = lq - abs(lq) * Z / 1e4
        sp = (zq - d * o[m - 1]) / abs(zq) * 1e4
        if sp > CAP or ms < busy.get(d, -1):
            continue
        slip = sl[bucket_slip(rk)]
        qe = zq + abs(zq) * slip / 1e4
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
        busy[d] = ms + BUSY_MS
        rows.append((d, ms, (m0 + k_exit) * 60_000, kind, g, sp, rk, slip))
    np.save(f"{out}/{sym}.npy", np.array(rows, np.float64).reshape(-1, 8))
    print(sym, len(rows), flush=True)


CATS = ("DeFi", "Infrastructure", "Layer-1", "Layer-2", "AI", "Meme", "Gaming")


def cmd_traits(c539, exinfo, rankcsv, out):
    coins = [s.strip() for s in open(c539) if s.strip()]
    ex = {s["symbol"]: s for s in json.load(open(exinfo))["symbols"]}
    a_first = T.aday(dt.date(2024, 12, 12))
    res = {"coin": {}, "month": {}, "fund": {}}
    months = []
    m = dt.date(2025, 1, 1)
    while m <= dt.date(2026, 12, 1):
        months.append(m)
        m = (m.replace(day=28) + dt.timedelta(days=4)).replace(day=1)
    vol, ami = {}, {}
    for sym in coins:
        f = f"{T.M42}/{sym}.m42"
        if not os.path.exists(f):
            continue
        b, days, fund = T.B.read_store(f)
        e = ex.get(sym)
        tags = (e or {}).get("underlyingSubType") or []
        cat = next((t for t in tags if t in CATS), "other")
        first = int(days[0][0]) if days else None
        if e and e.get("onboardDate"):
            lst = int(e["onboardDate"]) // DAY
        elif first is not None and first > a_first:
            lst = first
        else:
            lst = None
        res["coin"][sym] = dict(cat=cat, listed=lst)
        res["fund"][sym] = [[int(a) * 60_000, int(r)] for a, r, _ in fund]
        close, rng = {}, {}
        for d, off, ln in days:
            x = T.B.decode_day(b[off:off + ln])
            o_, h_, l_, c_, q_ = x
            if c_[-1] > 0:
                close[d] = float(c_[-1])
            v = q_ > 0
            if v.any():
                cq = np.maximum(c_[v], 1)
                rng[d] = float(np.median((h_[v] - l_[v]) / cq * 1e4 / (q_[v] / 1e3)))  # bps per 1 000 units of the store's quote volume (scale irrelevant: terciles)
        for mo in months:
            a = T.aday(mo)
            cs = [close[d] for d in range(a - 31, a) if d in close]
            key = f"{mo.year}-{mo.month:02d}"
            if len(cs) >= 26:
                r = np.diff(np.log(cs))
                vol.setdefault(key, {})[sym] = float(r.std())
            am = [rng[d] for d in range(a - 30, a) if d in rng]
            if len(am) >= 20:
                ami.setdefault(key, {})[sym] = float(np.median(am))
    for key in sorted(set(vol) | set(ami)):
        mm = {}
        for name, src in (("vol", vol.get(key, {})), ("depth", ami.get(key, {}))):
            if len(src) < 30:
                continue
            q1, q2 = np.quantile(list(src.values()), [1 / 3, 2 / 3])
            for s, v in src.items():
                mm.setdefault(s, {})[name] = 0 if v <= q1 else 1 if v <= q2 else 2
        res["month"][key] = mm
    json.dump(res, open(out, "w"))
    print("coins", len(res["coin"]), "months", len(res["month"]))


# ---------------------------------------------------------------- report

def load_rows(dbars, v2b, bars101, ticks101, c539):
    cs = set(s.strip() for s in open(c539) if s.strip())
    R = {"2025": [], "2026": []}
    for f in sorted(glob.glob(f"{dbars}/*.npy")):
        sym = os.path.basename(f)[:-4]
        a = np.load(f)
        if sym not in cs or not len(a):
            continue
        a = a[(a[:, 0] == 0) & (a[:, 2] < Y1_MS)]     # (rule, d, ms, exit, kind, g, sp, rk)
        R["2025"] += [(sym, int(r[1]), int(r[2]), int(r[3]), int(r[4]), float(r[5]), int(r[7])) for r in a]
    for f in sorted(glob.glob(f"{bars101}/*.npy")):
        sym = os.path.basename(f)[:-4]
        if sym in cs:
            R["2025"] += [(sym, int(r[0]), int(r[1]), int(r[2]), int(r[3]), float(r[4]), int(r[6])) for r in np.load(f)]
    j = None
    for f in sorted(glob.glob(f"{v2b}/*.npz")):
        a = np.load(f)
        if "li" not in a.files:
            continue
        if j is None:
            import v2b as _v  # noqa: F401
            j = T.CELLS.index((200, 150, 1800))
        sym = str(a["sym"])
        s = (a["li"] == 1) & (a["rank"] <= 100) & (a["kind"][:, j] >= 1)
        if sym in cs:
            R["2026"] += [(sym, int(a["d"][i]), int(a["te"][i]), int(a["te"][i] + a["off"][i, j]), int(a["kind"][i, j]), float(a["g"][i, j]), int(a["rank"][i]))
                          for i in np.nonzero(s)[0]]
    for f in sorted(glob.glob(f"{ticks101}/*.npy")):
        sym = os.path.basename(f)[:-4]
        if sym in cs:
            R["2026"] += [(sym, int(r[0]), int(r[1]), int(r[2]), int(r[3]), float(r[4]), int(r[6])) for r in np.load(f) if r[3] >= 1]
    return R


def pools_of(row, tr):
    sym, d, te, _, _, _, rk = row
    out = [("rank", "1–30" if rk <= 30 else "31–100" if rk <= 100 else "101–250" if rk <= 250 else "251+")]
    c = tr["coin"].get(sym, {})
    lst = c.get("listed")
    age = None if lst is None else te // DAY - lst
    out.append(("age", "unknown" if age is None else "< 90 d" if age < 90 else "90–365 d" if age <= 365 else "> 365 d"))
    out.append(("category", c.get("cat", "other")))
    mo = T.ym_of_ms(te)
    mm = tr["month"].get(mo, {}).get(sym, {})
    if "vol" in mm:
        out.append(("vol30", ("low", "mid", "high")[mm["vol"]]))
    if "depth" in mm:
        out.append(("depth proxy", ("deep", "mid", "thin")[mm["depth"]]))
    fu = tr["fund"].get(sym)
    if fu:
        ts = [x[0] for x in fu]
        k = int(np.searchsorted(ts, te, "left")) - 1
        if k >= 0:
            r = fu[k][1]
            out.append(("funding sign", "> 0" if r > 0 else "≤ 0"))
            out.append(("funding vs trade", "trade pays" if d * r > 0 else "trade does not pay"))
    return out


def stats(rows, label):
    """-> dict of the prereg metrics for a list of rows."""
    if not rows:
        return None
    kind = np.array([r[4] for r in rows])
    g = np.array([r[5] for r in rows])
    te = np.array([r[2] for r in rows], np.int64)
    nt = DD.net_of(kind, g, "VIP3")
    day = te // DAY
    ud, inv = np.unique(day, return_inverse=True)
    s, cnt = np.bincount(inv, weights=nt), np.bincount(inv)
    rng = np.random.default_rng(975)
    k = rng.integers(0, len(ud), size=(2000, len(ud)))
    lo, hi = np.quantile(s[k].sum(1) / cnt[k].sum(1), [0.025, 0.975])
    o = np.argsort(te)
    best = cur = bs = cs_ = 0
    for v, kd in zip(nt[o], kind[o]):
        cur = cur + 1 if v <= 0 else 0
        cs_ = cs_ + 1 if kd == 2 else 0
        best, bs = max(best, cur), max(bs, cs_)
    full = np.zeros(int(ud.max() - ud.min() + 1))
    full[(ud - ud.min()).astype(int)] = s
    cum = np.cumsum(full)
    hv, last, longest = -1e18, 0, 0
    for i, v in enumerate(cum):
        if v > hv + 1e-9:
            hv, last = v, i
        longest = max(longest, i - last)
    usd = nt / 1e4 * DD.USD
    st, sm = kind == 2, (kind != 2) & (nt <= 0)
    w, ls = nt[nt > 0], nt[nt <= 0]
    mo = np.array([T.ym_of_ms(int(t)) for t in te])
    months = sorted(set(mo))
    return dict(n=len(rows), net=float(nt.mean()), lo=float(lo), hi=float(hi), win=float(100 * (nt > 0).mean()),
                rr=float(w.mean() / -ls.mean()) if len(w) and len(ls) else float("nan"), st=(int(st.sum()), float(usd[st].sum())),
                sm=(int(sm.sum()), float(usd[sm].sum())), sharpe=float(full.mean() / full.std() * np.sqrt(365)) if full.std() > 0 else 0.0,
                days_high=int(longest), mpos=(sum(1 for m in months if nt[mo == m].sum() > 0), len(months)), runs=(best, bs), usd=float(usd.sum()))


def fmt_row(name, s):
    if s is None:
        return f"| {name} | 0 | | | | | | | | | |"
    return (f"| {name} | {s['n']} | {s['net']:+.1f} [{s['lo']:+.1f}; {s['hi']:+.1f}] | {s['win']:.0f} % | {s['rr']:.2f} | {s['st'][0]} · {s['st'][1]:+.0f} | "
            f"{s['sm'][0]} · {s['sm'][1]:+.0f} | {s['sharpe']:.2f} | {s['days_high']} | {s['mpos'][0]} / {s['mpos'][1]} | {s['runs'][0]} / {s['runs'][1]} |")


def coin_persistence(R, ya, yb, sel=None, n_min=5, shuffles=10_000):
    by = {}
    for y in (ya, yb):
        for r in R[y]:
            if sel is None or sel(r):
                by.setdefault(r[0], {}).setdefault(y, []).append(float(DD.net_of(np.array([r[4]]), np.array([r[5]]), "VIP3")[0]))
    c = [(np.mean(v[ya]), np.mean(v[yb])) for v in by.values() if len(v.get(ya, [])) >= n_min and len(v.get(yb, [])) >= n_min]
    if len(c) < 5:
        return None
    a = np.array(c)
    obs = float(((a[:, 0] > 0) & (a[:, 1] > 0)).mean())
    rng = np.random.default_rng(975)
    sh = np.array([((a[:, 0] > 0) & (rng.permutation(a[:, 1]) > 0)).mean() for _ in range(shuffles)])
    return dict(coins=len(a), obs=obs, chance=float(sh.mean()), p=float((sh >= obs - 1e-12).mean()), p25=float((a[:, 0] > 0).mean()),
                p26=float((a[:, 1] > 0).mean()), rho=float(np.corrcoef(np.argsort(np.argsort(a[:, 0])), np.argsort(np.argsort(a[:, 1])))[0, 1]))


def merge_traits(a, b):
    out = {"coin": dict(a["coin"]), "month": {**a["month"], **b["month"]}, "fund": {}}
    for s, c in b["coin"].items():
        if s not in out["coin"]:
            out["coin"][s] = c
        elif out["coin"][s].get("listed") is None or (c.get("listed") is not None and c["listed"] < out["coin"][s]["listed"]):
            out["coin"][s] = dict(out["coin"][s], listed=c.get("listed"))
    for s in set(a["fund"]) | set(b["fund"]):
        out["fund"][s] = sorted(a["fund"].get(s, []) + b["fund"].get(s, []))
    return out


YEARS = ("2024", "2025", "2026")


def cmd_report(dbars, v2b, bars101, ticks101, traitsf, c539, out, bars24=None, traits24=None):
    tr = json.load(open(traitsf))
    R = load_rows(dbars, v2b, bars101, ticks101, c539)
    R["2024"] = []
    if bars24:
        tr = merge_traits(tr, json.load(open(traits24)))
        for f in sorted(glob.glob(f"{bars24}/*.npy")):
            sym = os.path.basename(f)[:-4]
            R["2024"] += [(sym, int(r[0]), int(r[1]), int(r[2]), int(r[3]), float(r[4]), int(r[6])) for r in np.load(f)]
    P = {}
    for y in YEARS:
        for r in R[y]:
            for key in pools_of(r, tr):
                P.setdefault(key, {x: [] for x in YEARS})[y].append(r)
    order = [("rank", ("1–30", "31–100", "101–250", "251+")), ("age", ("< 90 d", "90–365 d", "> 365 d", "unknown")),
             ("category", CATS + ("other",)), ("vol30", ("low", "mid", "high")), ("funding sign", ("> 0", "≤ 0")),
             ("funding vs trade", ("trade pays", "trade does not pay")), ("depth proxy", ("deep", "mid", "thin"))]
    head = ("| pool | n | net VIP 3 bps [95 %] | win | R:R | stops n · $ | small losses n · $ | Sharpe | max days to a new high | months + | "
            "max minuses / stops in a row |\n|---|---|---|---|---|---|---|---|---|---|---|")
    txt = [f"All: 2024 n {len(R['2024'])} (archive bars, all symbols), 2025 n {len(R['2025'])} (bars, c539), 2026 n {len(R['2026'])} (ticks, c539); "
           "$ at 500 $ per trade.\n"]
    res = {}
    for y in YEARS:
        txt.append(f"### {y}\n\n{head}\n{fmt_row('all', stats(R[y], 'all'))}")
        for t, vals in order:
            for v in vals:
                s_ = stats(P.get((t, v), {}).get(y, []), v)
                res[(t, v, y)] = s_
                txt.append(fmt_row(f"{t}: {v}", s_))
        txt.append("")
    ok_ = lambda s_: s_ is not None and s_["n"] >= 100 and s_["lo"] > 0  # noqa: E731
    f = lambda s_: "—" if s_ is None else f"{s_['n']} · {s_['net']:+.1f} [{s_['lo']:+.1f}; {s_['hi']:+.1f}]"  # noqa: E731
    summ, tried = [], 0
    for t, vals in order:
        for v in vals:
            tried += 1
            ss = [res[(t, v, y)] for y in YEARS]
            two = ok_(ss[1]) and ok_(ss[2])
            three = two and ok_(ss[0])
            summ.append((min(x["lo"] if x else -1e9 for x in ss), f"{t}: {v}", two, three, ss))
    summ.sort(key=lambda x: -x[0])
    txt.append(f"### Candidate rule — prereg (2025 + 2026): {sum(1 for x in summ if x[2])} of {tried} pools; amendment (2024 + 2025 + 2026): "
               f"{sum(1 for x in summ if x[3])} of {tried}\n")
    txt.append("| pool | 2025 + 2026 | all three | 2024 n · net [95 %] | 2025 n · net [95 %] | 2026 n · net [95 %] |\n|---|---|---|---|---|---|")
    for _, name, two, three, ss in summ:
        txt.append(f"| {name} | {'YES' if two else 'no'} | {'YES' if three else 'no'} | {f(ss[0])} | {f(ss[1])} | {f(ss[2])} |")
    txt.append("\n### Per coin (≥ 5 trades in each year of the pair): share positive in both years vs shuffle (10 000)\n")
    txt.append("| pair | set | coins | positive 1st | positive 2nd | both observed | both by chance | p | rank corr. of coin means |\n|---|---|---|---|---|---|---|---|---|")
    for ya, yb in (("2025", "2026"), ("2024", "2025"), ("2024", "2026")):
        for name, sel in (("all", None), ("ranks 1–30", lambda r: r[6] <= 30), ("ranks 31–100", lambda r: 31 <= r[6] <= 100),
                          ("ranks 101–250", lambda r: 101 <= r[6] <= 250), ("ranks 251+", lambda r: r[6] >= 251)):
            c = coin_persistence(R, ya, yb, sel)
            if c is None:
                txt.append(f"| {ya}–{yb} | {name} | < 5 | | | | | | |")
                continue
            txt.append(f"| {ya}–{yb} | {name} | {c['coins']} | {100 * c['p25']:.0f} % | {100 * c['p26']:.0f} % | {100 * c['obs']:.0f} % | "
                       f"{100 * c['chance']:.0f} % | {c['p']:.3f} | {c['rho']:+.2f} |")
    s_ = "\n".join(txt) + "\n"
    open(out, "w").write(s_)
    print(s_)


# ---------------------------------------------------------------- 2024 (amendment PS-1323): archive bars

K24 = "/data/tk-975/crit3/k24"
K24_D0 = dt.date(2023, 10, 1)
Y24 = (dt.date(2024, 1, 1), dt.date(2024, 12, 11))


def load_k24(sym):
    """-> (m0, o, h, l, c, qv, ok) on a full minute grid from 01.10.2023, prices in 1e-8 units; None if no file."""
    f = f"{K24}/{sym}.npz"
    if not os.path.exists(f):
        return None
    a = np.load(f)
    m0 = T.aday(K24_D0) * T.D
    n = (T.aday(dt.date(2025, 1, 1)) - T.aday(K24_D0)) * T.D
    k = a["t"].astype(np.int64) - m0
    v = (k >= 0) & (k < n)
    cols = np.zeros((5, n))
    ok = np.zeros(n, bool)
    for j, key in enumerate(("o", "h", "l", "c", "qv")):
        # archive prices are float; x_events rounds levels to int, so prices go to 1e-8 units (as crit_bars)
        cols[j, k[v]] = np.round(a[key][v] * 1e8) if key != "qv" else a[key][v]
    ok[k[v]] = True
    ok &= cols[1] > 0
    return m0, cols[0], cols[1], cols[2], cols[3], cols[4], ok


def k24_syms():
    return sorted(os.path.basename(f)[:-4] for f in glob.glob(f"{K24}/*.npz"))


def cmd_ranks24(out):
    vol = {}
    for sym in k24_syms():
        x = load_k24(sym)
        m0, qv = x[0], x[5]
        vol[sym] = qv.reshape(-1, T.D).sum(1)
    a_base = T.aday(K24_D0)
    rows = []
    for mo in range(1, 13):
        a1 = T.aday(dt.date(2024, mo, 1)) - a_base
        tot = sorted(((float(v[max(0, a1 - 90):a1].sum()), s) for s, v in vol.items()), reverse=True)
        for r, (q, s_) in enumerate(tot, 1):
            if q > 0:
                rows.append((f"2024-{mo:02d}", r, s_, int(q)))
    with open(out, "w") as f:
        f.write("month,rank,sym,quote_volume_90d\n")
        for r in rows:
            f.write(",".join(map(str, r)) + "\n")


def cmd_bars24(sym, rankcsv, slipjson, out):
    sl = {int(k): v["mean"] for k, v in json.load(open(slipjson)).items()}
    ranks = ranks_of(rankcsv, sym)
    x = load_k24(sym)
    if x is None or not ranks:
        print(sym, "no data / ranks")
        return
    m0, o, h, l, c, _, ok = x
    n = len(o)
    m_lo, m_hi = T.aday(Y24[0]) * T.D - m0, (T.aday(Y24[1]) + 1) * T.D - m0
    ev = T.x_events(o, h, l, ok, m_lo, m_hi, W, AGE)[Z]
    rows, busy = [], {}
    for m, d, px, _ in sorted(ev):
        if m + HOLD_MIN >= n or m < 2:
            continue
        ms = (m0 + m) * 60_000
        rk = ranks.get(T.ym_of_ms(ms), 99_999)
        if not ok[m - 1:m + HOLD_MIN + 1].all() or c[m + HOLD_MIN] <= 0:
            continue
        lq = float(d * px)
        zq = lq - abs(lq) * Z / 1e4
        sp = (zq - d * o[m - 1]) / abs(zq) * 1e4
        if sp > CAP or ms < busy.get(d, -1):
            continue
        slip = 3.39 if rk <= 100 else sl[bucket_slip(rk)]
        qe = zq + abs(zq) * slip / 1e4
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
        busy[d] = ms + BUSY_MS
        rows.append((d, ms, (m0 + k_exit) * 60_000, kind, g, sp, rk, slip))
    np.save(f"{out}/{sym}.npy", np.array(rows, np.float64).reshape(-1, 8))
    print(sym, len(rows), flush=True)


def cmd_fund24(out):
    """data.binance.vision monthly fundingRate 2024 per k24 symbol -> {sym: [[ms, rate_e8], …]}."""
    import io
    import urllib.error
    import urllib.request
    import zipfile
    from concurrent.futures import ThreadPoolExecutor

    def one(job):
        sym, mo = job
        url = f"https://data.binance.vision/data/futures/um/monthly/fundingRate/{sym}/{sym}-fundingRate-2024-{mo:02d}.zip"
        for _ in range(4):
            try:
                with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "python-urllib"}), timeout=60) as r:
                    z = zipfile.ZipFile(io.BytesIO(r.read()))
                    lines = z.read(z.namelist()[0]).decode().strip().split("\n")
                    out_ = []
                    for ln in lines:
                        p = ln.split(",")
                        if p[0].isdigit():
                            out_.append([int(p[0]), int(round(float(p[-1]) * 1e8))])
                    return sym, out_
            except urllib.error.HTTPError as e:
                if e.code == 404:
                    return sym, []
            except Exception:  # noqa: BLE001
                pass
        return sym, []

    jobs = [(s, mo) for s in k24_syms() for mo in range(1, 13)]
    res = {}
    with ThreadPoolExecutor(8) as ex:
        for sym, x in ex.map(one, jobs):
            res.setdefault(sym, []).extend(x)
    res = {s: sorted(v) for s, v in res.items() if v}
    json.dump(res, open(out, "w"))
    print("symbols with funding", len(res), "of", len(k24_syms()))


def cmd_traits24(exinfo, fundjson, out):
    ex = {s["symbol"]: s for s in json.load(open(exinfo))["symbols"]}
    fund = json.load(open(fundjson))
    a_first = T.aday(K24_D0)
    res = {"coin": {}, "month": {}, "fund": fund}
    vol, ami = {}, {}
    for sym in k24_syms():
        x = load_k24(sym)
        m0, o, h, l, c, qv, ok = x
        e = ex.get(sym)
        tags = (e or {}).get("underlyingSubType") or []
        first_min = int(np.argmax(ok)) if ok.any() else None
        first = None if first_min is None else (m0 + first_min) // T.D
        if e and e.get("onboardDate"):
            lst = int(e["onboardDate"]) // DAY
        elif first is not None and first > a_first:
            lst = first
        else:
            lst = None
        res["coin"][sym] = dict(cat=next((t for t in tags if t in CATS), "other"), listed=lst)
        nd = len(o) // T.D
        close, rng = {}, {}
        for dd in range(nd):
            sl_ = slice(dd * T.D, (dd + 1) * T.D)
            okd = ok[sl_]
            if not okd.any():
                continue
            cc = c[sl_][okd]
            close[a_first + dd] = float(cc[-1])
            q = qv[sl_][okd]
            v = q > 0
            if v.any():
                rng[a_first + dd] = float(np.median((h[sl_][okd][v] - l[sl_][okd][v]) / cc[v] * 1e4 / (q[v] / 1e3)))
        for mo in range(1, 13):
            a = T.aday(dt.date(2024, mo, 1))
            key = f"2024-{mo:02d}"
            cs = [close[d] for d in range(a - 31, a) if d in close]
            if len(cs) >= 26:
                vol.setdefault(key, {})[sym] = float(np.diff(np.log(cs)).std())
            am = [rng[d] for d in range(a - 30, a) if d in rng]
            if len(am) >= 20:
                ami.setdefault(key, {})[sym] = float(np.median(am))
    for key in sorted(set(vol) | set(ami)):
        mm = {}
        for name, src in (("vol", vol.get(key, {})), ("depth", ami.get(key, {}))):
            if len(src) < 30:
                continue
            q1, q2 = np.quantile(list(src.values()), [1 / 3, 2 / 3])
            for s_, v in src.items():
                mm.setdefault(s_, {})[name] = 0 if v <= q1 else 1 if v <= q2 else 2
        res["month"][key] = mm
    json.dump(res, open(out, "w"))
    print("coins", len(res["coin"]), "months", len(res["month"]))


if __name__ == "__main__":
    c, a = sys.argv[1], sys.argv[2:]
    {"ranks": lambda: cmd_ranks(*a), "ticks": lambda: cmd_ticks(*a), "slip": lambda: cmd_slip(*a), "bars": lambda: cmd_bars(*a),
     "traits": lambda: cmd_traits(*a), "report": lambda: cmd_report(*a), "ranks24": lambda: cmd_ranks24(*a),
     "bars24": lambda: cmd_bars24(*a), "fund24": lambda: cmd_fund24(*a), "traits24": lambda: cmd_traits24(*a)}[c]()
