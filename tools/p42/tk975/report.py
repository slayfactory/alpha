#!/usr/bin/env python3
"""TK-975 report: per-day aggregates of every cell (fee rows F0–F3, net − matched placebo), cross-era pick (A → B, B → A),
monthly tables, trade-list metrics of the picked cells, capacity. Prereg = kb/task/TK-975.md.

  python3 report.py <ev_dir> <out.json> <out.md>
"""
import datetime as dt
import glob
import json
import sys

import numpy as np

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import tk975 as T  # noqa: E402

DEFS = T.DEFS
UNIV = ["U50", "U100"]
ENT = T.ENTRIES
ZS = T.ZS
NC = T.NC
FEES = {"F0": (5.0, 2.0), "F1": (4.5, 1.8), "F2": (2.88, 1.08), "F3": (1.7, 0.0)}     # taker, maker bps
FK = list(FEES)
DAY0 = dt.date(2025, 12, 13)
ND = (T.EV1 - DAY0).days + 1
ERA_B = (dt.date(2026, 7, 1) - DAY0).days
USD = 500.0
NCOMBO = len(DEFS) * 2 * len(ZS) * len(ENT)


def combo(di, ui, zi, ei):
    return ((di * 2 + ui) * len(ZS) + zi) * len(ENT) + ei


def uncombo(c):
    ei = c % len(ENT)
    c //= len(ENT)
    zi = c % len(ZS)
    c //= len(ZS)
    ui = c % 2
    return c // 2, ui, zi, ei


def month_of_day(k):
    d = DAY0 + dt.timedelta(days=int(k))
    return f"{d.year}-{d.month:02d}"


MONTHS = sorted({month_of_day(k) for k in range(ND)})
MI = {m: i for i, m in enumerate(MONTHS)}
DAY_MONTH = np.array([MI[month_of_day(k)] for k in range(ND)])


def load(f):
    z = np.load(f, allow_pickle=False)
    return {k: z[k] for k in z.files}


def basics(a):
    t0 = a["t0"]
    day = (t0 // T.DAY_MS - T.aday(DAY0)).astype(np.int64)
    hour = (t0 // 3_600_000) % 24
    sess = np.select([hour < 8, hour < 13, hour < 21], [0, 1, 2], 3)
    univ = np.where(a["rank"] <= 50, 0, np.where(a["rank"] <= 100, 1, -1))
    zi = np.searchsorted(ZS, a["z"])
    return day, sess, univ, zi


def nets(a, en, fee):
    """(N, NC) net bps for a fee row (nan where no trade), kind."""
    kind = a[f"{en}_kind"]
    g = a[f"{en}_g"] / 10.0
    tk, mk = FEES[fee]
    fin = mk if en == "M" else tk
    net = np.where(kind == 1, g - fin - mk, g - fin - tk)
    return np.where(kind >= 1, net, np.nan), kind


def main(evdir, out_json, out_md):
    files = sorted(f for f in glob.glob(f"{evdir}/*.npz") if not f.endswith("-agg.npz"))
    # pass 1: m60 terciles of the real events per (def, univ, Z)
    m60 = {}
    for f in files:
        a = load(f)
        day, sess, univ, zi = basics(a)
        for di in range(3):
            for ui in range(2):
                for k in range(4):
                    s = (a["di"] == di) & (univ == ui) & (zi == k) & (day >= 0) & (day < ND)
                    m60.setdefault((di, ui, k), []).append(a["m60"][s])
    terc = {k: np.quantile(np.concatenate(v), [1 / 3, 2 / 3]) if sum(map(len, v)) >= 3 else np.array([0.0, 0.0]) for k, v in m60.items()}
    # pass 2: placebo group sums (vectorised); fine key (entry, def terciles, univ, Z, dir, month, m60 tercile, session), coarse key without
    # the last two; per cell Σ net F0, n, takes
    NM = len(MONTHS)
    nfine = 3 * 3 * 2 * 4 * 2 * NM * 3 * 4
    ncoarse = 3 * 3 * 2 * 4 * 2 * NM
    SF, CF, TF = (np.zeros((nfine, NC)) for _ in range(3))
    SC, CC, TC = (np.zeros((ncoarse, NC)) for _ in range(3))

    def gkeys(a, sel, ei, di, day, sess, univ, zi):
        tc = np.zeros(sel.sum(), np.int64)
        u, z, m6 = univ[sel], zi[sel], a["m60"][sel]
        for ui in range(2):
            for k in range(4):
                mm = (u == ui) & (z == k)
                if mm.any():
                    tc[mm] = np.searchsorted(terc[(di, ui, k)], m6[mm])
        dd = (a["d"][sel] + 1) // 2
        coarse = ((((ei * 3 + di) * 2 + u) * 4 + z) * 2 + dd) * NM + DAY_MONTH[day[sel]]
        fine = (coarse * 3 + tc) * 4 + sess[sel]
        return fine, coarse
    for f in files:
        a = load(f)
        day, sess, univ, zi = basics(a)
        pl = (a["di"] == 3) & (univ >= 0) & (day >= 0) & (day < ND)
        if not pl.any():
            continue
        for ei, en in enumerate(ENT):
            net, kd = nets(a, en, "F0")
            sel = pl & a[f"{en}_has"]
            if not sel.any():
                continue
            v = net[sel]
            ok = ~np.isnan(v)
            tk_ = (kd[sel] == 1) & ok
            for di in range(3):
                fine, coarse = gkeys(a, sel, ei, di, day, sess, univ, zi)
                for S_, C_, T_, g_ in ((SF, CF, TF, fine), (SC, CC, TC, coarse)):
                    np.add.at(S_, g_, np.nan_to_num(v))
                    np.add.at(C_, g_, ok.astype(float))
                    np.add.at(T_, g_, tk_.astype(float))
    # pass 3: real per-day aggregates
    shp = (NCOMBO, ND, NC)
    A = {k: np.zeros(shp) for k in ["n", "win", "take", "stop_n", "stop_s", "small_n", "small_s", "gross", "dpl", "npl", "s250", "pltk"]
         + [f"net_{f}" for f in FK]}
    fallback = [0, 0]
    cap = {}
    ecap = {}
    trades_coin_month = {}
    for f in files:
        a = load(f)
        sym = str(a["sym"])
        day, sess, univ, zi = basics(a)
        real = (a["di"] < 3) & (univ >= 0) & (day >= 0) & (day < ND)
        for ei, en in enumerate(ENT):
            has = real & a[f"{en}_has"]
            if not has.any():
                continue
            idx = np.nonzero(has)[0]
            NET = {fk: nets(a, en, fk)[0][idx] for fk in FK}
            kind = a[f"{en}_kind"][idx]
            g = a[f"{en}_g"][idx] / 10.0
            g250 = a[f"{en}_g250"][idx] / 10.0
            tk, mk = FEES["F0"]
            fin = mk if en == "M" else tk
            n250 = np.where(kind == 1, g250 - fin - mk, g250 - fin - tk)
            pm = np.full((len(idx), NC), np.nan)
            pt = np.full((len(idx), NC), np.nan)
            for di in range(3):
                sub = a["di"][idx] == di
                if not sub.any():
                    continue
                sel = np.zeros(len(a["di"]), bool)
                sel[idx[sub]] = True
                fine, coarse = gkeys(a, sel, ei, di, day, sess, univ, zi)
                cf, cc = CF[fine], CC[coarse]
                usef = cf > 0
                fallback[0] += int(usef.any(1).sum())
                fallback[1] += int((~usef.any(1)).sum())
                m_ = np.where(usef, SF[fine] / np.maximum(cf, 1), np.where(cc > 0, SC[coarse] / np.maximum(cc, 1), np.nan))
                t_ = np.where(usef, TF[fine] / np.maximum(cf, 1), np.where(cc > 0, TC[coarse] / np.maximum(cc, 1), np.nan))
                pm[sub] = m_
                pt[sub] = t_
            cidx = combo(a["di"][idx], univ[idx], zi[idx], ei)
            dd = day[idx]
            valid = kind >= 1
            n0 = NET["F0"]

            def add(key, val):
                np.add.at(A[key], (cidx, dd), np.where(valid, val, 0.0))
            add("n", 1.0)
            for fk in FK:
                add(f"net_{fk}", np.nan_to_num(NET[fk]))
            add("win", (n0 > 0).astype(float))
            add("take", (kind == 1).astype(float))
            add("stop_n", (kind == 2).astype(float))
            add("stop_s", np.where(kind == 2, n0, 0.0))
            add("small_n", ((kind == 3) & (n0 < 0)).astype(float))
            add("small_s", np.where((kind == 3) & (n0 < 0), n0, 0.0))
            add("gross", g)
            add("s250", np.nan_to_num(n250))
            okp = ~np.isnan(pm) & valid
            np.add.at(A["dpl"], (cidx, dd), np.where(okp, n0 - np.nan_to_num(pm), 0.0))
            np.add.at(A["npl"], (cidx, dd), okp.astype(float))
            np.add.at(A["pltk"], (cidx, dd), np.where(okp, np.nan_to_num(pt), 0.0))
            if en == "E5":
                c0 = combo(a["di"][idx], univ[idx], zi[idx], 0)
                capv = a["E5_cap"][idx]
                for c in np.unique(c0):
                    mc = c0 == c
                    for oi in range(len(T.OS)):
                        x = capv[mc, oi]
                        cap.setdefault((int(c), oi), []).extend(x[x > 0].tolist())
                    ecap.setdefault(int(c), []).extend(a["ecap"][idx][mc].tolist())
                    for mi, k in zip(*np.unique(DAY_MONTH[dd[mc]], return_counts=True)):
                        key = (int(c), sym, int(mi))
                        trades_coin_month[key] = trades_coin_month.get(key, 0) + int(k)
    np.savez_compressed(out_json.replace(".json", "-agg.npz"), **A)
    res = summarize(A, cap, ecap, trades_coin_month, fallback)
    trade_metrics(files, res["monthly"], terc)
    res["terc"] = {f"{DEFS[k[0]]}|{UNIV[k[1]]}|{ZS[k[2]]}": v.tolist() for k, v in terc.items()}
    json.dump(res, open(out_json, "w"), indent=1, default=float)
    print("fallback (group, coarse):", fallback)


def cell_stats(A, c, j, days):
    n = A["n"][c, days, j].sum()
    if n == 0:
        return None
    o = dict(n=int(n))
    for fk in FK:
        o[f"net_{fk}"] = A[f"net_{fk}"][c, days, j].sum() / n
    o["gross"] = A["gross"][c, days, j].sum() / n
    o["win"] = A["win"][c, days, j].sum() / n
    o["take"] = A["take"][c, days, j].sum() / n
    o["s250"] = A["s250"][c, days, j].sum() / n
    npl = A["npl"][c, days, j].sum()
    o["dpl"] = A["dpl"][c, days, j].sum() / npl if npl else np.nan
    o["pl"] = o["net_F0"] - o["dpl"] if npl else np.nan
    o["pl_take"] = A["pltk"][c, days, j].sum() / npl if npl else np.nan
    o["stop_n"] = int(A["stop_n"][c, days, j].sum())
    o["stop_usd"] = A["stop_s"][c, days, j].sum() / 1e4 * USD
    o["small_n"] = int(A["small_n"][c, days, j].sum())
    o["small_usd"] = A["small_s"][c, days, j].sum() / 1e4 * USD
    return o


def boot(A, c, j, days, key="dpl", nkey="npl", reps=2000, seed=975):
    s = A[key][c, days, j]
    n = A[nkey][c, days, j]
    if n.sum() == 0:
        return (np.nan, np.nan)
    rng = np.random.default_rng(seed)
    k = rng.integers(0, len(days), size=(reps, len(days)))
    st = s[k].sum(1) / np.maximum(n[k].sum(1), 1)
    return tuple(np.quantile(st, [0.025, 0.975]))


def curve(A, c, j, days, fk="F0"):
    """Daily Σ net bps → monthly %, max days to a new high (calendar days, curve of daily closes)."""
    dn = A[f"net_{fk}"][c, days, j]
    cum = np.cumsum(dn)
    hi = -np.inf
    last = 0
    longest = 0
    for k, v in enumerate(cum):
        if v > hi + 1e-12:
            hi = v
            last = k
        longest = max(longest, k - last)
    mon = {}
    for k, d in enumerate(days):
        mon[MONTHS[DAY_MONTH[d]]] = mon.get(MONTHS[DAY_MONTH[d]], 0.0) + dn[k] / 100.0
    return mon, longest


def summarize(A, cap, ecap, tcm, fallback):
    allA = np.arange(0, ERA_B)
    allB = np.arange(ERA_B, ND)
    alld = np.arange(ND)
    out = dict(fallback=fallback, months=MONTHS, lines=[])
    for di, dn in enumerate(DEFS):
        for ui, un in enumerate(UNIV):
            if dn == "L30" and un == "U100":
                continue
            for ei, en in enumerate(ENT):
                cs = [combo(di, ui, zi, ei) for zi in range(4)]
                line = dict(defn=dn, univ=un, entry=en)
                # grid summary per era
                for era, days in (("A", allA), ("B", allB)):
                    nn = A["n"][cs][:, days].sum(1)
                    dpl = A["dpl"][cs][:, days].sum(1) / np.maximum(A["npl"][cs][:, days].sum(1), 1)
                    net = A["net_F0"][cs][:, days].sum(1) / np.maximum(nn, 1)
                    good = nn >= 30
                    line[f"grid_{era}"] = dict(cells=int(good.sum()), pos_net_F0=int((net[good] > 0).sum()),
                                               pos_dpl=int((dpl[good] > 0).sum()), best_net_F0=float(np.max(np.where(good, net, -1e9))))
                    line[f"_dpl_{era}"] = np.where(good, dpl, -1e9)
                picks = {}
                for pick_era, read_era, pdays, rdays in (("A", "B", allA, allB), ("B", "A", allB, allA)):
                    flat = line[f"_dpl_{pick_era}"]
                    zi, j = np.unravel_index(int(np.argmax(flat)), flat.shape)
                    c = cs[zi]
                    o, s_, tau = T.CELLS[j]
                    rd = cell_stats(A, c, j, rdays)
                    pk = cell_stats(A, c, j, pdays)
                    ci = boot(A, c, j, rdays)
                    nb = neighbours(A, c, j, rdays)
                    picks[f"{pick_era}->{read_era}"] = dict(z=ZS[zi], o=o, S=s_, tau=tau, pick=pk, read=rd, read_ci_dpl=ci, neighbours=nb)
                line["picks"] = picks
                del line["_dpl_A"], line["_dpl_B"]
                out["lines"].append(line)
    # headline cells for the monthly tables: the cross-era picks of the main lines + a fixed reference cell (Z 30, o 0, S none, τ 60)
    ref_j = T.CELLS.index((0, 0, 60))
    out["monthly"] = []
    for line in out["lines"]:
        di, ui, ei = DEFS.index(line["defn"]), UNIV.index(line["univ"]), ENT.index(line["entry"])
        cells = [("ref Z30 o0 S- t60", combo(di, ui, 2, ei), ref_j)]
        for k, p in line["picks"].items():
            cells.append((f"pick {k} Z{p['z']} o{p['o']} S{p['S'] or '-'} t{p['tau']}", combo(di, ui, ZS.index(p["z"]), ei),
                          T.CELLS.index((p["o"], p["S"], p["tau"]))))
        for name, c, j in cells:
            rows = {}
            for mi, m in enumerate(MONTHS):
                days = np.nonzero(DAY_MONTH == mi)[0]
                st = cell_stats(A, c, j, days)
                if st:
                    st["pct"] = A["net_F0"][c, days, j].sum() / 100.0
                    rows[m] = st
            mon, longest = curve(A, c, j, np.arange(ND))
            vals = np.array(list(mon.values()))
            tot = cell_stats(A, c, j, np.arange(ND))
            caps = {T.OS[oi]: np.percentile(cap[(c - ei + 0, oi)], [10, 25, 50]).tolist() for oi in range(len(T.OS))
                    if (c - ei + 0, oi) in cap and len(cap[(c - ei + 0, oi)]) >= 10}
            out["monthly"].append(dict(line=f"{line['defn']}|{line['univ']}|{line['entry']}", cell=name, c=int(c), j=int(j), months=rows, total=tot,
                                       months_pos=int((vals > 0).sum()), months_n=len(vals), mon_mean=float(vals.mean()) if len(vals) else 0,
                                       mon_sd=float(vals.std(ddof=1)) if len(vals) > 1 else 0, max_days_to_high=int(longest),
                                       ci_dpl_all=boot(A, c, j, np.arange(ND)), exit_cap_usd_p10_25_50=caps,
                                       entry_cap_usd_p25_50=np.percentile(ecap.get(c - ei, [0]), [25, 50]).tolist()))
    # reach table: take rate at o 0, no stop, τ 60 / 300 (E5, U50) — real vs matched placebo
    out["reach"] = []
    for di, dn in enumerate(DEFS):
        for zi, z in enumerate(ZS):
            for tau in (60, 300):
                j = T.CELLS.index((0, 0, tau))
                for era, days in (("A", allA), ("B", allB)):
                    st = cell_stats(A, combo(di, 0, zi, 0), j, days)
                    if st:
                        out["reach"].append(dict(defn=dn, z=z, tau=tau, era=era, n=st["n"], take=st["take"], pl_take=st["pl_take"],
                                                 gross=st["gross"], net_F0=st["net_F0"], dpl=st["dpl"]))
    # scaling by count
    sc = {}
    for (c, sym, mi), k in tcm.items():
        sc.setdefault(c, {}).setdefault(mi, {})[sym] = k
    out["scaling"] = {}
    for c, by_m in sc.items():
        di, ui, zi, ei = uncombo(c)
        per_m = [sum(v.values()) for v in by_m.values()]
        coins = [len(v) for v in by_m.values()]
        out["scaling"][f"{DEFS[di]}|{UNIV[ui]}|Z{ZS[zi]}"] = dict(events_per_month=float(np.mean(per_m)), coins_per_month=float(np.mean(coins)),
                                                                   per_coin_month=float(np.mean(per_m) / max(np.mean(coins), 1)))
    return out


def trade_metrics(files, monthly, terc):
    """Pass 4: trade lists of the monthly-table cells → worst trade, max losses / stops in a row, R:R, K = 5 portfolio, BTC cluster
    share, 4-h stamp crossing share."""
    want = {}
    for k, m in enumerate(monthly):
        want.setdefault(m["c"], []).append((m["j"], k))
    tr = {k: [] for k in range(len(monthly))}
    btc = {}
    for f in files:
        a = load(f)
        sym = str(a["sym"])
        day, sess, univ, zi = basics(a)
        real = (a["di"] < 3) & (univ >= 0) & (day >= 0) & (day < ND)
        if sym == "BTCUSDT":
            for di in range(3):
                for d in (1, -1):
                    btc[(di, d)] = np.sort(a["t0"][(a["di"] == di) & (a["d"] == d)])
        for ei, en in enumerate(ENT):
            net, kind = nets(a, en, "F0")
            for i in np.nonzero(real & a[f"{en}_has"])[0]:
                c = combo(int(a["di"][i]), int(univ[i]), int(zi[i]), ei)
                for j, k in want.get(c, []):
                    if kind[i, j] >= 1:
                        te = int(a[f"{en}_te"][i])
                        tr[k].append((te + int(a[f"{en}_off"][i, j]) * 1000, te, float(net[i, j]), int(kind[i, j]), sym, int(a["d"][i]),
                                      int(a["t0"][i]), int(a["di"][i])))
    for k, m in enumerate(monthly):
        L = sorted(tr[k])
        if not L:
            continue
        nets_ = np.array([x[2] for x in L])
        kinds = np.array([x[3] for x in L])

        def run_len(mask):
            best = cur = 0
            for v in mask:
                cur = cur + 1 if v else 0
                best = max(best, cur)
            return best
        wins, losses = nets_[nets_ > 0], nets_[nets_ <= 0]
        m["worst_trade_bps"] = float(nets_.min())
        m["max_losses_row"] = run_len(nets_ <= 0)
        m["max_stops_row"] = run_len(kinds == 2)
        m["rr"] = float(wins.mean() / -losses.mean()) if len(wins) and len(losses) and losses.mean() < 0 else None
        # capital-constrained portfolio: 5 units, ≤ 5 open positions, taken in entry order
        ent = sorted(L, key=lambda x: x[1])
        open_ = []
        taken = {}
        maxc = 0
        for ex, te, nv, kd, sym, d, t0, di in ent:
            open_ = [e for e in open_ if e > te]
            maxc = max(maxc, len(open_) + 1)
            if len(open_) < 5:
                open_.append(ex)
                mo = MONTHS[DAY_MONTH[min(max((te // T.DAY_MS) - T.aday(DAY0), 0), ND - 1)]]
                taken[mo] = taken.get(mo, 0.0) + nv / 100.0 / 5
        m["k5_pct_month"] = taken
        m["max_concurrent_unconstrained"] = int(maxc)
        bt = [btc.get((x[7], x[5])) for x in L]
        near = [b is not None and len(b) > 0 and np.min(np.abs(b - x[6])) <= 60_000 and x[4] != "BTCUSDT" for x, b in zip(L, bt)]
        m["share_within_1min_of_btc_event"] = float(np.mean(near))
        m["share_hold_crosses_4h_stamp"] = float(np.mean([(x[1] // 14_400_000) != (x[0] // 14_400_000) for x in L]))
        m["trades_by_day_top3_share"] = float(np.sort(np.bincount([(x[1] // T.DAY_MS) - T.aday(DAY0) for x in L if x[1] // T.DAY_MS >= T.aday(DAY0)],
                                                                 weights=[x[2] for x in L if x[1] // T.DAY_MS >= T.aday(DAY0)]))[::-1][:3].sum()
                                              / max(nets_.sum(), 1e-9)) if nets_.sum() > 0 else None
        bycoin = {}
        for x in L:
            bycoin[x[4]] = bycoin.get(x[4], 0.0) + x[2]
        top = sorted(bycoin.items(), key=lambda kv: -kv[1])[:3]
        m["top3_coins_bps"] = top
        m["total_bps"] = float(nets_.sum())


def neighbours(A, c, j, days):
    o, s_, tau = T.CELLS[j]
    res = []
    for dim, vals, cur in (("o", T.OS, o), ("S", T.SS, s_), ("tau", T.TAUS, tau)):
        k = vals.index(cur)
        for kk in (k - 1, k + 1):
            if 0 <= kk < len(vals) and not (dim == "S" and (vals[kk] == 0 or cur == 0)):
                cell = {"o": o, "S": s_, "tau": tau}
                cell[dim] = vals[kk]
                jj = T.CELLS.index((cell["o"], cell["S"], cell["tau"]))
                st = cell_stats(A, c, jj, days)
                if st:
                    res.append(dict(cell=cell, net_F0=st["net_F0"], dpl=st["dpl"]))
    return res


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])
