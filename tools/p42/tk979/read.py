#!/usr/bin/env python3
"""TK-979 reader (prereg kb/task/TK-979/prereg-v2.md + amendment 1): V2 primary + rows, V1t / V3t against the matched base.

  read.py <out_dir> <read.md> [x_star $] [tk977 coin-days txt] [wall100 txt] [fills-adj json] [calib json]

Money: 2 500 $ per trade; fees Bybit VIP 3 — taker 3,5 in, maker 1,4 at the take, taker 3,5 at stop / sharp / time (bps).
One position per coin at a time inside every row. Intervals: bootstrap by calendar day (UTC) over all coins, 2 000 draws, 95 %.
"""
import datetime as dt
import glob
import json
import os
import sys

import numpy as np

CELLS = ("P", "take at L", "stop 1 NATR", "time only", "sharp 60 s", "time 30 min", "take at touch (bound)")
XS = (2500.0, 6250.0, 12500.0, 25000.0)
POS = 2500.0
TAKER, MAKER = 3.5, 1.4
# amendment 2 (post-hoc): engine records carry «ent» (v2.ENTS); the read selects one entry variant (env TK979_ENT, default 0 = taker
# 250 ms, the prereg entry). A limit entry pays the maker fee in.
ENTS = ("taker 250 ms", "taker 50 ms", "taker 4 ms", "limit 4 ms", "limit 250 ms")
ENT = int(os.environ.get("TK979_ENT", "0"))
FEE_IN = MAKER if ENTS[ENT].startswith("limit") else TAKER
# critic review 5 W3: a limit entry has no book walk — its entry stays as modelled (print 1 tick through), no taker entry bias; the
# book bias applies to its market exits only, taken from the taker of the same latency (limit 4 ms → e2, limit 250 ms → e0).
LIMIT = ENTS[ENT].startswith("limit")
ENT_BOOK = {3: 2, 4: 0}.get(ENT, ENT)
BOOK_N, BOOK_CD = 100, 20                                 # review 5 W5: below this the book side cannot be a «pass»
NB = 2000
MIN_CELL = 30
SMOKE = ("SOLUSDT", "1000PEPEUSDT", "MOODENGUSDT")        # smoke coins whose read was seen before the batch (critic review 2b)
NATR_B = (1.0, 2.0)


def load(src):
    acc, syms, lost = {}, [], {}
    for i, p in enumerate(sorted(glob.glob(f"{src}/*.npz"))):
        z = np.load(p)
        syms.append(os.path.basename(p)[:-4])
        for k, v in json.loads(str(z["lost"])).items():
            lost[k] = lost.get(k, 0) + v
        sel = (z["ent"] == ENT) if "ent" in z.files else np.full(len(z["src"]), ENT == 0)
        n = int(sel.sum())
        for k in z.files:
            if k in ("lost", "bad"):
                continue
            acc.setdefault(k, []).append(z[k][sel])
        acc.setdefault("coin", []).append(np.full(n, i, np.int32))
    A = {k: np.concatenate(v) for k, v in acc.items()}
    A["day"] = (A["t_e"] // 86_400_000).astype(np.int64)
    return A, syms, lost


def month_of(day):
    return (np.asarray(day, np.int64).astype("datetime64[D]").astype("datetime64[M]")).astype(str)


ADJ = {}          # fills.py -adj json: {"in": {"nb|tb": bps}, "out": {...}, "tick_edges": [...], "natr_edges": [...]} (critic G1)


def tick_band(A):
    return np.digitize(A["tick_bps"], A["_tick_edges"])


def net_of(A, c, adj=False):
    """Net bps after VIP 3 fees; adj: minus the book-walk bias of fills.py — entry always, exit on stop / sharp / time exits
    (the take is a maker limit). A band with no measurement (< 30 moments) → nan (the row is then not book-adjusted)."""
    g = A["g"][:, c].astype(np.float64)
    k = A["kind"][:, c]
    net = g - FEE_IN - np.where(k == 1, MAKER, TAKER)
    if adj and ADJ:
        key = np.char.add(np.char.add(np.digitize(A["natr"], ADJ["natr_edges"]).astype(str), "|"),
                          np.digitize(A["tick_bps"], ADJ["tick_edges"]).astype(str))
        sfx = "_p90" if adj == "p90" else ""           # H2: the pessimistic row subtracts the p90 bias
        b_in = np.array([ADJ["in" + sfx].get(x, np.nan) for x in key], np.float64)
        b_out = np.array([ADJ["out" + sfx].get(x, np.nan) for x in key], np.float64)
        if LIMIT:
            b_in = np.zeros(len(net))                           # review 5 W3
        net = net - b_in - np.where(k >= 2, b_out, 0.0)
    return net, k


def one_pos(A, m, c):
    """Row mask → the same mask after «one position per coin at a time» (entry at / after the previous taken exit). Records of cell c
    with kind 0 (take limit ≤ entry: not taken, prereg) or −1 (path too short) are not trades of that cell and are dropped first."""
    ix = np.flatnonzero(m & (A["kind"][:, c] > 0))
    ix = ix[np.lexsort((A["t_e"][ix], A["coin"][ix]))]
    keep = np.zeros(len(A["src"]), bool)
    ex = A["t_e"][ix] + A["off"][ix, c]
    last_c, last_x = -1, -1
    for j, i in enumerate(ix):
        if A["coin"][i] != last_c:
            last_c, last_x = A["coin"][i], -1
        if A["t_e"][i] >= last_x:
            keep[i] = True
            last_x = ex[j]
    return keep


def boot(v, day, rng):
    if len(v) == 0:
        return np.nan, np.nan, np.nan
    u, inv = np.unique(day, return_inverse=True)
    s = np.bincount(inv, v, len(u))
    c = np.bincount(inv, None, len(u))
    pick = rng.integers(0, len(u), (NB, len(u)))
    b = s[pick].sum(1) / np.maximum(c[pick].sum(1), 1)
    return float(v.mean()), float(np.percentile(b, 2.5)), float(np.percentile(b, 97.5))


def runs(x):
    best = cur = 0
    for b in x:
        cur = cur + 1 if b else 0
        best = max(best, cur)
    return best


def capped(te, tx, v, cap):
    """First-come with at most `cap` simultaneous positions over all coins → Σ net bps of the taken trades, n."""
    act, tot, n = [], 0.0, 0
    for a, b, x in zip(te, tx, v):
        act = [e for e in act if e > a]
        if len(act) < cap:
            act.append(b)
            tot += x
            n += 1
    return tot, n


def stats(A, m, c, rng, adj=False):
    """The owner's key metrics on the trades of mask m (already one-position-per-coin filtered)."""
    ix = np.flatnonzero(m)
    ix = ix[np.argsort(A["t_e"][ix], kind="stable")]
    net, k = net_of(A, c, adj)
    v, kk, day = net[ix], k[ix], A["day"][ix]
    r = dict(n=len(ix))
    if not len(ix) or not np.isfinite(v).all():
        r["n"] = len(ix) if len(ix) and np.isfinite(v).all() else 0
        return r
    r["mean"], r["lo"], r["hi"] = boot(v, day, rng)
    r["take"], r["stop"], r["sharp"], r["time"] = [int((kk == q).sum()) for q in (1, 2, 3, 4)]
    small = ((kk == 3) | (kk == 4)) & (v < 0)
    r["small_n"], r["small_usd"] = int(small.sum()), float(v[small].sum() * POS / 1e4)
    r["stop_usd"] = float(v[kk == 2].sum() * POS / 1e4)
    r["win"] = float((v > 0).mean())
    w, lo_ = v[v > 0], v[v <= 0]
    r["rr"] = float(w.mean() / -lo_.mean()) if len(w) and len(lo_) and lo_.mean() < 0 else np.nan
    r["usd"] = float(v.sum() * POS / 1e4)
    wn, st = v > 0, kk == 2                                     # audit § A money lines
    r["win_n"], r["win_usd"] = int(wn.sum()), float(v[wn].sum() * POS / 1e4)
    r["win_avg"] = float(v[wn].mean() * POS / 1e4) if wn.any() else np.nan
    r["stop_avg"] = float(v[st].mean() * POS / 1e4) if st.any() else np.nan
    los = v[v <= 0]
    aw, al = (v[wn].mean() if wn.any() else np.nan), (-v[st].mean() if st.any() else (-los.mean() if len(los) else np.nan))
    r["need"] = float(al / (aw + al)) if np.isfinite(aw) and np.isfinite(al) and aw + al > 0 else np.nan
    srt = np.sort(v)[::-1]
    kt = max(int(np.ceil(0.01 * len(v))), 1)
    r["top1"] = float(srt[:kt][srt[:kt] > 0].sum() / v[wn].sum()) if wn.any() else np.nan
    r["mae_med"] = float(np.nanmedian(A["mae"][ix].astype(np.float64)))
    mf = A["mfe"][ix].astype(np.float64)                        # owner 10.12 «плюс мпп»: max favourable within 5 min of the fill
    r["mfe"], r["mfe_med"] = float(np.nanmean(mf)), float(np.nanmedian(mf))
    r["max_stops"] = runs(kk == 2)
    r["max_minus"] = runs(v < 0)
    d0, d1 = int(day.min()), int(day.max())
    pnl = np.bincount(day - d0, v * POS / 1e4, d1 - d0 + 1)
    eq = np.cumsum(pnl)
    hi, last, worst = 0.0, -1, 0
    for i, e in enumerate(eq):
        if e > hi + 1e-9:
            worst = max(worst, i - last)
            hi, last = e, i
    r["days_to_high"] = int(max(worst, len(eq) - 1 - last))
    r["sharpe"] = float(pnl.mean() / pnl.std() * np.sqrt(365)) if pnl.std() > 0 else np.nan
    r["nmon"] = int(len(np.unique(month_of(day))))
    te = A["t_e"][ix]
    tx = te + A["off"][ix, c]
    ev = np.r_[np.c_[te, np.ones(len(te))], np.c_[tx, -np.ones(len(tx))]]
    ev = ev[np.lexsort((ev[:, 1], ev[:, 0]))]
    r["max_sim"] = int(np.cumsum(ev[:, 1]).max())
    # % a month unleveraged (critic B10 / G8): p = 1 and p ≤ 3 first come (account = p × 2 500 $), unlimited (÷ max simultaneous)
    s1, n1 = capped(te, tx, v, 1)
    s3, n3 = capped(te, tx, v, 3)
    r["p1"], r["p1_n"] = s1 / 100 / r["nmon"], n1
    r["p3"], r["p3_n"] = s3 / 100 / 3 / r["nmon"], n3
    r["pu"] = r["usd"] / (max(r["max_sim"], 1) * POS) * 100 / r["nmon"]
    return r


def fm(x, f="{:+.1f}"):
    return "—" if x is None or (isinstance(x, float) and not np.isfinite(x)) else f.format(x)


HEAD = ("| {} | trades | Σ net $ | wins n · $ (avg) | stops n · $ (avg) | small minuses n · $ | win rate needed / actual % | "
        "of 100: take / stop / sharp / time | R:R | net bps [95 %] | МПП 5 min «не обрезан выходом» mean / median · worst move median, bps | "
        "top 1 % of trades, share of the win $ | max stops / minuses in a row | max days to a new high | Sharpe | % a month: p = 1 · p ≤ 3 · unlimited (max sim.) |")
SEP = "|" + "---|" * 17


def line(name, r):
    if r.get("n", 0) == 0:
        return f"| {name} | 0 |" + " |" * 15
    n = r["n"]
    of = " / ".join(f"{100 * r[q] / n:.0f}" for q in ("take", "stop", "sharp", "time"))
    return (f"| {name} | {n} | {r['usd']:+,.0f} | {r['win_n']} · {r['win_usd']:+,.0f} ({fm(r['win_avg'], '{:+,.2f}')}) | "
            f"{r['stop']} · {r['stop_usd']:+,.0f} ({fm(r['stop_avg'], '{:+,.2f}')}) | {r['small_n']} · {r['small_usd']:+,.0f} | "
            f"{fm(100 * r['need'], '{:.0f}')} / {100 * r['win']:.0f} | {of} | {fm(r['rr'], '{:.2f}')} | {fm(r['mean'])} [{fm(r['lo'])}; {fm(r['hi'])}] | "
            f"{fm(r['mfe'])} / {fm(r['mfe_med'])} · {fm(r['mae_med'])} | {fm(100 * r['top1'], '{:.0f}')} % | {r['max_stops']} / {r['max_minus']} | "
            f"{r['days_to_high']} | {fm(r['sharpe'], '{:.2f}')} | "
            f"{r['p1']:+.2f} ({r['p1_n']}) · {r['p3']:+.2f} ({r['p3_n']}) · {r['pu']:+.2f} ({r['max_sim']}) |")


def conds(A, m, c, rng, adj=False):
    """«работает» conditions of the prereg on the (filtered) mask m → (all hold, one side fails, r)."""
    r = stats(A, m, c, rng, adj)
    if r.get("n", 0) == 0 or r["mean"] <= 0:
        return False, False, r
    net, _ = net_of(A, c, adj)
    ok = [r["lo"] > 0]                                          # audit D4 / critic review 6: no calendar-year condition
    mon = A["_mon"]
    big = [mo for mo in np.unique(mon[m]) if (m & (mon == mo)).sum() >= 20]
    ok.append(sum(net[m & (mon == mo)].mean() > 0 for mo in big) >= 2 * len(big) / 3 if big else False)
    for col in ("coin", "day"):
        u = np.unique(A[col][m])
        s = np.array([net[m & (A[col] == x)].sum() for x in u])
        top = u[np.argsort(s)[::-1][:3]]
        ok.append(net[m & ~np.isin(A[col], top)].mean() > 0)
    sides = [net[m & (A["d"] == s)].mean() > 0 if (m & (A["d"] == s)).any() else False for s in (1, -1)]
    return all(ok), all(ok) and not all(sides), r


def mde(r):
    if r.get("n", 0) == 0 or not np.isfinite(r.get("hi", np.nan)):
        return np.nan
    return 2.8 * (r["hi"] - r["lo"]) / (2 * 1.96)


BYSRC = {}        # critic review 4 S1: fills.py -bysrc.npz (env TK979_BYSRC): e<k>_s<src> → (point + draws) × (b_in, b_out)


def book_shift(A, m, c, src, ent=None):
    """Mean book − print bias of the trades of mask m (event type src): b_in + (share of market exits) · b_out → (point, draws,
    measured moments, measured coin-days). Limit entries (W3): b_out only, n = the market-exit measurement."""
    key = f"e{ENT_BOOK if ent is None else ent}_s{src}"
    if key not in BYSRC or not m.any():
        return None
    arr = BYSRC[key]
    f = float((A["kind"][m, c] >= 2).mean())
    b = (0.0 if LIMIT else arr[:, 0]) + f * np.nan_to_num(arr[:, 1])
    nk = BYSRC.get("n_" + key)
    nm, ncd = ((int(nk[2]), int(nk[3])) if LIMIT else (int(nk[0]), int(nk[1]))) if nk is not None else (0, 0)
    return float(b[0]), b[1:], nm, ncd


def book_ci(mean, lo, hi, sh):
    """(mean, lo, hi) on print fills minus the bias; the interval widened by the bias SE over the G1 coin-days."""
    if sh is None or not np.isfinite(sh[0]):
        return None
    se = np.sqrt(((hi - lo) / 3.92) ** 2 + np.nanstd(sh[1]) ** 2)
    mb = mean - sh[0]
    return mb, mb - 1.96 * se, mb + 1.96 * se, sh[2], sh[3]


def book_pass(bk):
    """review 5 W5: the book lower bound > 0 on ≥ BOOK_N measured moments and ≥ BOOK_CD coin-days."""
    return bk is not None and bk[1] > 0 and bk[3] >= BOOK_N and bk[4] >= BOOK_CD


def book_tag(bk):
    return f"book {fm(bk[0])} [{fm(bk[1])}; {fm(bk[2])}], measured {bk[3]} moments / {bk[4]} coin-days"


def tail_note(A, m, c):
    """Critic review 4 S2 + review 5 W6: the share of Σ $ carried by the top 1 % of trades, the mean with the top 1 % clipped (the
    stops are not clipped), and the median."""
    v = net_of(A, c)[0][m]
    if not len(v) or v.sum() <= 0:
        return ""
    k = max(int(np.ceil(0.01 * len(v))), 1)
    top = np.sort(v)[::-1][:k].sum()
    hi_ = np.percentile(v, 99)
    return (f"top 1 % of trades carry {100 * top / v.sum():.0f} % of Σ $; mean with the top 1 % clipped {fm(float(np.minimum(v, hi_).mean()))}"
            f"; median {fm(float(np.median(v)))}")


def verdict(A, m, c, rng, src=None):
    """Prereg rule + amendment 1 (G1 fills, G9 per-year blindness) + review 4 S1 (book fills by event type) / S3 (post-hoc → «лид»)."""
    allok, one_side, r = conds(A, m, c, rng)
    if r.get("n", 0) == 0:
        return "не измерено", r
    bk = book_ci(r["mean"], r["lo"], r["hi"], book_shift(A, m, c, src)) if (BYSRC and src is not None) else None
    if bk is not None:
        r["book"] = bk
        book_ok = book_pass(bk)
        if allok and book_ok:
            vd = "кандидат, one side" if one_side else "работает"
        elif allok and bk[1] > 0:
            vd = f"не ясно (fill model: book n — {book_tag(bk)})"
        elif allok or book_ok:
            vd = f"не ясно (fill model: print «{'pass' if allok else 'fail'}», {book_tag(bk)})"
        elif r["mean"] <= 0 and bk[0] <= 0:                     # review 5 W4: both fill models ≤ 0
            vd = "не работает"
        elif r["mean"] <= 0 or bk[0] <= 0:
            vd = f"не ясно (fill model: print mean {fm(r['mean'])}, {book_tag(bk)})"
        else:
            vd = "не ясно"
    elif r["mean"] <= 0:                                        # review 5b (1): no book interval → not a «не работает»
        vd = "не ясно (fill model: book not measured)" if src is not None else "не работает"
    elif allok:
        vd = "кандидат, one side" if one_side else "работает"
        if not ADJ:
            vd = f"не ясно (fills) — raw «{vd}»"
        else:
            a_ok, a_one, ra = conds(A, m, c, rng, adj=True)
            vd = ("кандидат, one side" if a_one else "работает") if a_ok else f"не ясно (book-adjusted net {fm(ra.get('mean'))})"
    else:
        vd = "не ясно"
    if vd.startswith("работает") or vd.startswith("кандидат"):  # audit D4 / review 6: a positive bracket row is «лид» until the event pass
        vd = "лид (bracket row; «кандидат» only from the event pass)"
    if abs(r["mean"]) < mde(r) and not vd.startswith("работает"):
        vd += " · проверка слепа"
    return vd, r


EP_GAP = 15 * 60_000          # owner 10.12: an episode = trades of one coin chained by gaps ≤ 15 min


def coin_episodes(A, m, c, sym_a, top=10):
    """Owner 10.12 «определять надо внутри монеты а не средними»: the row's trades per coin × episode (gap ≤ 15 min) → md lines."""
    ix = np.flatnonzero(m)
    if not len(ix):
        return ["(no trades)"]
    ix = ix[np.lexsort((A["t_e"][ix], A["coin"][ix]))]
    net = net_of(A, c)[0][ix]
    co, te, mf = A["coin"][ix], A["t_e"][ix], A["mfe"][ix].astype(np.float64)
    new = np.r_[True, (co[1:] != co[:-1]) | (te[1:] - te[:-1] > EP_GAP)]
    ep = np.cumsum(new) - 1
    ne = int(ep[-1]) + 1
    e_n = np.bincount(ep, None, ne)
    e_net = np.bincount(ep, net, ne)
    e_mf = np.bincount(ep, mf, ne) / e_n
    e_co, e_t0 = co[new], te[new]
    usd = e_net * POS / 1e4
    cu = np.unique(co)
    c_usd = np.array([usd[e_co == x].sum() for x in cu])
    c_ne = np.array([(e_co == x).sum() for x in cu])
    c_pos = np.array([(usd[e_co == x] > 0).mean() for x in cu])
    p0 = float((usd > 0).mean())                               # review 8 N2: expected count by chance (binomial, pooled share)
    from math import lgamma, log, log1p, exp

    def p_hot(k):                                              # binomial tail P(≥ 60 % of k positive), log space (comb overflows float at k ≳ 1 000)
        j0 = int(np.ceil(0.6 * k - 1e-9))
        if p0 <= 0.0 or p0 >= 1.0:
            return float(p0 >= 1.0 or j0 == 0)
        lp, lq = log(p0), log1p(-p0)
        return sum(exp(lgamma(k + 1) - lgamma(j + 1) - lgamma(k - j + 1) + j * lp + (k - j) * lq) for j in range(j0, k + 1))
    exp_hot = sum(p_hot(int(k)) for k in c_ne[c_ne >= 5])
    out = [f"Coins {len(cu)}, of them Σ $ > 0: {int((c_usd > 0).sum())}; episodes {ne} (median {np.median(e_n):.0f} trades), of them net > 0: "
           f"{int((usd > 0).sum())} ({100 * (usd > 0).mean():.0f} %); Σ $ of the positive episodes {usd[usd > 0].sum():+,.0f}, of the negative "
           f"{usd[usd <= 0].sum():+,.0f}. Coins with ≥ 5 episodes and ≥ 60 % of them positive: "
           f"{int(((c_ne >= 5) & (c_pos >= 0.6)).sum())} of {int((c_ne >= 5).sum())} (by chance at the pooled positive share {100 * p0:.0f} %: {exp_hot:.1f}).", "",
           f"| best episodes (top {top} by $) | start GMT+4 | trades | net bps mean | МПП 5 min mean | net $ |", "|---|---|---|---|---|---|"]
    for i in np.argsort(-usd)[:top]:
        out.append(f"| {sym_a[e_co[i]]} | {dt.datetime.utcfromtimestamp(e_t0[i] / 1000 + 4 * 3600):%Y-%m-%d %H:%M} | {int(e_n[i])} | "
                   f"{fm(e_net[i] / e_n[i])} | {fm(e_mf[i])} | {usd[i]:+,.0f} |")
    out += ["", f"| coin (top {top} by Σ $) | episodes | of them positive % | Σ $ | coin's worst episode $ |", "|---|---|---|---|---|"]
    for j in np.argsort(-c_usd)[:top]:
        x = cu[j]
        out.append(f"| {sym_a[x]} | {c_ne[j]} | {100 * c_pos[j]:.0f} | {c_usd[j]:+,.0f} | {usd[e_co == x].min():+,.0f} |")
    return out


def coin_table(A, m, c, sym_a, by_month=False, top=20, bottom=10, csv=None):
    """Audit D5: per coin (or coin × month) — trades, Σ $, wins / stops / small minuses n · $; counts above; full table → csv."""
    ix = np.flatnonzero(m)
    if not len(ix):
        return ["(no trades)"]
    net, k = net_of(A, c)
    key = sym_a[A["coin"][ix]].astype(object)
    if by_month:
        key = key + " · " + A["_mon"][ix].astype(object)
    v, kk = net[ix] * POS / 1e4, k[ix]
    u, inv = np.unique(key.astype(str), return_inverse=True)
    inv = inv.ravel()
    nu = len(u)
    n = np.bincount(inv, None, nu)
    sm = np.bincount(inv, v, nu)
    wn = np.bincount(inv, (v > 0).astype(float), nu)
    ws = np.bincount(inv, np.where(v > 0, v, 0.0), nu)
    sn = np.bincount(inv, (kk == 2).astype(float), nu)
    ss = np.bincount(inv, np.where(kk == 2, v, 0.0), nu)
    small = ((kk == 3) | (kk == 4)) & (v < 0)
    mn = np.bincount(inv, small.astype(float), nu)
    ms = np.bincount(inv, np.where(small, v, 0.0), nu)
    o = np.argsort(-sm)
    rows = [f"| {u[i]} | {int(n[i])} | {sm[i]:+,.0f} | {int(wn[i])} · {ws[i]:+,.0f} | {int(sn[i])} · {ss[i]:+,.0f} | {int(mn[i])} · {ms[i]:+,.0f} |" for i in o]
    if csv:
        open(csv, "w").write("key,trades,sum_usd,wins_n,wins_usd,stops_n,stops_usd,small_n,small_usd\n" + "".join(
            f"{u[i]},{int(n[i])},{sm[i]:.2f},{int(wn[i])},{ws[i]:.2f},{int(sn[i])},{ss[i]:.2f},{int(mn[i])},{ms[i]:.2f}\n" for i in o))
    unit = "coin-months" if by_month else "coins"
    out = [f"{unit.capitalize()} with Σ $ > 0: {int((sm > 0).sum())} of {nu}; Σ $ of the positive {sm[sm > 0].sum():+,.0f}, of the negative "
           f"{sm[sm <= 0].sum():+,.0f}; full table → `{os.path.basename(csv) if csv else '—'}`.", "",
           f"| {'coin · month' if by_month else 'coin'} | trades | Σ $ | wins n · $ | stops n · $ | small minuses n · $ |", "|---|---|---|---|---|---|"]
    out += rows[:top]
    if len(rows) > top + bottom:
        out.append("| … | | | | | |")
    out += rows[max(top, len(rows) - bottom):]
    return out


def matched_base(A, mv, mp, c, rng):
    """V1t trades (mask mv) vs pool moments (mask mp). Finest cell: distance band × NATR band × side × tick tercile × burst quartile ×
    move tercile (edges from the V1t trades); a V1t trade whose finest cell has < 30 pool trades falls back by dropping the move
    tercile, then the burst quartile, then the tick tercile (fixed order, G4). → dict or None."""
    net, k = net_of(A, c)
    iv, ip = np.flatnonzero(mv), np.flatnonzero(mp & (A["kind"][:, c] > 0))
    if not len(iv) or not len(ip):
        return None
    be = np.percentile(A["burst"][iv], [25, 50, 75])
    me = np.percentile(A["move10"][iv], [33.3, 66.7])
    te = A["_tick_edges"]
    base_key = (np.digitize(A["dist0"], [-50.0, -10.0]) * 2 + (A["natr"] >= 2.0)) * 2 + (A["d"] > 0)
    tb, bb, mb = np.digitize(A["tick_bps"], te), np.digitize(A["burst"], be), np.digitize(A["move10"], me)
    levels = [((base_key * 3 + tb) * 4 + bb) * 3 + mb, (base_key * 3 + tb) * 4 + bb, base_key * 3 + tb, base_key]
    assign = np.full(len(iv), -1)
    keys = np.zeros(len(iv), np.int64)
    for lv, K in enumerate(levels):
        u, cnt = np.unique(K[ip], return_counts=True)
        good = set(u[cnt >= MIN_CELL].tolist())
        sel = (assign < 0) & np.isin(K[iv], list(good))
        assign[sel] = lv
        keys[sel] = K[iv][sel]
    share = [float((assign == lv).mean()) for lv in range(4)]
    matched = assign >= 0
    days = np.unique(np.r_[A["day"][iv], A["day"][ip]])
    dv = np.searchsorted(days, A["day"][iv])
    dp = np.searchsorted(days, A["day"][ip])

    def est(wd, val=None):
        wv = wd[dv] * matched
        wp = wd[dp]
        vals = net[ip] if val is None else val
        b = 0.0
        tot = 0.0
        for lv, K in enumerate(levels):
            selv = assign == lv
            if not selv.any():
                continue
            kv, w_ = keys[selv], wv[selv]
            uk, inv = np.unique(kv, return_inverse=True)
            cv = np.bincount(inv, w_, len(uk))
            pos = np.searchsorted(uk, K[ip])
            pos = np.clip(pos, 0, len(uk) - 1)
            inp = uk[pos] == K[ip]
            sp = np.bincount(pos[inp], (wp * vals)[inp], len(uk))
            cp = np.bincount(pos[inp], wp[inp], len(uk))
            okk = cp > 0
            b += np.sum(cv[okk] * sp[okk] / cp[okk])
            tot += cv[okk].sum()
        mean_v = np.sum(wv * net[iv]) / max(np.sum(wv), 1e-9)
        return mean_v, b / max(tot, 1e-9)
    v0, b0 = est(np.ones(len(days)))
    D = []
    for _ in range(NB):
        wd = np.bincount(rng.integers(0, len(days), len(days)), None, len(days)).astype(np.float64)
        a, b = est(wd)
        D.append(a - b)
    shares = {}
    for nm, q in (("take", k[ip] == 1), ("stop", k[ip] == 2), ("small minus", ((k[ip] == 3) | (k[ip] == 4)) & (net[ip] < 0))):
        shares[nm] = 100 * est(np.ones(len(days)), q.astype(np.float64))[1]
    # H1: the naive (unmatched) Δ and the Δ when every trade is matched at ONE level (trades whose cell there has ≥ 30 pool moments)
    naive = float(net[iv].mean() - net[ip].mean())
    lvl_d = []
    for K in levels:
        u, inv_, cnt = np.unique(K[ip], return_inverse=True, return_counts=True)
        sp = np.bincount(inv_, net[ip], len(u))
        pos = np.clip(np.searchsorted(u, K[iv]), 0, len(u) - 1)
        okv = (u[pos] == K[iv]) & (cnt[pos] >= MIN_CELL)
        lvl_d.append((float(net[iv][okv].mean() - (sp[pos] / cnt[pos])[okv].mean()) if okv.any() else np.nan, float(okv.mean())))
    return dict(naive=naive, lvl_d=lvl_d, v=v0, base=b0, d=v0 - b0, dlo=float(np.percentile(D, 2.5)), dhi=float(np.percentile(D, 97.5)),
                matched=float(matched.mean()), levels=share, n_pool=int(len(ip)), n=int(len(iv)), shares=shares)


def main(src, dst, x_star=12500.0, cd977="/data/tk979/tk977-cd.txt", w100="/data/tk979/wall100.txt", adj_path="", calib=""):
    rng = np.random.default_rng(979)
    A, syms, lost = load(src)
    if adj_path and os.path.exists(adj_path):
        ADJ.update(json.load(open(adj_path)))
    bp = os.environ.get("TK979_BYSRC", "")
    if bp and os.path.exists(bp):
        z = np.load(bp)
        BYSRC.update({k: z[k] for k in z.files})
    sym_a = np.array(syms)
    excl = set()
    if os.path.exists(cd977):
        for ln in open(cd977).read().split():
            s, d_ = ln.split("/")
            excl.add((s, (dt.date.fromisoformat(d_) - dt.date(1970, 1, 1)).days))
    fresh = np.array([x not in excl for x in zip(sym_a[A["coin"]], A["day"])])
    wall100 = np.isin(sym_a[A["coin"]], open(w100).read().split()) if os.path.exists(w100) else np.zeros(len(fresh), bool)
    A["_mon"] = month_of(A["day"])
    A["_yr"] = np.array([x[:4] for x in A["_mon"]])
    nat, src_ = A["natr"], A["src"]
    xi = XS.index(x_star)
    hv = nat >= 1.0
    v2p = (src_ == 0) & (A["w"] == 60) & (A["zx"] == 100) & hv & fresh
    v1t = (src_ == 1) & (A["zx"] == xi) & fresh
    A["_tick_edges"] = np.percentile(A["tick_bps"][v1t], [33.3, 66.7]) if v1t.any() else np.array([1.0, 2.0])
    v3t = v1t & (A["dist0"] >= -10)
    pool_c = (src_ == 2) & fresh & (A["dprev"][:, xi] > 10_000)          # causal «no wall» (G3), primary
    pool_s = (src_ == 2) & fresh & (A["dtrig"][:, xi] > 10_000)          # ± 10 s (uses the future), beside
    P = 0
    name = "V1t (taker burst at one price)"      # coordinator ruling 10.12 + amendment 1 (G6): never a wall claim
    cal = json.load(open(calib)) if calib and os.path.exists(calib) else None
    out = [f"# TK-979 read — V2 / V1t / V3t (prereg kb/task/TK-979/prereg-v2.md + amendment 1)\n",
           f"Coins {len(syms)}; records {len(src_)}; fresh (not a TK-977 coin-day) {fresh.mean():.4f}; lost {json.dumps(lost)}.",
           f"Entry: **{ENTS[ENT]}** (fee in {FEE_IN} bps). X* = {x_star:,.0f} $. Money 2 500 $ / trade, VIP 3. Fill adjustment (G1): {'measured on the TK-956 stores (100 wall coins); on the other coins it is «модель» (H2)' if ADJ else 'NOT measured — «работает» reads «не ясно (fills)»'}." + (" Limit entry: ONE entry model (a passive order at the decision-print price filled by the first print ≥ 1 tick through it, no book walk); the book bias on its market exits is BORROWED from the taker of the same latency (review 5 W3 / 5b)." if LIMIT else "")]
    if ADJ:
        out.append("G1 bias bands (bps, adverse > 0; band source): " + "; ".join(
            f"{k}: in {fm(ADJ['in'][k])} (p90 {fm(ADJ['in_p90'][k])}, {ADJ['in_lvl'][k]}) / out {fm(ADJ['out'][k])} (p90 {fm(ADJ['out_p90'][k])}, {ADJ['out_lvl'][k]})"
            for k in sorted(ADJ["in"])))
    if cal:
        for hv1, lab in ((0, "all minutes"), (1, "NATR(30) ≥ 1 %")):
            rr = [r for r in cal["rows"] if r.get("natr_ge1") == hv1 and r["X"] == x_star]
            if rr:
                out.append(f"Tape calibration at X*, {lab} (G6): walls {rr[0]['truth']}, recall {rr[0]['recall']:.2f}, precision "
                           f"{rr[0]['precision_big']:.2f}.")
        out.append(f"V1t / V3t are named «{name}»: neither a pass nor a fail is carried to the wall claim (V1 book decides).")
    out.append("")
    rows = [("V2 primary", v2p, P), (f"{name} primary", v1t, P)]
    for w in (240, 1440):
        rows.append((f"V2 · pivot {w} min", (src_ == 0) & (A["w"] == w) & (A["zx"] == 100) & hv & fresh, P))
    rows.append(("V2 · Z 10 (at the level)", (src_ == 0) & (A["w"] == 60) & (A["zx"] == 10) & hv & fresh, P))
    for c in range(1, len(CELLS) - 1):
        rows.append((f"V2 · {CELLS[c]}", v2p, c))
        rows.append((f"V1t · {CELLS[c]}", v1t, c))
    for j, X in enumerate(XS):
        if j != xi:
            rows.append((f"V1t · X {X:,.0f} $", (src_ == 1) & (A["zx"] == j) & fresh, P))
    rows.append(("V3t (−10 … +5 bps)", v3t, P))
    res = []
    for nm, m, c in rows:
        mm = one_pos(A, m, c)
        res.append((nm, stats(A, mm, c, rng), mm, c))
    N = len(res)
    yr = A["_yr"]
    # G5: cross-year candidates
    cand = []
    for y_pick, y_chk in (("2025", "2026"), ("2026", "2025")):
        best = None
        for nm, r, mm, c in sorted(res, key=lambda x: -(stats(A, x[2] & (yr == y_pick), x[3], rng).get("mean", -1e9)
                                                       if (x[2] & (yr == y_pick)).sum() >= 100 else -1e9)):
            if (mm & (yr == y_pick)).sum() < 100:
                break
            best = (nm, mm, c)
            break
        if best:
            mchk = best[1] & (yr == y_chk)
            ok, one, rc = conds(A, mchk, best[2], rng)
            lab = "fails"
            if ok:                                              # review 5 W1: the checked year passes on print AND book (event type)
                sc_ = 0 if best[0].startswith("V2") else 1
                bkc = book_ci(rc["mean"], rc["lo"], rc["hi"], book_shift(A, mchk, best[2], sc_)) if BYSRC else None
                if bkc is None:
                    lab = "passes on print fills only"
                elif book_pass(bkc):
                    lab = "passes on print AND book" + (" (one side)" if one else "")
                else:
                    lab = f"passes on print only ({book_tag(bkc)})"
            cand.append((y_pick, y_chk, best[0], lab.startswith("«кандидат»"), lab, rc))
    out.append(f"## 1. Best working row first (search mode) — N = {N} counted rows\n")
    out.append(HEAD.format("row"))
    out.append(SEP)
    srt = sorted([x for x in res if x[1].get("n", 0) >= 100], key=lambda x: -x[1]["mean"])
    for i, (nm, r, mm, c) in enumerate(srt[:8]):
        out.append(line(nm + (f" ← лучший из {N}" if i == 0 else ""), r))
    for nm, r, mm, c in srt:
        if r["mean"] > 0:
            out.append(f"- {nm}: {tail_note(A, mm, c)} (S2)")
    out.append("\nCross-year (context only — decides nothing, audit D4): " + "; ".join(
        f"best on {a} = {nm} → on {b}: {lab} ({fm(rc.get('mean'))} bps, n {rc.get('n', 0)})"
        for a, b, nm, ok, lab, rc in cand))
    if ENT != 0:
        out.append(f"\nPost-hoc (amendment 2, review 4 S3–S5): {len(ENTS)} entry variants × {N} rows; no bracket row can be "
                   "«кандидат» (audit D4 / review 8 N1): every positive row is «лид» until the event pass (amendment 3). A «не платит» here is "
                   "the taker / limit entry at the burst on the tape with this bracket, not the event-driven trade and not the head starts.")
    out.append("\n## 2. Verdicts by the prereg rule\n")
    out.append("| claim | n | net bps [95 %] | MDE bps | rule result |")
    out.append("|---|---|---|---|---|")
    smoke = np.isin(sym_a[A["coin"]], SMOKE)              # critic review 2b: the coins whose smoke read was seen

    def cls(v):
        return v.split(" (")[0].split(" ·")[0].split(" —")[0]
    for nm, m, sc in (("V2 pays", v2p, 0), (f"{name} pays", v1t, 1)):
        vd, r = verdict(A, one_pos(A, m, P), P, rng, sc)
        vs, rs = verdict(A, one_pos(A, m & ~smoke, P), P, rng, sc)
        fin = vd if cls(vd) == cls(vs) else f"не ясно (smoke coins: without them «{vs}»)"
        bk = r.get("book")
        out.append(f"| {nm} | {r.get('n', 0)} | {fm(r.get('mean'))} [{fm(r.get('lo'))}; {fm(r.get('hi'))}]"
                   + (f"; book fills (event type) {fm(bk[0])} [{fm(bk[1])}; {fm(bk[2])}], measured {bk[3]} moments / {bk[4]} coin-days" if bk else "")
                   + f" | {fm(mde(r))} | **{fin}** {tail_note(A, one_pos(A, m, P), P)} |")
        out.append(f"| ↳ without {', '.join(SMOKE)} (context) | {rs.get('n', 0)} | {fm(rs.get('mean'))} [{fm(rs.get('lo'))}; {fm(rs.get('hi'))}] | "
                   f"{fm(mde(rs))} | {vs} |")

    def dverdict(mb):
        resid = abs(mb["naive"] - mb["d"]) / 3                          # H1: ≈ 1/3 of the confound survives matching (synthetic)
        if mb["matched"] < 0.8:
            return f"не ясно (no base: matched {100 * mb['matched']:.0f} %)"
        bk = mb.get("book")
        if bk is not None:                                              # review 4 S1: print AND book (event type) lower > resid
            p_ok, b_ok = mb["dlo"] > resid, bk[1] > resid and bk[3] >= BOOK_N and bk[4] >= BOOK_CD   # review 5 W5
            tag = f"book Δ {fm(bk[0])} [{fm(bk[1])}; {fm(bk[2])}], measured ≥ {bk[3]} moments / {bk[4]} coin-days per event type"
            if p_ok and b_ok:
                return "лид (bracket row; «кандидат» only from the event pass)"                     # review 8 N3
            if p_ok or b_ok:
                return f"не ясно (fill model: {tag})"
            if mb["d"] <= 0 and bk[0] <= 0:
                return f"не работает ({tag})"
            return f"не ясно ({tag})"
        if mb["d"] <= 0:                                                # review 8 N3: no book interval
            return "не ясно (fill model: book not measured)"
        if mb["dlo"] > resid:
            return "лид (bracket row; «кандидат» only from the event pass)"
        if mb["dlo"] > 0:
            return f"не ясно (residual confounding: lower {fm(mb['dlo'])} ≤ {resid:.1f})"
        return "не ясно"
    for nm, m, band in ((f"{name} above its matched base", v1t, None), ("V3t above its matched base", v3t, -10)):
        mm = one_pos(A, m, P)
        if nm.startswith("V3t") and mm.sum() < 100:
            out.append(f"| {nm} | {mm.sum()} | — | — | не измерено (< 100 trades) |")
            continue
        got = {}
        for key, pn, mv, pm in (("c", "causal pool (primary)", mm, pool_c), ("s", "± 10 s pool", mm, pool_s),
                                ("c1", "causal pool, one position per coin (H3)", mm, one_pos(A, pool_c, P)),
                                ("ns", f"causal pool, without {', '.join(SMOKE)} (context)", one_pos(A, m & ~smoke, P), pool_c & ~smoke)):
            pmm = pm & ((A["dist0"] >= band) if band is not None else True)
            mb = matched_base(A, mv, pmm, P, rng)
            if mb is not None and BYSRC:
                s1, s2 = book_shift(A, mv, P, 1), book_shift(A, pmm & (A["kind"][:, P] > 0), P, 2)
                if s1 and s2:
                    dd = s1[1] - s2[1]
                    se = np.sqrt(((mb["dhi"] - mb["dlo"]) / 3.92) ** 2 + np.nanstd(dd) ** 2)
                    db = mb["d"] - (s1[0] - s2[0])
                    mb["book"] = (db, db - 1.96 * se, db + 1.96 * se, min(s1[2], s2[2]), min(s1[3], s2[3]))
            if mb is None:
                out.append(f"| {nm} · {pn} | 0 | — | — | не измерено |")
                got[key] = (None, "не измерено")
                continue
            vd = dverdict(mb)
            got[key] = (mb, vd)
            out.append(f"| {nm} · {pn} | {mb['n']} (pool {mb['n_pool']}; matched by level {' / '.join(f'{100 * s:.0f}' for s in mb['levels'])} %) | "
                       f"Δ {fm(mb['d'])} [{fm(mb['dlo'])}; {fm(mb['dhi'])}] (trade {fm(mb['v'])}, base {fm(mb['base'])}) | — | {vd} |")
            out.append(f"| ↳ H1: naive Δ (unmatched) {fm(mb['naive'])}; Δ matched at one level (finest → coarsest) " +
                       " / ".join(f"{fm(x)} ({100 * sh:.0f} %)" for x, sh in mb["lvl_d"]) + " | | | | |")
            out.append(f"| ↳ base «из 100 без стены»: take / stop / small minus | | " +
                       " / ".join(f"{mb['shares'][q]:.0f}" for q in ("take", "stop", "small minus")) + " | | |")
        (mc, vc), (m1, v1), (mn, vn) = got["c"], got["c1"], got["ns"]
        fin = vc
        if mc is not None and (m1 is None or cls(v1) != cls(vc) or np.sign(m1["d"]) != np.sign(mc["d"])):
            fin = f"не ясно (pool rule: one-position pool «{v1}»)"
        elif mc is not None and cls(vn) != cls(vc):
            fin = f"не ясно (smoke coins: without them «{vn}»)"
        out.append(f"| **{nm} — final (H3 + smoke rule)** | | | | **{fin}** |")
    def pays(v):                                                # audit D6: the claim is the entry + this bracket only
        return "не платит" if v.startswith("не работает") else ("платит (лид)" if v.startswith("лид") else "не ясно")
    vd2, _r2 = verdict(A, one_pos(A, v2p, P), P, rng, 0)
    vd1, _r1 = verdict(A, one_pos(A, v1t, P), P, rng, 1)
    out.append(f"\nWording (audit D6): «{ENTS[ENT]} + bracket P (take L + 1 NATR, stop 0,5 NATR, 5 min)»: approach — {pays(vd2)}; burst — "
               f"{pays(vd1)}. **H-368 stays «не решено»** whatever these bracket rows show: a minus is a minus of the bracket, a plus is a "
               f"lead; the event-driven pass (amendment 3) decides. Other positive rows are «лид, лучший из {N}».")
    pm = pool_c & (A["kind"][:, P] > 0)
    out.append(f"\nNo-burst base (causal pool moments, same zone and NATR): МПП 5 min «не обрезан выходом» mean / median "
               f"{fm(float(np.nanmean(A['mfe'][pm])))} / {fm(float(np.nanmedian(A['mfe'][pm])))} bps, worst move median "
               f"{fm(float(np.nanmedian(A['mae'][pm])))} bps (n {int(pm.sum())}) — beside the МПП column of the rows (audit D2).")
    out.append("\n## 2b. Inside the coin — per coin, per coin × month (audit D5) and per coin × episode (owner 10.12; episode = one coin's "
               "trades chained by gaps ≤ 15 min, found afterwards — «история, не результат»)")
    for nm, m, tag in (("V2 primary", v2p, "v2"), (f"{name} primary", v1t, "v1t")):
        mm_ = one_pos(A, m, P)
        out.append(f"\n### {nm} — per coin\n")
        out += coin_table(A, mm_, P, sym_a, csv=dst.replace(".md", f"-{tag}-coin.csv"))
        out.append(f"\n### {nm} — per coin × month\n")
        out += coin_table(A, mm_, P, sym_a, by_month=True, csv=dst.replace(".md", f"-{tag}-coinmonth.csv"))
        out.append(f"\n### {nm} — per coin × episode\n")
        out += coin_episodes(A, mm_, P, sym_a)
    out.append("\n## 3. Primary rows by year and month (one position per coin)")
    for nm, m in (("V2 primary — W 60, Z 100, NATR(30) ≥ 1 %, take L + 1 NATR, stop 0,5 NATR, 5 min", v2p),
                  (f"{name} primary — X* {x_star:,.0f} $, −100 … +5 bps, NATR(30) ≥ 1 %, same exits", v1t)):
        mm = one_pos(A, m, P)
        out.append(f"\n### {nm}\n")
        out.append(HEAD.format("cut"))
        out.append(SEP)
        out.append(line("all", stats(A, mm, P, rng)))
        for y in sorted(np.unique(yr[mm])):
            out.append(line(y, stats(A, mm & (yr == y), P, rng)))
        for mo in sorted(np.unique(A["_mon"][mm])):
            out.append(line(mo, stats(A, mm & (A["_mon"] == mo), P, rng)))
        if ADJ:
            out.append(line("all, book-adjusted (G1, mean bias)", stats(A, mm, P, rng, adj=True)))
            out.append(line("all, book-adjusted pessimistic (p90 bias, H2)", stats(A, mm, P, rng, adj="p90")))
            out.append(line("book-adjusted, 100 wall coins (measured there)", stats(A, mm & wall100, P, rng, adj=True)))
            out.append(line("book-adjusted, other coins («модель»: bias from the wall coins)", stats(A, mm & ~wall100, P, rng, adj=True)))
        tb = tick_band(A)
        for cn, cm in (("long", A["d"] == 1), ("short", A["d"] == -1), ("NATR 1–2 %", nat < 2), ("NATR ≥ 2 %", nat >= 2),
                       ("tick tercile 1 (fine)", tb == 0), ("tick tercile 2", tb == 1), ("tick tercile 3 (coarse)", tb == 2),
                       ("100 wall coins", wall100), ("other coins", ~wall100)):
            out.append(line(cn, stats(A, mm & cm, P, rng)))
        net, _ = net_of(A, P)
        u = np.unique(A["coin"][mm])
        s = np.array([net[mm & (A["coin"] == x)].sum() for x in u])
        top = u[np.argsort(s)[::-1][:3]]
        out.append(line("without the top 3 coins (" + ", ".join(sym_a[top]) + ")", stats(A, mm & ~np.isin(A["coin"], top), P, rng)))
        u = np.unique(A["day"][mm])
        s = np.array([net[mm & (A["day"] == x)].sum() for x in u])
        top = u[np.argsort(s)[::-1][:3]]
        out.append(line("without the top 3 days", stats(A, mm & ~np.isin(A["day"], top), P, rng)))
        out.append(line(f"without {', '.join(SMOKE)} (smoke coins, context)", stats(A, one_pos(A, m & ~smoke, P), P, rng)))
    out.append("\nNot trades of the row (dropped before one position per coin): " + "; ".join(
        f"{nm}: take limit ≤ entry {int((m & (A['kind'][:, c] == 0)).sum())}, path too short {int((m & (A['kind'][:, c] < 0)).sum())}"
        for nm, m, c in rows))
    out.append("\n## 4. All counted rows (one-at-a-time deviations) and context\n")
    out.append(HEAD.format("row"))
    out.append(SEP)
    for nm, r, mm, c in res:
        out.append(line(nm, r))
    out.append(line("bound: V2 take filled at the touch (B5)", stats(A, one_pos(A, v2p, 6), 6, rng)))
    out.append(line("bound: V1t take filled at the touch (B5)", stats(A, one_pos(A, v1t, 6), 6, rng)))
    for lo_, hi_, lab in ((0, 0.45, "NATR < 0,45 % (1 of 32 coin-days)"), (0.45, 1.0, "NATR 0,45–1 % (1 of 32 coin-days)"),
                          (1.0, 2.0, "NATR 1–2 %"), (2.0, 99, "NATR > 2 %")):
        m = (src_ == 0) & (A["w"] == 60) & (A["zx"] == 100) & (nat >= lo_) & (nat < hi_) & fresh
        out.append(line(f"V2 W 60 Z 100 · {lab}", stats(A, one_pos(A, m, P), P, rng)))
    out.append(line("V2 primary incl. the TK-977 coin-days", stats(A, one_pos(A, (src_ == 0) & (A["w"] == 60) & (A["zx"] == 100) & hv, P), P, rng)))
    tb = tick_band(A)
    out.append("\nTape trigger share per tick tercile (G2): V1t triggers per 100 pool moments — " + " · ".join(
        f"tercile {b + 1}: {100 * (v1t & (tb == b)).sum() / max(((src_ == 2) & fresh & (tb == b)).sum(), 1):.1f}" for b in range(3))
        + f" (tick edges {A['_tick_edges'][0]:.2f} / {A['_tick_edges'][1]:.2f} bps).")
    out.append("\nFixed holds (no exits, gross bps, mean): " + "; ".join(
        f"{nm}: " + " / ".join(fm(float(np.nanmean(A['fix'][one_pos(A, m, P), i]))) for i in range(4))
        for nm, m in (("V2 primary", v2p), ("V1t", v1t), ("causal pool", pool_c))) + " (2 s / 1 / 5 / 30 min)")
    out.append(f"\nEntry slip vs the decision print (bps, mean): V2 {np.nanmean(A['slip'][v2p]):+.1f}; V1t {np.nanmean(A['slip'][v1t]):+.1f}; "
               f"pool {np.nanmean(A['slip'][pool_c]):+.1f}.")
    out.append(f"\nCapacity (not return): events a month before the filters — V2 {v2p.sum() / max(len(np.unique(A['_mon'][v2p])), 1):.0f}, "
               f"V1t {v1t.sum() / max(len(np.unique(A['_mon'][v1t])), 1):.0f}.")
    open(dst, "w").write("\n".join(out) + "\n")
    print("\n".join(out[:45]))


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], float(a[3]) if len(a) > 3 else 12500.0, *(a[4:8]))
