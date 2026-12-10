#!/usr/bin/env python3
"""TK-977 step-1 read (prereg `kb/task/TK-977/prereg.md`, Chronicle PS-1325; rewritten per Fable review 3): net money per row × hold ×
year × month, the 4 cells, baselines a / b / c, the cross-year hold choice and the verdict rule — on the full set and the gap-clean
subset, main population and (if needed) the causal one, each with its own accept set, CIs, differences, top-3 and null.

  python3 read.py <out dir>      → <out>/read.md, <out>/read.json, <out>/trades.npz

Gates (refuse to read): a coin-day with scores and no fill file (other than «no store», listed); realised Ea fired episodes off E by
> 10 % in a month; exits with nothing to price (flag 2) > 0,1 % of a taken row × hold × year.
Compact load: per fill file the nets are computed in float32 and only entries valid at the 4-ms 2 500 $ entry are kept (drops counted
first); no-wall candidates are kept as ≤ 200 rows per coin-day × side × (10-s, 1-s) cell with the true count as the weight (a draw =
coin-day ∝ count, then uniform inside = uniform over the pool).
"""
import glob
import json
import os
import sys
import zlib

import numpy as np
from numba import njit, prange

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from run import FEE, HOLDS, ROWS, SIZES  # noqa: E402

SMALL = -15.0
WALL_MIN = 5.0 * SIZES[0]
NDRAW = 400
NBOOT = 2000
Z_CONF = 0.05 / 4
CAP = 200
B10 = np.array([-10.0, -3.0, 0.0, 3.0, 10.0, 30.0])
B1 = np.array([-1.0, 1.0])
HN = ["2s", "10s", "60s", "300s", "1800s"]
NH = len(HN)
CELLS = ["eaten", "pulled", "other", "held"]
YEARS = ("2025", "2026")
REASONS = ("no_cover", "beyond", "wall_lt5x", "entry_fail")
NOT_TESTED = ["maker entries", "other exits (take / trail / out when the wall is not eaten in 2 s)", "θ other than the top 2 %", "K > 3",
              "the 4 cells and the wall-size split (false-negative check)", "step-2 money model"]


class Refuse(Exception):
    pass


# ---------------------------------------------------------------- nets
def net_of(dirn, ent, ex):
    r = ex / ent
    return (np.where(dirn == 1, (r - 1) * 1e4, (1 - r) * 1e4) - FEE).astype(np.float32)


def worse(dirn, a, b, entry):
    """the worse price for us of two fills: buy → higher, sell → lower (entry dirn; the exit side is −dirn)."""
    buy = (dirn == 1) if entry else (dirn == -1)
    return np.where(buy, np.fmax(a, b), np.fmin(a, b))


# ---------------------------------------------------------------- compact load
def bins(s10, s1):
    return np.searchsorted(B10, s10), np.digitize(s1, B1)


def load(out):
    """→ T (valid entries, compact), C (no-wall candidate subsets), drops, dirty census inputs, coin / day code books."""
    files = sorted(glob.glob(f"{out}/f/*/*.npz"))
    coins = sorted({os.path.basename(os.path.dirname(p)) for p in files})
    cix = {c: i for i, c in enumerate(coins)}
    T, C = [], []
    drops = {}
    nidx = 0
    for nfile, p in enumerate(files):
        sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
        z = np.load(p)
        row, dk, dirty = z["row"].astype(np.int8), z["dk"], z["dirty"].astype(bool)
        n = len(row)
        ent, ex, exalt = z["ent"], z["ex"], z["exalt"]
        beyond = np.isin(row, (1, 2, 4)) & (dk < 0)
        wall_ok = z["zl_dec"] >= WALL_MIN
        e4 = np.isfinite(ent[:, 0, 0])
        cov = z["cov"].astype(bool)
        # Bc (row 2) sits right after its B entry (row 1): it takes B's validity
        ib = np.flatnonzero(row == 2)
        assert (row[ib - 1] == 1).all() and (z["tau"][ib - 1] == z["tau"][ib]).all() and (z["ep"][ib - 1] == z["ep"][ib]).all()
        reason = np.full(n, -1, np.int8)
        reason[~cov] = 0
        reason[(reason < 0) & beyond] = 1
        reason[(reason < 0) & ~wall_ok] = 2
        reason[(reason < 0) & (z["far"] | ~e4)] = 3
        reason[ib] = reason[ib - 1]
        mo = day[:7]
        for ri in range(len(ROWS)):
            for dflag in (0, 1):
                k = (row == ri) & (dirty == bool(dflag))
                if not k.any():
                    continue
                d = drops.setdefault((ROWS[ri], mo, dflag), dict(entries=0, valid=0, **{r: 0 for r in REASONS}))
                d["entries"] += int(k.sum())
                d["valid"] += int((k & (reason < 0)).sum())
                for j, r in enumerate(REASONS):
                    d[r] += int((k & (reason == j)).sum())
        keep = reason < 0
        kk = np.flatnonzero(keep)
        newi = np.full(n, -1, np.int64)
        newi[kk] = nidx + np.arange(len(kk))
        pair = np.full(len(kk), -1, np.int64)
        isbc = row[kk] == 2
        pair[isbc] = newi[kk[isbc] - 1]
        assert (pair[isbc] >= 0).all()
        nidx += len(kk)
        dirn = z["dirn"][kk].astype(np.int8)
        dn = dirn[:, None]
        ent_k, ex_k = ent[kk], ex[kk]
        net4 = net_of(dn, ent_k[:, 0, 0][:, None], ex_k[:, 0, :, 0])
        net4s = net_of(dn, ent_k[:, 0, 1][:, None], ex_k[:, 0, :, 1])
        net200 = net_of(dn, ent_k[:, 1, 0][:, None], ex_k[:, 1, :, 0])
        enb = worse(dirn, ent_k[:, 0, 0], ent_k[:, 2, 0], True)
        xnb = worse(dn, ex_k[:, 0, :, 0], ex_k[:, 2, :, 0], False)
        netnb = net_of(dn, enb[:, None], xnb)
        neta = net_of(dn, ent_k[:, 0, 0][:, None], exalt[kk][:, 0, :, 0])
        T.append(dict(coin=np.full(len(kk), cix[sym], np.int32), day=np.full(len(kk), np.datetime64(day, "D").astype(np.int64), np.int32),
                      row=row[kk], ep=z["ep"][kk], tau=z["tau"][kk], side=z["side"][kk].astype(np.int8), dirn=dirn,
                      dirty=dirty[kk], clean=z["clean"][kk].astype(bool), wsize=z["wsize"][kk].astype(np.float32),
                      spd10=z["spd10"][kk].astype(np.float32), spd1=z["spd1"][kk].astype(np.float32), gap=z["gap"][kk].astype(np.int64),
                      t10e=z["t10e"][kk], why=z["why"][kk].astype(np.int8), tend=z["tend"][kk], cell=z["cell"][kk].astype(np.int8),
                      t_exit=z["t_exit"][kk], by_model=z["by_model"][kk], exfl=z["exfl"][kk][:, 0, :, 0].astype(np.int8),
                      exfar=z["exfar"][kk], net4=net4, net4s=net4s, net200=net200, netnb=netnb, neta=neta, pair=pair,
                      e200=np.isfinite(ent_k[:, 1, 0]), enb=np.isfinite(ent_k[:, 2, 0])))
        # no-wall candidates: ≤ CAP rows per side × cell, weight = true count / kept
        rng = np.random.default_rng(zlib.crc32(f"{sym}|{day}|977".encode()))
        moc = (np.datetime64(day, "M").astype(np.int64))
        for sd in (0, 1):
            sg = -1.0 if sd == 0 else 1.0
            s10, s1 = sg * z["n_d10"].astype(np.float64), sg * z["n_d1"].astype(np.float64)
            nw = z["n_long"] if sd == 1 else z["n_short"]  # with the eaters: buy into an ask wall, sell into a bid wall
            nbn = z["n_short"] if sd == 1 else z["n_long"]
            ok = z["n_free"][:, sd] & np.isfinite(s10) & np.isfinite(s1) & np.isfinite(nw).all(1) & np.isfinite(nbn).all(1)
            idx = np.flatnonzero(ok)
            if not len(idx):
                continue
            b10, b1 = bins(s10[idx], s1[idx])
            cellc = b10 * 3 + b1
            o = np.lexsort((rng.random(len(idx)), cellc))
            cs = cellc[o]
            st = np.r_[0, np.flatnonzero(cs[1:] != cs[:-1]) + 1]
            cnt = np.diff(np.r_[st, len(cs)])
            rank = np.arange(len(cs)) - np.repeat(st, cnt)
            sel = rank < CAP
            j = idx[o[sel]]
            m = len(j)
            C.append(dict(coin=np.full(m, cix[sym], np.int32), mo=np.full(m, moc, np.int32), side=np.full(m, sd, np.int8),
                          b10=b10[o[sel]].astype(np.int8), b1=b1[o[sel]].astype(np.int8), cd=np.full(m, nfile, np.int32),
                          cnt=np.repeat(cnt, cnt)[sel].astype(np.int64), a10=np.abs(s10[j]).astype(np.float32),
                          a1=np.abs(s1[j]).astype(np.float32), val=np.stack([nw[j], nbn[j]], 1).astype(np.float32)))
    cat = lambda L: {k: np.concatenate([x[k] for x in L]) for k in L[0]}  # noqa: E731
    T = cat(T)
    T["yr"] = T["day"].astype("datetime64[D]").astype("datetime64[Y]").astype(str)
    T["mo"] = T["day"].astype("datetime64[D]").astype("datetime64[M]").astype(np.int64).astype(np.int32)
    return T, cat(C), drops, coins


def mo_name(m):
    return str(np.datetime64(int(m), "M"))


def day_name(d):
    return str(np.datetime64(int(d), "D"))


# ---------------------------------------------------------------- gates
def gate_missing(out):
    have = {(os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]) for p in glob.glob(f"{out}/f/*/*.npz")}
    want = {(os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]) for p in glob.glob(f"{out}/s/*/*.npz")}
    st = {}
    if os.path.exists(f"{out}/fill.jsonl"):
        for line in open(f"{out}/fill.jsonl"):
            r = json.loads(line)
            st[(r["sym"], r["day"])] = r["status"]
    miss = sorted(want - have)
    nostore = [k for k in miss if st.get(k) == "no store"]
    other = [(k, st.get(k, "no log")) for k in miss if st.get(k) != "no store"]
    if other:
        raise Refuse(f"{len(other)} coin-days with scores have no fill file: {other[:20]}")
    return dict(scored=len(want), filled=len(have), no_store=len(nostore), no_store_list=[f"{a} {b}" for a, b in nostore])


def gate_ea(drops):
    """realised fired episodes per month, main population (all entries before validity): Ea within 10 % of E."""
    res, bad = {}, []
    for mo in sorted({k[1] for k in drops}):
        ne = drops.get(("E", mo, 0), {}).get("entries", 0)
        na = drops.get(("Ea", mo, 0), {}).get("entries", 0)
        ok = abs(na - ne) <= 0.1 * max(ne, 1)
        res[mo] = dict(E=ne, Ea=na, ok=bool(ok))
        if not ok:
            bad.append(mo)
    if bad:
        raise Refuse(f"Ea fired episodes off E by > 10 % in {bad}: {[res[m] for m in bad]}")
    return res


# ---------------------------------------------------------------- one position per coin-day per row per hold
@njit(cache=True)
def _accept(o, grp, arr, t_exit, valid, out):
    last = np.full(t_exit.shape[1], -1, np.int64)
    prev = -1
    for j in range(o.shape[0]):
        i = o[j]
        if grp[i] != prev:
            prev = grp[i]
            last[:] = -1
        if not valid[i]:
            continue
        for h in range(t_exit.shape[1]):
            if arr[i] >= last[h]:
                out[i, h] = True
                last[h] = t_exit[i, h]


def accept(T, valid):
    """rows E, B, Ea, Ba, K: an entry is taken iff its 4-ms arrival ≥ the exit arrival of the previous taken trade of that row on that
    coin-day; Bc = exactly B's taken set."""
    n = len(T["row"])
    acc = np.zeros((n, NH), np.bool_)
    v = valid & (T["row"] != 2)
    grp = (T["coin"].astype(np.int64) * 100_000 + T["day"]) * 8 + T["row"]
    o = np.lexsort((T["tau"], grp))
    _accept(o, grp, T["tau"] + 4, T["t_exit"], v, acc)
    ib = np.flatnonzero(T["row"] == 2)
    acc[ib] = acc[T["pair"][ib]]
    return acc


@njit(cache=True)
def _runs(flag, key):
    best = 0
    cur = 0
    for i in range(flag.shape[0]):
        if i == 0 or key[i] != key[i - 1]:
            cur = 0
        cur = cur + 1 if flag[i] else 0
        best = max(best, cur)
    return best


# ---------------------------------------------------------------- statistics
def boot_mean(net, cday, rng, q=(0.025, 0.975), n=NBOOT):
    ud, inv = np.unique(cday, return_inverse=True)
    s_, c_ = np.bincount(inv, net), np.bincount(inv)
    k = rng.integers(0, len(ud), (n, len(ud)))
    bs = s_[k].sum(1) / np.maximum(c_[k].sum(1), 1)
    return [float(np.quantile(bs, x)) for x in q]


def boot_diff(a_net, a_day, b_net, b_day, rng, n=NBOOT):
    """difference of means, calendar days resampled jointly; 95 %."""
    ud = np.unique(np.r_[a_day, b_day])
    ia, ib = np.searchsorted(ud, a_day), np.searchsorted(ud, b_day)
    sa, ca = np.bincount(ia, a_net, len(ud)), np.bincount(ia, None, len(ud))
    sb, cb = np.bincount(ib, b_net, len(ud)), np.bincount(ib, None, len(ud))
    k = rng.integers(0, len(ud), (n, len(ud)))
    d = sa[k].sum(1) / np.maximum(ca[k].sum(1), 1) - sb[k].sum(1) / np.maximum(cb[k].sum(1), 1)
    return [float(np.quantile(d, 0.025)), float(np.quantile(d, 0.975))]


def stats(net, coin=None, tau=None):
    net = np.asarray(net, np.float64)
    n = len(net)
    if n == 0:
        return dict(n=0)
    usd = net * SIZES[0] / 1e4
    w, sm, st = net > 0, (net <= 0) & (net >= SMALL), net < SMALL
    lw = net[w].mean() if w.any() else np.nan
    ll = net[~w].mean() if (~w).any() else np.nan
    r = dict(n=int(n), mean=float(net.mean()), usd=float(usd.sum()), wr=float(w.mean()),
             rr=float(lw / abs(ll)) if ll == ll and ll != 0 and lw == lw else None, wins_n=int(w.sum()), wins_usd=float(usd[w].sum()),
             small_n=int(sm.sum()), small_usd=float(usd[sm].sum()), stops_n=int(st.sum()), stops_usd=float(usd[st].sum()))
    if coin is not None:
        o = np.lexsort((tau, coin))
        r["max_stops_row"] = int(_runs(st[o], coin[o]))
        r["max_minus_row"] = int(_runs(~w[o], coin[o]))
    return r


def mean_or_none(x):
    x = x[np.isfinite(x)]
    return (float(x.mean()), int(len(x))) if len(x) else (None, 0)


class Ctx:
    """one evaluation: the entries T, a taken set acc [n, NH], the net used for the headline (main 4-ms 2 500 $, or the G2 alt)."""

    def __init__(self, T, acc, net, coins, sub):
        self.T, self.acc, self.net, self.coins = T, acc & sub[:, None], net, coins
        self.fin = np.isfinite(net)

    def mask(self, ri, hi, y):
        T = self.T
        return (T["row"] == ri) & self.acc[:, hi] & (T["yr"] == y)


def table(X, rng):
    T, net, coins = X.T, X.net, X.coins
    out = {}
    for ri, rn in enumerate(ROWS):
        rr = {}
        for hi, hn in enumerate(HN):
            h = {}
            for y in YEARS:
                k0_ = X.mask(ri, hi, y)
                k = k0_ & X.fin[:, hi]
                v = net[k, hi].astype(np.float64)
                s = stats(v, T["coin"][k], T["tau"][k])
                s["taken"] = int(k0_.sum())
                s["exit_nothing_to_price"] = int((k0_ & ~X.fin[:, hi]).sum())
                s["exit_nothing_share"] = s["exit_nothing_to_price"] / max(s["taken"], 1)
                if not s["n"]:
                    h[y] = s
                    continue
                cd = T["day"][k]
                s["ci95"] = boot_mean(v, cd, rng)
                s["usd500"] = float(np.nansum(T["net4s"][k, hi].astype(np.float64)) * SIZES[1] / 1e4)
                s["n500"] = int(np.isfinite(T["net4s"][k, hi]).sum())
                s["mean_200ms"], s["n_200ms"] = mean_or_none(T["net200"][k, hi].astype(np.float64))
                s["mean_nb"], s["n_nb"] = mean_or_none(T["netnb"][k, hi].astype(np.float64))
                fl = T["exfl"][k, hi]
                s["exit_fail"] = int(((fl == 1) | (fl == 3)).sum())
                s["exit_fail_crossed"] = int((fl == 3).sum())
                s["exit_fail_share"] = s["exit_fail"] / s["n"]
                s["exit_far"] = int(T["exfar"][k, hi].sum())
                s["by_model_exit"] = int(T["by_model"][k, hi].sum())
                mos, mpos, mpos200 = {}, 0, 0
                for mm in np.unique(T["mo"][k]):
                    km = k & (T["mo"] == mm)
                    st_ = stats(net[km, hi])
                    st_["mean_200ms"], st_["n_200ms"] = mean_or_none(T["net200"][km, hi].astype(np.float64))
                    mos[mo_name(mm)] = st_
                    mpos += st_["mean"] > 0
                    mpos200 += (st_["mean_200ms"] or -1) > 0
                s["months"] = mos
                s["months_pos"] = [int(mpos), len(mos)]
                s["months_pos_200ms"] = [int(mpos200), len(mos)]
                us = v * SIZES[0] / 1e4
                for nm, keyv, namer in (("wo_top3_coins", T["coin"][k], lambda c: coins[c]), ("wo_top3_days", cd, day_name)):
                    u, inv = np.unique(keyv, return_inverse=True)
                    top = np.argsort(np.bincount(inv, us))[::-1][:3]
                    kk = ~np.isin(inv, top)
                    s[nm] = dict(mean=float(v[kk].mean()) if kk.any() else None, top=[namer(u[t]) for t in top])
                cl = T["cell"][k]
                s["cells"] = {c: stats(v[cl == ci]) for ci, c in enumerate(CELLS)}
                if rn in ("B", "Bc", "Ba"):
                    tx = T["t_exit"][k, hi]
                    gone = (T["t10e"][k] <= tx) | (T["tend"][k] <= tx)  # any end of the episode ≤ the exit arrival
                    s["exit_wall"] = dict(gone=stats(v[gone]), standing=stats(v[~gone]))
                    s["cells_x_exit_wall"] = {f"{c} / {g}": stats(v[(cl == ci) & (gone == gg)]) for ci, c in enumerate(CELLS)
                                              for g, gg in (("gone", True), ("standing", False))}
                s["sides"] = {sn: stats(v[T["side"][k] == si]) for si, sn in enumerate(("bid", "ask"))}
                ws = T["wsize"][k]
                s["wsize"] = {nm: stats(v[(ws >= a) & (ws < b)]) for nm, a, b in (("3-5", 0, 5), ("5-10", 5, 10), (">10", 10, np.inf))}
                o = np.argsort(us)
                kc, kt = T["coin"][k], T["tau"][k]
                lst = lambda ii: [(coins[kc[i]], day_name(cd[i]), int(kt[i]), float(v[i])) for i in ii]  # noqa: E731
                s["top_stops"] = lst(o[:10])
                s["top_wins"] = lst(o[::-1][:10])
                h[y] = s
            rr[hn] = h
        out[rn] = rr
    return out


def diffs(X, rng):
    T, net = X.T, X.net
    out = {}
    for hi, hn in enumerate(HN):
        for y in YEARS:
            for a, b in (("E", "Ea"), ("B", "Ba")):
                ka = X.mask(ROWS.index(a), hi, y) & X.fin[:, hi]
                kb = X.mask(ROWS.index(b), hi, y) & X.fin[:, hi]
                if ka.any() and kb.any():
                    out[f"{a}-{b} {hn} {y}"] = dict(diff=float(net[ka, hi].mean() - net[kb, hi].mean()), na=int(ka.sum()), nb=int(kb.sum()),
                                                     ci95=boot_diff(net[ka, hi].astype(np.float64), T["day"][ka],
                                                                    net[kb, hi].astype(np.float64), T["day"][kb], rng))
            ib = np.flatnonzero(X.mask(1, hi, y) & X.fin[:, hi])
            jc = np.flatnonzero((T["row"] == 2) & X.acc[:, hi])
            pc = np.full(len(T["row"]), -1, np.int64)
            pc[T["pair"][jc]] = jc
            ib = ib[(pc[ib] >= 0)]
            ib = ib[X.fin[pc[ib], hi]]
            if len(ib):
                d = (net[ib, hi] - net[pc[ib], hi]).astype(np.float64)
                out[f"B-Bc {hn} {y}"] = dict(diff=float(d.mean()), n=int(len(ib)), ci95=boot_mean(d, T["day"][ib], rng))
    return out


# ---------------------------------------------------------------- null b (grouped once, reused across rows / holds / years)
class Pools:
    """no-wall candidates as segments (one coin-day × side × (10-s, 1-s) cell = a contiguous block of ≤ CAP rows of C, weight = its
    true count); a pool = the segments of one (coin, month, side, cell) — level 0 — or (coin, side, cell) over all months — level 1
    (fallback). A draw: a segment ∝ its count, then a row uniform inside = uniform over all candidates of the pool."""

    def __init__(self, C):
        self.C = C
        n = len(C["cd"])
        brk = np.r_[True, (C["cd"][1:] != C["cd"][:-1]) | (C["side"][1:] != C["side"][:-1]) | (C["b10"][1:] != C["b10"][:-1]) |
                    (C["b1"][1:] != C["b1"][:-1])] if n else np.zeros(0, bool)
        sst = np.flatnonzero(brk)
        self.sst = sst.astype(np.int64)
        self.sln = np.diff(np.r_[sst, n]).astype(np.int64)
        sw = C["cnt"][sst].astype(np.float64)
        g = {k: C[k][sst] for k in ("coin", "mo", "side", "b10", "b1")}
        self.keys, segs, pst, pen, cw = [], [], [], [], []
        off = 0
        for L in (0, 1):
            k = self.key(g["coin"], g["mo"] if L == 0 else np.full(len(sst), -1), g["side"], g["b10"], g["b1"])
            o = np.argsort(k, kind="stable")
            ks = k[o]
            u, st = np.unique(ks, return_index=True)
            en = np.r_[st[1:], len(ks)]
            c = np.cumsum(sw[o])
            base = np.repeat(np.r_[0.0, c[en[:-1] - 1]] if len(en) else np.zeros(0), en - st)
            self.keys.append(u)
            segs.append(o)
            cw.append(c - base)  # cumulative weight inside the pool (inclusive)
            pst.append(st + off)
            pen.append(en + off)
            off += len(o)
        self.seg = np.concatenate(segs).astype(np.int64)
        self.cw = np.concatenate(cw)
        self.pst = np.concatenate(pst).astype(np.int64)
        self.pen = np.concatenate(pen).astype(np.int64)
        self.n0 = len(self.keys[0])

    @staticmethod
    def key(coin, mo, side, b10, b1):
        return ((((coin.astype(np.int64) * 100_000 + (mo.astype(np.int64) + 1)) * 2 + side) * 8 + b10) * 3 + b1)

    def lookup(self, T, idx):
        """per entry → (level, global pool id) or (−1, −1); level 0 = same month, 1 = all months (fallback)."""
        b10, b1 = bins(T["spd10"][idx].astype(np.float64), T["spd1"][idx].astype(np.float64))
        fin = np.isfinite(T["spd10"][idx]) & np.isfinite(T["spd1"][idx])
        lvl = np.full(len(idx), -1, np.int8)
        pool = np.full(len(idx), -1, np.int64)
        for L, mo in ((0, T["mo"][idx]), (1, np.full(len(idx), -1))):
            u = self.keys[L]
            if not len(u):
                continue
            k = self.key(T["coin"][idx], mo, T["side"][idx], b10, b1)
            p = np.minimum(np.searchsorted(u, k), len(u) - 1)
            hit = fin & (lvl < 0) & (u[p] == k)
            lvl[hit] = L
            pool[hit] = p[hit] + (0 if L == 0 else self.n0)
        return lvl, pool


@njit(parallel=True, cache=True)
def _null_kernel(seed, ndraw, pool, kind, g, gc, M, pst, pen, cw, seg, sst, sln, val, a10, a1, ng):
    """per draw d (seeded seed + d, thread-independent): one candidate per entry with a pool; sums per group × hold of the candidate
    net (kind 0 = with the eaters, 1 = bounce) and of its |speeds| over the entries masked in M; gc ≥ 0 = the entry's second group
    (gap-clean subset)."""
    m, nh = M.shape
    S = np.zeros((ndraw, ng, nh))
    S10 = np.zeros((ndraw, ng, nh))
    S1 = np.zeros((ndraw, ng, nh))
    for d in prange(ndraw):
        np.random.seed(seed + d)
        for i in range(m):
            p = pool[i]
            a, b = pst[p], pen[p]
            u = np.random.random() * cw[b - 1]
            lo, hi = a, b - 1
            while lo < hi:
                mid = (lo + hi) // 2
                if cw[mid] > u:
                    hi = mid
                else:
                    lo = mid + 1
            s = seg[lo]
            j = sst[s] + min(int(np.random.random() * sln[s]), sln[s] - 1)
            for h in range(nh):
                if M[i, h]:
                    v = val[j, kind[i], h]
                    S[d, g[i], h] += v
                    S10[d, g[i], h] += a10[j]
                    S1[d, g[i], h] += a1[j]
                    if gc[i] >= 0:
                        S[d, gc[i], h] += v
                        S10[d, gc[i], h] += a10[j]
                        S1[d, gc[i], h] += a1[j]
    return S, S10, S1


def null_b(T, acc, net, pools):
    """for E (with the eaters), B and Bc (bounce), full and gap-clean at once: 400 draws, each = one candidate per taken entry (same
    coin, month, side, both speed bins; fallback all months), the draw's row mean per hold × year; match quality by speeds."""
    spec = (("E", 0), ("B", 1), ("Bc", 2))
    fin = np.isfinite(net)
    idx = np.flatnonzero(np.isin(T["row"], (0, 1, 2)) & acc.any(1))
    lvl, pool = pools.lookup(T, idx)
    has = lvl >= 0
    rpos = {0: 0, 1: 1, 2: 2}
    g = np.array([rpos[r] for r in T["row"][idx]], np.int64) * 2 + (T["yr"][idx] == "2026").astype(np.int64)
    gc = np.where(T["clean"][idx], g + 6, -1)
    Mall = acc[idx] & fin[idx]
    M = Mall & has[:, None]
    hk = np.flatnonzero(has)
    C = pools.C
    S, S10, S1 = _null_kernel(977, NDRAW, pool[hk], np.where(T["row"][idx[hk]] == 0, 0, 1).astype(np.int64), g[hk], gc[hk],
                              np.ascontiguousarray(M[hk]), pools.pst, pools.pen, pools.cw, pools.seg, pools.sst, pools.sln, C["val"],
                              C["a10"], C["a1"], 12)
    out = {"full": {}, "clean": {}}
    for si, subset in enumerate(("full", "clean")):
        insub = np.ones(len(idx), bool) if si == 0 else T["clean"][idx]
        for rn, ri in spec:
            rr = {}
            for hi, hn in enumerate(HN):
                h = {}
                for yi, y in enumerate(YEARS):
                    g0 = rpos[ri] * 2 + yi
                    sel = (g == g0) & insub
                    e = idx[sel & M[:, hi]]
                    c = len(e)
                    if not c:
                        continue
                    gi = g0 + 6 * si
                    means = S[:, gi, hi] / c
                    real = float(net[e, hi].mean())
                    e10, e1 = float(np.abs(T["spd10"][e]).mean()), float(np.abs(T["spd1"][e]).mean())
                    d10, d1 = float((S10[:, gi, hi] / c).mean()), float((S1[:, gi, hi] / c).mean())
                    kall = sel & Mall[:, hi]
                    h[y] = dict(n=int(c), no_match=int((kall & ~has).sum()), fallback=int((kall & (lvl == 1)).sum()), real=real,
                                null_mean=float(means.mean()), null_p95=float(np.quantile(means, 0.95)),
                                pct=float((means < real).mean() * 100), entries_spd10=e10, draws_spd10=d10, entries_spd1=e1, draws_spd1=d1,
                                weak_match=bool(d10 < 0.8 * e10 or d1 < 0.8 * e1))
                rr[hn] = h
            out[subset][rn] = rr
    return out


# ---------------------------------------------------------------- verdict
def verdict(R, NULL, DIFF, rn, X, rng, subset, label):
    T = X.T
    mean = {y: [R[rn][h][y].get("mean", np.nan) for h in HN] for y in YEARS}
    if any(np.all(np.isnan(mean[y])) for y in YEARS):
        return dict(verdict="не работает (no trades)", label=label, not_tested=NOT_TESTED)
    pick = {y: int(np.nanargmax(mean[y])) for y in YEARS}
    v = dict(label=label, subset=subset, pick_on_2025=HN[pick["2025"]], pick_on_2026=HN[pick["2026"]], checks={})
    ok_all, ok200, oknb, weak_only = True, True, True, True
    for src, dst in (("2025", "2026"), ("2026", "2025")):
        hi = pick[src]
        h = HN[hi]
        S = R[rn][h]
        c = {}
        c["1_both_years_pos"] = all((S[y].get("mean") or -1) > 0 for y in YEARS)
        c["1_months"] = {y: S[y].get("months_pos") for y in YEARS}
        c["1_months_ok"] = all(S[y].get("months_pos") and 3 * S[y]["months_pos"][0] >= 2 * S[y]["months_pos"][1] for y in YEARS)
        k = X.mask(ROWS.index(rn), hi, dst) & X.fin[:, hi]
        ci = boot_mean(X.net[k, hi].astype(np.float64), T["day"][k], rng, (Z_CONF / 2, 1 - Z_CONF / 2)) if k.any() else [np.nan, np.nan]
        c["1_ci_confirming"] = ci
        c["1_ci_excl0"] = bool(ci[0] > 0)
        c["2_holds_other"] = (S[dst].get("mean") or -1) > 0
        nb = [x for x in (hi - 1, hi + 1) if 0 <= x < NH]
        c["2_neighbours_same_sign"] = all((R[rn][HN[x]][y].get("mean") or -1) > 0 for x in nb for y in YEARS)
        keys = [f"E-Ea {h} {y}" for y in YEARS] if rn == "E" else [f"B-Ba {h} {y}" for y in YEARS] + [f"B-Bc {h} {y}" for y in YEARS]
        c["3_diffs"] = {kk: DIFF.get(kk) for kk in keys}
        c["3_diffs_ok"] = all(DIFF.get(kk) and DIFF[kk]["ci95"][0] > 0 for kk in keys)
        nl = NULL[rn][h]
        c["3_null"] = {y: dict(real=nl[y]["real"], p95=nl[y]["null_p95"], weak=nl[y]["weak_match"]) for y in YEARS if y in nl}
        weak = any(nl[y]["weak_match"] for y in YEARS if y in nl)
        c["3_null_above_p95"] = len(nl) == 2 and all(nl[y]["real"] > nl[y]["null_p95"] for y in YEARS)
        c["3_null_ok"] = c["3_null_above_p95"] and not weak
        c["3_null_weak"] = weak
        c["4_wo_top3"] = all((S[y].get("wo_top3_coins", {}).get("mean") or -1) > 0 and (S[y].get("wo_top3_days", {}).get("mean") or -1) > 0
                             for y in YEARS)
        others = (c["1_both_years_pos"] and c["1_months_ok"] and c["1_ci_excl0"] and c["2_holds_other"] and c["2_neighbours_same_sign"]
                  and c["3_diffs_ok"] and c["4_wo_top3"])
        rule = others and c["3_null_ok"]
        c["pass"] = bool(rule)
        # 200 ms: mean > 0 AND ≥ 2 / 3 of the months positive at 200 ms, both years
        c["200ms_ok"] = all((S[y].get("mean_200ms") or -1) > 0 and S[y].get("months_pos_200ms") and
                            3 * S[y]["months_pos_200ms"][0] >= 2 * S[y]["months_pos_200ms"][1] for y in YEARS)
        c["nb_same_sign"] = all(np.sign(S[y].get("mean_nb") or 0) == np.sign(S[y].get("mean") or 0) for y in YEARS)
        ok200 &= c["200ms_ok"]
        oknb &= c["nb_same_sign"]
        weak_only &= bool(others and weak and c["3_null_above_p95"]) or rule
        v["checks"][f"pick {src} → {h}"] = c
        ok_all &= rule
    if ok_all:
        v["verdict"] = "работает" if ok200 and oknb else ("не ясно (only at 4 ms)" if not ok200 else "не ясно: книга между пакетами")
    elif weak_only:
        v["verdict"] = "не ясно (null b weak match)"
    else:
        v["verdict"] = "не работает"
        v["not_tested"] = NOT_TESTED
    return v


def evaluate(T, acc, net, coins, pools, label):
    """everything of one population / net from its own taken set: tables, differences, null, verdicts (full and gap-clean)."""
    res = dict(rows={}, diffs={}, null=null_b(T, acc, net, pools), verdict={})
    for subset in ("full", "clean"):
        sub = np.ones(len(T["row"]), bool) if subset == "full" else T["clean"]
        X = Ctx(T, acc, net, coins, sub)
        rng = np.random.default_rng(977)
        res["rows"][subset] = table(X, rng)
        res["diffs"][subset] = diffs(X, rng)
        for rn in ("E", "B"):
            res["verdict"][f"{rn} {subset}"] = verdict(res["rows"][subset], res["null"][subset], res["diffs"][subset], rn, X, rng, subset,
                                                       label)
    for rn in ("E", "B"):
        vf, vc = res["verdict"][f"{rn} full"]["verdict"], res["verdict"][f"{rn} clean"]["verdict"]
        res["verdict"][rn] = vf if vf == vc else f"не ясно: данные (full {vf}, clean {vc})"
    return res


# ---------------------------------------------------------------- main
def main(out):
    try:
        miss = gate_missing(out)
        T, C, drops, coins = load(out)
        ea = gate_ea(drops)
    except Refuse as e:
        print("REFUSE:", e, flush=True)
        sys.exit(2)
    TH = json.load(open(f"{out}/theta.json"))
    pools = Pools(C)
    valid_main = ~T["dirty"]
    acc_main = accept(T, valid_main)
    # gate: exits with nothing to price ≤ 0,1 % of every taken row × hold × year (main population)
    f2 = {}
    for ri, rn in enumerate(ROWS):
        for hi, hn in enumerate(HN):
            for y in YEARS:
                k = (T["row"] == ri) & acc_main[:, hi] & (T["yr"] == y)
                nn = int((k & ~np.isfinite(T["net4"][:, hi])).sum())
                f2[f"{rn} {hn} {y}"] = [nn, int(k.sum())]
    bad = {k: v for k, v in f2.items() if v[0] > 0.001 * max(v[1], 1)}
    if bad:
        print("REFUSE: exits with nothing to price > 0,1 % of a row:", bad, flush=True)
        sys.exit(2)
    res = dict(gates=dict(missing=miss, ea_vs_e=ea, flag2=f2), theta=TH)
    res["drops"] = {f"{r} {m} {'dirty' if d else 'main'}": v for (r, m, d), v in sorted(drops.items())}
    # dirty census (item 3): episodes with a wall drop, dirty among them; E / B entries lost through the flag that pass the rules
    res["dirty"] = {}
    eps = sorted(glob.glob(f"{out}/eps/*/*.npz"))
    for y in YEARS:
        wd = dd = 0
        for p in eps:
            if os.path.basename(p)[:4] != y:
                continue
            z = np.load(p)
            drop = np.isin(z["why"], (1, 4))
            wd += int(drop.sum())
            dd += int((drop & z["dirty"]).sum())
        res["dirty"][f"episodes {y}"] = dict(wall_drop=wd, dirty_among=dd)
        for ri, rn in ((0, "E"), (1, "B")):
            k = (T["row"] == ri) & (T["yr"] == y)
            res["dirty"][f"{rn} {y}"] = dict(valid_all=int(k.sum()), lost_by_flag=int((k & T["dirty"]).sum()),
                                             share=float((k & T["dirty"]).sum() / max(k.sum(), 1)))
    res["book"] = {}
    for ri, rn in ((0, "E"), (1, "B")):
        g = T["gap"][(T["row"] == ri) & valid_main & (T["gap"] >= 0)]
        res["book"][rn] = dict(n=int(len(g)), median_ms=float(np.median(g)) if len(g) else None,
                               p90_ms=float(np.quantile(g, 0.9)) if len(g) else None)
    main_ = evaluate(T, acc_main, T["net4"], coins, pools, "main")
    res.update(rows=main_["rows"], diffs=main_["diffs"], null=main_["null"], verdict=dict(main_["verdict"]))
    for rn in ("E", "B"):
        vf = main_["verdict"][rn]
        # G2: exit-side failure share > 1 % → the row re-read with crossed / empty-book exits at the worst print only
        g2 = any((res["rows"]["full"][rn][h][y].get("exit_fail_share") or 0) > 0.01 for h in HN for y in YEARS)
        if g2:
            G = evaluate(T, acc_main, T["neta"], coins, pools, "G2")
            res["verdict"][f"{rn} G2"] = G["verdict"][rn]
            res[f"G2_{rn}"] = dict(rows={rn: G["rows"]["full"][rn]}, verdicts={k: v for k, v in G["verdict"].items() if k.startswith(rn)})
            if G["verdict"][rn] != vf:
                res["verdict"][rn] = f"не ясно: данные (exit failures: main {vf}, G2 {G['verdict'][rn]})"
    need = [rn for rn in ("E", "B") if any(res["dirty"][f"{rn} {y}"]["share"] > 0.02 for y in YEARS)]
    if need:
        acc_c = accept(T, np.ones(len(T["row"]), bool))
        Cz = evaluate(T, acc_c, T["net4"], coins, pools, "causal")
        res["causal"] = dict(rows={rn: Cz["rows"]["full"][rn] for rn in need},
                             verdicts={k: v for k, v in Cz["verdict"].items() if k.split()[0] in need})
        for rn in need:
            res["verdict"][f"{rn} causal"] = Cz["verdict"][rn]
            if Cz["verdict"][rn] != main_["verdict"][rn]:
                res["verdict"][rn] = f"не ясно: данные (main {main_['verdict'][rn]}, causal {Cz['verdict'][rn]})"
    json.dump(res, open(f"{out}/read.json", "w"), indent=1, default=float)
    write_md(res, out)
    keep = acc_main.any(1)
    np.savez(f"{out}/trades.npz", **{k: v[keep] for k, v in T.items()}, acc=acc_main[keep], coins=np.array(coins))
    print(open(f"{out}/read.md", encoding="utf-8").read()[:6000])


# ---------------------------------------------------------------- read.md
def fm(x, d=1):
    return "—" if x is None or (isinstance(x, float) and x != x) else f"{x:,.{d}f}".replace(",", " ")


def nd(s, a, b):
    return f"{s.get(a, 0)}·{fm(s.get(b), 0)}" if s.get("n") else "—"


def cell_line(lbl, s):
    if not s.get("n"):
        return f"| {lbl} | 0 | — | — | — | — | — |"
    return (f"| {lbl} | {s['n']} | {fm(s['mean'])} | {s['wr']:.2f} | {nd(s, 'wins_n', 'wins_usd')} | {nd(s, 'small_n', 'small_usd')} | "
            f"{nd(s, 'stops_n', 'stops_usd')} |")


CELL_HDR = ["| cell | n | mean bps | WR | wins n·$ | small minuses n·$ | stops n·$ |", "|---|---|---|---|---|---|---|"]


def picked_tables(res, rn):
    L = []
    R = res["rows"]["full"][rn]
    V = res["verdict"].get(f"{rn} full", {})
    picks = []
    for p in (V.get("pick_on_2025"), V.get("pick_on_2026")):
        if p and p not in picks:
            picks.append(p)
    for h in picks:
        for y in YEARS:
            s = R[h][y]
            if not s.get("n"):
                continue
            L += [f"### {rn} · hold {h} · {y} — the wall within 2 s after the entry (diagnosis, no rule uses it)", ""] + CELL_HDR
            L += [cell_line(c, s["cells"][c]) for c in CELLS] + [cell_line("**all**", s)]
            if rn == "E":
                K = res["rows"]["full"]["K"][h][y]
                L.append(cell_line("K never-wrong (look-ahead)", K))
            if rn == "B":
                L += [cell_line(f"exit: wall {g}", s["exit_wall"][g]) for g in ("gone", "standing")]
                L += [cell_line(k, v) for k, v in s["cells_x_exit_wall"].items()]
            L += ["", f"Months — {rn} · {h} · {y}", "", "| month | n | mean bps | WR | wins n·$ | small minuses n·$ | stops n·$ | 200 ms |",
                  "|---|---|---|---|---|---|---|---|"]
            for mm, ms_ in s["months"].items():
                L.append(cell_line(mm, ms_) + f" {fm(ms_.get('mean_200ms'))} |")
            L.append("")
    return L


def write_md(res, out):
    L = ["# TK-977 step 1 read (prereg PS-1325, kb/task/TK-977/prereg.md)", "",
         "Net bps per trade after 7 bps fees, position 2 500 $, entry by market at 4 ms; 200 ms and «worse of two book batches» beside. "
         "Main population (dirty episodes out). Classes: win > 0, small minus −15…0, stop < −15 bps.", ""]
    g = res["gates"]
    L += [f"Gates: coin-days scored {g['missing']['scored']}, filled {g['missing']['filled']}, no store {g['missing']['no_store']}; "
          f"Ea vs E per month within 10 % — all {len(g['ea_vs_e'])} months; exits with nothing to price ≤ 0,1 % in every row.", ""]
    for rn in ("E", "B"):
        L.append(f"## {rn}: **{res['verdict'][rn]}**")
        for nm in (f"{rn} full", f"{rn} clean"):
            V = res["verdict"][nm]
            L.append(f"- {nm}: {V['verdict']} (hold picked on 2025 → {V.get('pick_on_2025')}, on 2026 → {V.get('pick_on_2026')})")
        for nm in (f"{rn} G2", f"{rn} causal"):
            if nm in res["verdict"]:
                L.append(f"- {nm}: {res['verdict'][nm]}")
        if "не работает" in res["verdict"][rn]:
            L.append("- not tested: " + "; ".join(NOT_TESTED))
        L.append("")
        L += picked_tables(res, rn)
    L += ["## Verdict checks", ""]
    for nm, V in res["verdict"].items():
        if isinstance(V, dict):
            for k, c in V.get("checks", {}).items():
                L.append(f"- {nm} · {k}: " + ", ".join(f"{a}={b}" for a, b in c.items() if a != "3_diffs"))
    for rn in ("E", "B"):
        for src in ("causal", f"G2_{rn}"):
            blk = res.get(src)
            if blk and isinstance(blk, dict) and "verdicts" in blk:
                for nm, V in blk["verdicts"].items():
                    if isinstance(V, dict):
                        for k, c in V.get("checks", {}).items():
                            L.append(f"- {src} {nm} · {k}: " + ", ".join(f"{a}={b}" for a, b in c.items() if a != "3_diffs"))
    L += ["", "## Rows × holds × years (full set, main)", "",
          "| row | hold | year | n | mean bps | CI95 | Σ $ | Σ $ 500 | WR | R:R | wins n·$ | small n·$ | stops n·$ | max stops / minus row | "
          "months + | exit fail (crossed) / nothing / far | 200 ms (n) | nb (n) | null p95 / pct |", "|" + "---|" * 19]
    R = res["rows"]["full"]
    for rn in ROWS:
        for h in HN:
            for y in YEARS:
                s = R[rn][h][y]
                if not s.get("n"):
                    continue
                nl = res["null"]["full"].get(rn, {}).get(h, {}).get(y)
                L.append(f"| {rn}{' (look-ahead)' if rn == 'K' else ''} | {h} | {y} | {s['n']} | {fm(s['mean'])} | {fm(s['ci95'][0])} … "
                         f"{fm(s['ci95'][1])} | {fm(s['usd'], 0)} | {fm(s['usd500'], 0)} | {s['wr']:.2f} | {fm(s['rr'], 2)} | "
                         f"{nd(s, 'wins_n', 'wins_usd')} | {nd(s, 'small_n', 'small_usd')} | {nd(s, 'stops_n', 'stops_usd')} | "
                         f"{s['max_stops_row']} / {s['max_minus_row']} | {s['months_pos'][0]}/{s['months_pos'][1]} | "
                         f"{s['exit_fail']} ({s['exit_fail_crossed']}) / {s['exit_nothing_to_price']} / {s['exit_far']} | "
                         f"{fm(s['mean_200ms'])} ({s['n_200ms']}) | {fm(s['mean_nb'])} ({s['n_nb']}) | "
                         f"{(fm(nl['null_p95']) + ' / ' + fm(nl['pct'], 0) + (' weak' if nl['weak_match'] else '')) if nl else '—'} |")
    L += ["", "## Differences to baselines (95 % CI, calendar-day blocks, full set)", ""]
    for k, v in res["diffs"]["full"].items():
        L.append(f"- {k}: {fm(v['diff'])} [{fm(v['ci95'][0])} … {fm(v['ci95'][1])}]")
    L += ["", "## Null b match quality (full set)", "",
          "| row | hold | year | n | no match | fallback | |10 s| entries / draws | |1 s| entries / draws | weak |", "|" + "---|" * 9]
    for rn, rr in res["null"]["full"].items():
        for h, hh in rr.items():
            for y, v in hh.items():
                L.append(f"| {rn} | {h} | {y} | {v['n']} | {v['no_match']} | {v['fallback']} | {fm(v['entries_spd10'])} / {fm(v['draws_spd10'])} | "
                         f"{fm(v['entries_spd1'], 2)} / {fm(v['draws_spd1'], 2)} | {'weak' if v['weak_match'] else ''} |")
    L += ["", "## Drops / dirty / book batches / fire share", ""]
    agg = {}
    for k, v in res["drops"].items():
        r, m, pop = k.split()
        a = agg.setdefault(f"{r} {m[:4]} {pop}", dict.fromkeys(v, 0))
        for kk, vv in v.items():
            a[kk] += vv
    for k, v in agg.items():
        L.append(f"- drops {k}: {v}")
    for k, v in res["gates"]["ea_vs_e"].items():
        L.append(f"- Ea vs E fired {k}: {v}")
    for k, v in res["dirty"].items():
        L.append(f"- dirty {k}: {v}")
    L.append(f"- book gap around the 4-ms arrival: {res['book']}")
    for mo, t in res["theta"].items():
        L.append(f"- {mo}: episodes fired E {t['fired_E']} / {t['episodes']} ({t['share_ep_E']:.4f}), frames ≥ θ {t['share_fr_E']:.4f}, "
                 f"θ_a {t['th_a']:.4g} tie p {t['p_tie']:.3f}")
    if res["gates"]["missing"]["no_store"]:
        L.append(f"- no store coin-days: {res['gates']['missing']['no_store_list']}")
    open(f"{out}/read.md", "w", encoding="utf-8").write("\n".join(L) + "\n")


if __name__ == "__main__":
    main(sys.argv[1])
