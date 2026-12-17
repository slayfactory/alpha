#!/usr/bin/env python3
"""TK-1125 N1: the senseless-things classes of a set of fills, counted per coin (numpy only; one coin = one row, no pooled sum).
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «это тоже какая то невменозная хуйня IRYSUSDT · 23.10 23:10» · «по факту ликвидация. че в сделке делаем? UAIUSDT · 08.11 05:20» · «почему некоторые сделки задвоены некоторые затроены?»

Fills: arrays sym, sd, rung, t_in, t_out (ms), p_in, net (bps of the 500-$ position), usd. A STACK = a maximal chain of same-coin, same-side positions whose open intervals [t_in, t_out) overlap (connected components), size s.
Classes (every threshold is one round number; an episode of a class is counted once):
  a  ladder against a running leg: a stack of >= 3 positions at >= 3 different entry prices whose total net < 0 (the ladder added three or more times while the first was still open and the stack ended under water);
  b  in-out churn at a loss: a position held < 1 s (t_out - t_in < 1000 ms) that lost (net < 0); an episode = the b-fills of one coin, side and rung in the same second; b0 = the subset held <= 10 ms (a fast winner is not counted);
  c  stack under a collapse with no exit: a stack of >= 2 positions in which at least one lost >= 10 % of its notional (net <= -1000 bps) - it sat until the exit at the centre;
  d  rungs collapsed onto one price: >= 2 DIFFERENT rungs of one coin and side filled at the same price in the same second (group = coin, side, price, second); an episode = a group; `dup` = the fills beyond the first of a group;
  e  a deep loser: one position that lost >= 5 % of its notional (net <= -500 bps), held against the move to the exit (the loss is counted whether or not it sits in an a / c stack);
  f  one print fills >= 2 rungs: >= 2 fills of one coin and side with the same entry millisecond; an episode = a group.
Also reported per coin: n (fills), usd, the same-rung re-fill groups of the owner's message (g_same: >= 2 fills of the SAME rung, price and second)."""
import numpy as np

CLASSES = ("a", "b", "c", "d", "e", "f")


def stacks(sym, sd, t_in, t_out):
    """Stack id per fill (connected overlaps of same coin, same side)."""
    n = len(sym)
    sid = np.zeros(n, np.int64)
    order = np.lexsort((t_in, sd, sym))
    cur = -1
    last_key = None
    reach = -1.0
    for i in order:
        key = (sym[i], sd[i])
        if key != last_key or t_in[i] >= reach:
            cur += 1
            reach = t_out[i]
            last_key = key
        else:
            reach = max(reach, t_out[i])
        sid[i] = cur
    return sid


def classify(sym, sd, rung, t_in, t_out, p_in, net, usd):
    """-> dict of per-fill arrays: sid (stack id), size (stack size), and the per-class episode ids (-1 = none): ep_a, ep_b, ep_c, ep_d, ep_f, flag_e, dup, b0."""
    n = len(sym)
    sid = stacks(sym, sd, t_in, t_out)
    size = np.bincount(sid)[sid] if n else np.zeros(0, np.int64)
    tot = np.bincount(sid, weights=net)[sid] if n else np.zeros(0)
    minnet = np.full(sid.max() + 1 if n else 0, 1e18)
    np.minimum.at(minnet, sid, net)
    minnet = minnet[sid] if n else minnet
    pr = np.round(p_in * 1e9).astype(np.int64)
    # distinct entry prices per stack
    ndist = np.zeros(n, np.int64)
    if n:
        o = np.lexsort((pr, sid))
        first = np.ones(n, bool)
        first[1:] = (sid[o][1:] != sid[o][:-1]) | (pr[o][1:] != pr[o][:-1])
        nd = np.bincount(sid[o], weights=first.astype(float))
        ndist = nd[sid].astype(np.int64)
    out = {"sid": sid, "size": size}
    out["ep_a"] = np.where((size >= 3) & (ndist >= 3) & (tot < 0), sid, -1)
    out["ep_c"] = np.where((size >= 2) & (minnet <= -1000.0), sid, -1)
    out["flag_e"] = net <= -500.0
    held = t_out - t_in
    fast = (held < 1000.0) & (net < 0.0)
    out["b0"] = (held <= 10.0) & (net < 0.0)
    sec = (t_in // 1000).astype(np.int64)

    def groups(keys, mask):
        g = -np.ones(n, np.int64)
        idx = np.where(mask)[0]
        if len(idx) == 0:
            return g
        K = np.column_stack([k[idx] for k in keys])
        _, inv = np.unique(K, axis=0, return_inverse=True)
        g[idx] = inv.ravel()
        return g

    symi = np.unique(sym, return_inverse=True)[1] if n else np.zeros(0, np.int64)
    out["ep_b"] = groups([symi, sd.astype(np.int64), rung.astype(np.int64), sec], fast)
    # d: >= 2 different rungs at one price in one second
    gd = groups([symi, sd.astype(np.int64), pr, sec], np.ones(n, bool))
    dupg = -np.ones(n, np.int64)
    dup = np.zeros(n, bool)
    if n:
        # distinct rungs per group
        o = np.lexsort((rung, gd))
        fr = np.ones(n, bool)
        fr[1:] = (gd[o][1:] != gd[o][:-1]) | (rung[o][1:] != rung[o][:-1])
        nr = np.bincount(gd[o], weights=fr.astype(float))
        okg = nr[gd] >= 2
        dupg = np.where(okg, gd, -1)
        # `dup` = the fills beyond the first of the group in time order
        o2 = np.lexsort((t_in, dupg))
        isf = np.ones(n, bool)
        isf[1:] = dupg[o2][1:] != dupg[o2][:-1]
        dup[o2] = ~isf & (dupg[o2] >= 0)
    out["ep_d"] = dupg
    out["dup"] = dup
    gs = groups([symi, sd.astype(np.int64), rung.astype(np.int64), pr, sec], np.ones(n, bool))
    cnt = np.bincount(gs) if n else np.zeros(0, np.int64)
    out["ep_same"] = np.where(cnt[gs] >= 2, gs, -1) if n else gs
    # f: one print fills >= 2 rungs
    gf = groups([symi, sd.astype(np.int64), t_in.astype(np.int64)], np.ones(n, bool))
    cf = np.bincount(gf) if n else np.zeros(0, np.int64)
    out["ep_f"] = np.where(cf[gf] >= 2, gf, -1) if n else gf
    return out


def per_coin(sym, sd, rung, t_in, t_out, p_in, net, usd):
    """-> {coin: {class: (episodes, fills, usd)} + n, usd}: the fills of ONE layer / variant."""
    cl = classify(sym, sd, rung, t_in, t_out, p_in, net, usd)
    res = {}
    for c in np.unique(sym):
        m = sym == c
        r = {"n": int(m.sum()), "usd": float(usd[m].sum())}
        for k in ("a", "b", "c", "d", "f"):
            e = cl["ep_" + k][m]
            ok = e >= 0
            r[k] = (int(len(np.unique(e[ok]))), int(ok.sum()), float(usd[m][ok].sum()))
        e = cl["flag_e"][m]
        r["e"] = (int(e.sum()), int(e.sum()), float(usd[m][e].sum()))
        r["dup"] = (int(cl["dup"][m].sum()), float(usd[m][cl["dup"][m]].sum()))
        r["b0"] = (int(cl["b0"][m].sum()), float(usd[m][cl["b0"][m]].sum()))
        es = cl["ep_same"][m]
        ok = es >= 0
        r["same"] = (int(len(np.unique(es[ok]))), int(ok.sum()), float(usd[m][ok].sum()))
        res[str(c)] = r
    return res
