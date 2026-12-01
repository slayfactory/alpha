"""TK-827: mechanism on the tape - do short moves stop at round numbers / levels, and do passed ones hold (vs shifted grid).
No P&L of variants. Writes /data/p42-tk827/tk827.sqlite. Run on srv: python3 mech.py"""
import os, sys, sqlite3, csv, math, random, datetime as dt
from multiprocessing import Pool
import numpy as np
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk816"))
from tape import Tape

OUT = "/data/p42-tk827"; DB = f"{OUT}/tk827.sqlite"
L824 = "/data/p42-tk824/tk824.sqlite"; L822 = "/data/p42-tk822/tk822.sqlite"; BASE = "/data/p42-tk822/base"
MIN = 60_000
GRIDS = {
    "g125": [1, 2, 5],
    "g12255": [1, 1.5, 2, 2.5, 5],
    "gd1": list(range(1, 10)),
    "gd2h": [x / 2 for x in range(2, 20)],          # 1.0,1.5,...,9.5
    "gd2": [x / 10 for x in range(10, 100)],        # 1.0,1.1,...,9.9 (two significant digits)
}
SHIFTS = [i / 10 for i in range(1, 10)]          # grid point R -> R + f*(next-R)
LSHIFTS = [-0.02, -0.015, -0.01, -0.005, 0.005, 0.01, 0.015, 0.02]   # level x (1+s)
BANDS = [(-0.001, 0.0), (0.0, 0.001), (0.001, 0.003), (0.003, 0.006)]  # (L-R)/R; >=0: low stopped in front of (above) R
EPS = 0.0005                                     # crossing: px <= R*(1-EPS)
XS = [0.0, 0.001, 0.003]; TS = [5, 15, 60]
FRONT = 0.001; YS = [0.003, 0.005, 0.01]           # approach race: band R..R(1+FRONT); stall = up y before down y


def grid_pts(name, lo, hi, f=0.0):
    out = []
    ms = GRIDS[name]
    for k in range(int(math.floor(math.log10(lo))) - 1, int(math.ceil(math.log10(hi))) + 1):
        b = 10.0 ** k
        for i, m in enumerate(ms):
            r = m * b
            nxt = (ms[i + 1] * b) if i + 1 < len(ms) else ms[0] * b * 10
            p = r + f * (nxt - r)
            if lo <= p <= hi:
                out.append(p)
    return out


def bands_hit(L, pts):
    return [int(any(a <= (L - R) / R < b for R in pts)) for a, b in BANDS]


def crossings(t, p, t0, e, pts):
    """each R < e crossed (px <= R(1-EPS)) within 60 min of t0 -> [x][T] returned to >= R(1+x) within T min of crossing."""
    out = []
    w = t <= t0 + 60 * MIN
    for R in pts:
        if R >= e * (1 - EPS):
            continue
        idx = np.nonzero(w & (p <= R * (1 - EPS)))[0]
        if len(idx) == 0:
            continue
        i = idx[0]; tc = t[i]
        rr = []
        for x in XS:
            j = np.nonzero(p[i:] >= R * (1 + x))[0]
            dtm = (t[i + j[0]] - tc) if len(j) else None
            rr.append([int(dtm is not None and dtm <= T * MIN) for T in TS])
        out.append(rr)
    return out


def approach(t, p, t0, e, pts):
    """each R < e whose front band (p <= R(1+FRONT)) is reached within 60 min of t0: per y -> 1 stall (up to R(1+FRONT)(1+y) first),
    0 continue (down to R(1-y) first), None unresolved within 60 min of the approach."""
    out = []
    w = t <= t0 + 60 * MIN
    for R in pts:
        top = R * (1 + FRONT)
        if top >= e * (1 - EPS):
            continue
        idx = np.nonzero(w & (p <= top))[0]
        if len(idx) == 0:
            continue
        i = idx[0]; ta = t[i]
        q = p[i:]; tt = t[i:] <= ta + 60 * MIN
        rr = []
        for y in YS:
            dn = np.nonzero(tt & (q <= R * (1 - y)))[0]; up = np.nonzero(tt & (q >= top * (1 + y)))[0]
            a = dn[0] if len(dn) else None; b = up[0] if len(up) else None
            rr.append(None if a is None and b is None else int(a is None or (b is not None and b < a)))
        out.append(rr)
    return out


def work(job):
    sym, rows = job
    tp = Tape(sym, keep=3)
    res = []
    for r in rows:
        t0, e, t_exit = r["t0"], r["e"], r["t_exit"]
        t, p, _, _ = tp.span(t0, t0 + 120 * MIN)
        if len(t) < 10:
            continue
        p = p.astype(np.float64) / 1e8
        ef = e / 1e8
        life = t <= max(t_exit, t0)
        lows = {"life": p[life].min() if life.any() else p[0],
                "m15": p[t <= t0 + 15 * MIN].min(), "m60": p[t <= t0 + 60 * MIN].min()}
        lo, hi = p.min() * 0.97, max(ef, p.max()) * 1.03
        sets = []
        for g in GRIDS:
            sets.append((g, "act", grid_pts(g, lo, hi)))
            for f in SHIFTS:
                sets.append((g, f"s{f:.1f}", grid_pts(g, lo, hi, f)))
        lv = [x / 1e8 for x in r["levels"] if x / 1e8 < ef * (1 - EPS)]
        if lv:
            sets.append(("lvl", "act", lv))
            for s in LSHIFTS:
                sets.append(("lvl", f"s{s:+.3f}", [x * (1 + s) for x in lv if x * (1 + s) < ef * (1 - EPS)]))
        recs = []
        for g, v, pts in sets:
            for wn, L in lows.items():
                recs.append(("a", g, v, wn, bands_hit(L, pts), None))
            recs.append(("b", g, v, "m60", None, crossings(t, p, t0, ef, pts)))
            recs.append(("c", g, v, "m60", None, approach(t, p, t0, ef, pts)))
        res.append((r["set"], r["period"], r["day"], recs))
    return res


def load():
    c = sqlite3.connect(L824)
    off = dict(c.execute("select win, min(sig_ms_ep-sig_ms) from trades group by win"))
    lv = {}
    for w in off:
        fn = f"{BASE}/{w}/r2/short-setup.csv"
        if not os.path.exists(fn):
            continue
        for row in csv.DictReader(open(fn)):
            if row["role"] in ("next", "other"):
                lv.setdefault((w, row["sym"], int(row["sig_ms"])), set()).add(int(row["px_e8"]))
    jobs = []
    for w, sym, sig, ent, ex, e, per, day in c.execute(
            "select win,sym,sig_ms,entry_abs,trade_exit_abs,e,period,day from lots where lot=1"):
        jobs.append(dict(set="r2", sym=sym, t0=ent, t_exit=ex, e=e, period=per, day=day,
                         levels=sorted(lv.get((w, sym, sig), ()))))
    n_lv = sum(1 for j in jobs if j["levels"])
    c2 = sqlite3.connect(L822)
    nl = c2.execute("select win,sym,sig_ms,p_e8,exit_abs,period from nulls_entries where traded=1 and side='short'").fetchall()
    rnd = random.Random(827)
    A = [x for x in nl if x[5] == "A"]; B = [x for x in nl if x[5] == "B"]
    for w, sym, sig, pe, ex, per in rnd.sample(A, min(1500, len(A))) + B:
        t0 = sig + off[w]
        day = dt.datetime.fromtimestamp(t0 / 1000, dt.timezone.utc).date().isoformat()
        jobs.append(dict(set="null", sym=sym, t0=t0, t_exit=int(ex), e=pe, period=per, day=day, levels=[]))
    print("r2 trades", sum(j["set"] == "r2" for j in jobs), "with levels", n_lv,
          "nulls", sum(j["set"] == "null" for j in jobs), flush=True)
    by = {}
    for j in jobs:
        by.setdefault(j["sym"], []).append(j)
    for s in by:
        by[s].sort(key=lambda j: j["t0"])
    return list(by.items())


def boot(day_act, day_nul, n=2000, seed=827):
    """day -> [hits, n]; share difference act - shifted, 95 % CI by day bootstrap."""
    days = sorted(day_act)
    a = np.array([day_act[d][0] for d in days], float); an = np.array([day_act[d][1] for d in days], float)
    b = np.array([day_nul[d][0] for d in days], float); bn = np.array([day_nul[d][1] for d in days], float)
    est = a.sum() / max(an.sum(), 1) - b.sum() / max(bn.sum(), 1)
    rng = np.random.default_rng(seed); ds = []
    for _ in range(n):
        k = rng.integers(0, len(days), len(days))
        ds.append(a[k].sum() / max(an[k].sum(), 1) - b[k].sum() / max(bn[k].sum(), 1))
    return est, float(np.percentile(ds, 2.5)), float(np.percentile(ds, 97.5))


def main():
    os.makedirs(OUT, exist_ok=True)
    jobs = load()
    with Pool(int(os.environ.get("NPROC", "6"))) as pool:
        res = [x for part in pool.imap_unordered(work, jobs, chunksize=2) for x in part]
    print("observed", len(res), flush=True)
    A = {}; Bc = {}; Cc = {}
    for st, per, day, recs in res:
        for kind, g, v, wn, bh, cr in recs:
            vk = "act" if v == "act" else "sh"
            if kind == "a":
                for bi, h in enumerate(bh):
                    d = A.setdefault((st, per, g, wn, bi, vk), {}).setdefault(day, [0.0, 0.0])
                    d[0] += h; d[1] += 1
            elif kind == "c":
                for rr in cr:
                    for yi, z in enumerate(rr):
                        if z is None:
                            continue
                        d = Cc.setdefault((st, per, g, yi, vk), {}).setdefault(day, [0.0, 0.0])
                        d[0] += z; d[1] += 1
            else:
                for rr in cr:
                    for xi in range(len(XS)):
                        for ti in range(len(TS)):
                            d = Bc.setdefault((st, per, g, xi, ti, vk), {}).setdefault(day, [0.0, 0.0])
                            d[0] += rr[xi][ti]; d[1] += 1
    con = sqlite3.connect(DB)
    con.execute("drop table if exists mech_stop"); con.execute("drop table if exists mech_hold")
    con.execute("create table mech_stop (sett TEXT, period TEXT, grid TEXT, win TEXT, band TEXT, obs INTEGER, days INTEGER, share_act REAL, share_shift REAL, diff REAL, ci_lo REAL, ci_hi REAL)")
    con.execute("create table mech_hold (sett TEXT, period TEXT, grid TEXT, x_pct REAL, t_min INTEGER, cross_act INTEGER, cross_shift_per_grid REAL, days INTEGER, ret_act REAL, ret_shift REAL, diff REAL, ci_lo REAL, ci_hi REAL)")
    for (st, per, g, wn, bi, vk), dd in A.items():
        if vk != "act":
            continue
        sh = A.get((st, per, g, wn, bi, "sh"), {})
        da = {d: dd[d] for d in dd if d in sh}
        if not da:
            continue
        est, lo, hi = boot(da, sh)
        an = sum(v[1] for v in da.values()); ah = sum(v[0] for v in da.values())
        bn = sum(sh[d][1] for d in da); bh = sum(sh[d][0] for d in da)
        a, b = BANDS[bi]
        con.execute("insert into mech_stop values (?,?,?,?,?,?,?,?,?,?,?,?)",
                    (st, per, g, wn, f"[{a*100:+.1f};{b*100:+.1f})%", int(an), len(da), ah / an, bh / bn, est, lo, hi))
    nsh = {"lvl": len(LSHIFTS)}
    for (st, per, g, xi, ti, vk), dd in Bc.items():
        if vk != "act":
            continue
        sh = Bc.get((st, per, g, xi, ti, "sh"), {})
        da = {d: dd[d] for d in dd if d in sh}
        if not da:
            continue
        est, lo, hi = boot(da, sh)
        an = sum(v[1] for v in da.values()); ah = sum(v[0] for v in da.values())
        bn = sum(sh[d][1] for d in da); bh = sum(sh[d][0] for d in da)
        con.execute("insert into mech_hold values (?,?,?,?,?,?,?,?,?,?,?,?,?)",
                    (st, per, g, XS[xi] * 100, TS[ti], int(an), bn / nsh.get(g, len(SHIFTS)), len(da), ah / an, bh / bn, est, lo, hi))
    con.execute("drop table if exists mech_stall")
    con.execute("create table mech_stall (sett TEXT, period TEXT, grid TEXT, y_pct REAL, approach_act INTEGER, approach_shift_per_grid REAL, days INTEGER, stall_act REAL, stall_shift REAL, diff REAL, ci_lo REAL, ci_hi REAL)")
    for (st, per, g, yi, vk), dd in Cc.items():
        if vk != "act":
            continue
        sh = Cc.get((st, per, g, yi, "sh"), {})
        da = {d: dd[d] for d in dd if d in sh}
        if not da:
            continue
        est, lo, hi = boot(da, sh)
        an = sum(v[1] for v in da.values()); ah = sum(v[0] for v in da.values())
        bn = sum(sh[d][1] for d in da); bh = sum(sh[d][0] for d in da)
        con.execute("insert into mech_stall values (?,?,?,?,?,?,?,?,?,?,?,?)",
                    (st, per, g, YS[yi] * 100, int(an), bn / nsh.get(g, len(SHIFTS)), len(da), ah / an, bh / bn, est, lo, hi))
    con.commit()
    print("done", flush=True)


if __name__ == "__main__":
    main()
