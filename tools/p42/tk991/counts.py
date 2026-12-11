#!/usr/bin/env python3
"""TK-991 ceiling count: stops by local scenario cancellation (K1 / K2 / K3), chatter guard, ONE re-entry — stored trades + tape only, NO engine run.

  python3 counts.py <p3 run root> <tape75 dir> <out.json> [--limit N]        (srv; numpy; TK985_CODE = ev_cf / ev_twin / ev_rules dir)

Per guard point x kind: fires (first occurrence + all stab-and-return cycles), the E8 market exit (`ev_cf.counterfactual`, engine formulas, no slip), the twin (a plain exit of the same shape from the ENTRY, no pivot),
the re-entry lines (R1 = the engine's own entry rule on the same level, only after K3; R2 = «другой вход» second confirmed break), the base gate of the first-passage model on the original entries.
Money = engine net x 5 on 2 500 $ (% = $ / 25, position = deposit); months = 153 + 317 days / 30,44 (2025 / 2026 to 13.11).
"""
from __future__ import annotations

import collections
import glob
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib as K  # noqa: E402

import ev_cf as C  # noqa: E402,F401  (TK985_CODE on sys.path via lib)
import ev_twin as W  # noqa: E402

DAYS = {"2025": 153.0, "2026": 317.0}
MON = 30.44
POINTS = [("fix5", ("bps", 5.0)), ("fix0", ("bps", 0.0)), ("fix10", ("bps", 10.0)), ("fix20", ("bps", 20.0)),
          ("natr0", ("natr", 0.0)), ("natr0.1", ("natr", 0.1)), ("natr0.25", ("natr", 0.25)), ("natr0.5", ("natr", 0.5))]
KINDS = ["K1", "K2", "K3", "ANY"]
HORIZON = 3600


def months(part: str | None = None) -> float:
    return (DAYS[part] if part else sum(DAYS.values())) / MON


def guard(t: K.Trade, spec: tuple, natr: float) -> float:
    base = spec[1] / 1e4 if spec[0] == "bps" else spec[1] * natr
    return max(base, t.tick / t.L)                                  # tick floor: g_eff = max(g, 1 tick)


def line_of(t: K.Trade, kind: str) -> float:
    return {"K1": t.P_prev, "K2": t.P_cur, "K3": t.L * (1.0 + K.ZONE)}[kind]


def fires_of(t: K.Trade, g: float) -> dict:
    """{kind: [(arm, fire), ...]} all stab-and-return cycles from the entry to the original exit (first = the first occurrence)."""
    lo, last = t.px["lo"], t.px["last"]
    i0, i1 = t.i0, t.xe

    def loop(fn):
        out, pos = [], i0
        while pos < i1:
            r = fn(pos)
            if r is None:
                break
            out.append(r)
            pos = r[1] + 1
        return out
    res = {}
    if t.P_prev is not None:
        res["K1"] = loop(lambda p: K.stab_return(lo, last, p, i1, t.P_prev, g))
    res["K2"] = loop(lambda p: K.stab_return(lo, last, p, i1, t.P_cur, g))
    res["K3"] = loop(lambda p: K.zone_bounce(lo, last, p, i1, t.L, g, p0=i0))
    return {k: v for k, v in res.items() if v}


def twin_fire(t: K.Trade, e_star: float, r_star: float):
    """plain exit of the same shape from the ENTRY: arm = low <= entry x (1 - e*), fire = close >= entry x (1 - r*) at / after the arm (bps medians of the scenario)."""
    lo, last = t.px["lo"], t.px["last"]
    ent = t.ent_px / 1e8
    i0, i1 = t.i0, t.xe
    a = np.flatnonzero(lo[i0:i1] <= ent * (1.0 - e_star / 1e4))
    if len(a) == 0:
        return None
    a0 = i0 + int(a[0])
    f = np.flatnonzero(last[a0:i1] >= ent * (1.0 - r_star / 1e4))
    return (a0, a0 + int(f[0])) if len(f) else None


class Ctxs:
    def __init__(self, tape_dir):
        self.d, self.c = tape_dir, {}

    def get(self, t):
        if t.id not in self.c:
            self.c[t.id] = W.load_ctx(dict(t.m), self.d, None)
        return self.c[t.id]


def cap(t: K.Trade, ctxs: Ctxs, bar: int) -> dict | None:
    """E8 at the end of `bar`; None when the decision is not before the original exit (nothing changes)."""
    t_ms = int((t.b0 + bar + 1) * 1000)
    if t_ms > t.ext:
        return None
    ctx = ctxs.get(t)
    r = C.counterfactual(ctx, "E8", t_ms)
    if not r["changed"]:
        return None
    ms, px, cut = C.exec_at(ctx, t_ms)
    return dict(cf=float(r["cf_pnl"]), px=px / 1e8, ms=ms, cut=int(r["cut"] or cut))


def row_of(t: K.Trade, ctxs: Ctxs, bar: int, line_px: float, g: float, natr: float, kind: str, cyc: list | None, arm: int) -> dict | None:
    c = cap(t, ctxs, bar)
    if c is None:
        return None
    ent = t.ent_px / 1e8
    base, cf = t.pnl / 25.0, c["cf"] / 25.0
    takes = [o[3] for o in t.m["orders"] if o[1] == "take" and o[2] == "fill"]
    r = dict(id=t.id, line=t.line, cl=t.cl, mo=t.mo, part=t.period, grp=t.grp, kind=kind, fire=int(bar - t.ke), arm=int(arm - t.ke), delay=int(bar - arm),
             base=base, cap=cf, d=cf - base, px_bps=(ent - c["px"]) / ent * 1e4, after_take=bool(takes and min(takes) <= c["ms"]), cut=c["cut"], g_bps=g * 1e4,
             arm_ex=(ent - line_px * (1 - g)) / ent * 1e4, ret_ex=(ent - line_px * (1 + g)) / ent * 1e4)
    if cyc is not None:
        r["cycles"] = len(cyc)
    # re-entries (descriptive MODEL): R2 «другой вход» for every kind, R1 the engine's own entry again only after a K3 fire (no stab of L by definition)
    hi, lo, fi, la = (t.px[k] for k in ("hi", "lo", "first", "last"))
    r2 = K.reentry_break(hi, lo, fi, la, bar, t.L, g, natr, HORIZON)
    r["r2"] = {k: r2.get(k) for k in ("filled", "delay", "cls", "outcome", "r_pct", "r_bps", "cut", "fill")}
    if r2.get("filled"):
        r["r2"]["vs_ent_bps"] = (ent - r2["f_raw"]) / ent * 1e4
    if kind in ("K3", "ANY") and arm >= 0 and t.L * (1 + K.ZONE) == line_px:
        r1 = K.reentry_engine(hi, lo, fi, la, bar, t.i0, t.L, t.E, g, natr, HORIZON)
        r["r1"] = {k: r1.get(k) for k in ("filled", "dead", "delay", "cls", "outcome", "r_pct", "r_bps", "cut", "fill")}
        if r1.get("filled"):
            r["r1"]["vs_ent_bps"] = (ent - r1["f_raw"]) / ent * 1e4
    return r


def run_point(T, ctxs, natrs, name, spec, with_twin=True):
    out = {k: [] for k in KINDS}
    twin = {k: [] for k in KINDS}
    chat = {k: collections.Counter() for k in KINDS}
    tick_gt = 0
    first_by = {k: {} for k in KINDS}
    for t in T:
        g = guard(t, spec, natrs[t.id])
        tick_gt += int(t.tick / t.L > (spec[1] / 1e4 if spec[0] == "bps" else spec[1] * natrs[t.id]))
        fs = fires_of(t, g)
        best = None
        for kind, cyc in fs.items():
            chat[kind][min(len(cyc), 3)] += 1
            arm, fire = cyc[0]
            r = row_of(t, ctxs, fire, line_of(t, kind), g, natrs[t.id], kind, cyc, arm)
            if r is not None:
                out[kind].append(r)
                first_by[kind][t.id] = r
                if best is None or fire < best[0]:
                    best = (fire, kind, arm, cyc)
        if best is not None:
            fire, kind, arm, cyc = best
            r = row_of(t, ctxs, fire, line_of(t, kind), g, natrs[t.id], "ANY", None, arm)
            if r is not None:
                r["from"] = kind
                out["ANY"].append(r)
    res = dict(rows=out, chat={k: dict(v) for k, v in chat.items()}, tick_gt=tick_gt, n=len(T))
    if with_twin:
        for kind in KINDS:
            rs = out[kind]
            if not rs:
                continue
            e_star, r_star = float(np.median([r["arm_ex"] for r in rs])), float(np.median([r["ret_ex"] for r in rs]))
            trs = []
            for t in T:
                f = twin_fire(t, e_star, r_star)
                if f is None:
                    continue
                c = cap(t, ctxs, f[1])
                if c is None:
                    continue
                base, cf = t.pnl / 25.0, c["cf"] / 25.0
                trs.append(dict(id=t.id, line=t.line, cl=t.cl, mo=t.mo, part=t.period, grp=t.grp, base=base, cap=cf, d=cf - base, fire=int(f[1] - t.ke)))
            twin[kind] = trs
            res.setdefault("twin_par", {})[kind] = (e_star, r_star)
        res["twin"] = twin
    return res


def base_gate(T, natrs) -> dict:
    """the first-passage model on the ORIGINAL entries: does it reproduce the engine's class counts (tolerance ± 25 % per class, stated before the run)?"""
    cnt, eng = collections.Counter(), collections.Counter(t.cl for t in T)
    outc, xt, conf = collections.Counter(), collections.Counter(), collections.Counter()
    for t in T:
        hi, lo, fi, la = (t.px[k] for k in ("hi", "lo", "first", "last"))
        r = K.first_passage(hi, lo, fi, la, t.ke, t.ent_px / 1e8, t.L, K.G_PRIMARY / 1e4, natrs[t.id], slip_in=0.0, horizon=HORIZON)
        cnt[r["cls"]] += 1
        outc[r["outcome"]] += 1
        xt[f"{t.kind}>{r['outcome']}"] += 1                          # engine exit kind > model first-passage outcome
        conf[f"{t.cl}>{r['cls']}"] += 1                              # engine class > model class (trade by trade)
    ok = all(abs(cnt[c] - eng[c]) <= 0.25 * eng[c] for c in ("win", "small", "stop"))
    return dict(model=dict(cnt), engine=dict(eng), outcomes=dict(outc), xtab=dict(xt), conf=dict(conf), within_25pct=bool(ok))


def path_of(t: K.Trade) -> dict | None:
    """what the price DID from the bar after the entry second to the bar before the original exit: closest approach to L / P_cur / P_prev / the zone edge (bps, + = still above), MFE for the short, first zone entry / first arm (stab of L x (1 - 5 bps)) in s after the entry."""
    a, b = t.i0, t.xe
    lo, hi = t.px["lo"], t.px["hi"]
    if b <= a:
        return None
    seg = lo[a:b]
    j = int(np.argmin(seg))
    mn = float(seg[j])
    ent = t.ent_px / 1e8
    edge = t.L * (1.0 + K.ZONE)
    g = K.G_PRIMARY / 1e4
    z = np.flatnonzero(seg <= edge)
    r = np.flatnonzero(seg <= t.L * (1.0 - g))
    rise = float(hi[a + j:b].max()) / mn - 1.0
    return dict(vs_L=(mn / t.L - 1) * 1e4, vs_cur=(mn / t.P_cur - 1) * 1e4, vs_prev=((mn / t.P_prev - 1) * 1e4) if t.P_prev else None, vs_edge=(mn / edge - 1) * 1e4,
                mfe=(ent - mn) / ent * 1e4, t_mfe=int(a + j - t.ke), t_zone=int(a + z[0] - t.ke) if len(z) else None, t_arm=int(a + r[0] - t.ke) if len(r) else None,
                rise_after=rise * 1e4, hold=int(t.xe - t.ke))


def stops_detail(T, fires_p, natrs) -> list[dict]:
    """item 7: one line per stop trade: depth reached below L before the stop (return exit armed?), the first fire per kind (s after entry), the stop %."""
    out = []
    for t in T:
        if t.cl != "stop":
            continue
        lo = t.px["lo"][t.i0:t.xe]
        mn = float(lo.min()) if len(lo) else t.L
        out.append(dict(id=t.id, line=t.line, day=t.m["day"], mo=t.mo, grp=t.grp, e_bps=round(t.e_bps, 1), hold=int((t.ext - t.ent) / 1000), depth_bps=round((t.L - mn) / t.L * 1e4, 1),
                        armed=bool(mn <= t.L * (1 - K.G_PRIMARY / 1e4)), pnl=round(t.pnl / 25.0, 2), fires={k: fires_p[k][t.id]["fire"] for k in KINDS if t.id in fires_p[k]},
                        natr_bps=round(natrs[t.id] * 1e4, 1), path=path_of(t)))
    return out


def rt_read(T, ctxs, natrs, fires_p) -> list[dict]:
    """items 8 + coordinator: for every trade the engine closed by `rt`: where the K1 / K2 fire stands against the rt fill; the post-exit read of the plain return exit (R2 after the exit, R1 if the level is alive)."""
    out = []
    for t in T:
        hi, lo, fi, la = (t.px[k] for k in ("hi", "lo", "first", "last"))
        g = K.G_PRIMARY / 1e4
        natr = natrs[t.id]
        j = t.xe
        r2 = K.reentry_break(hi, lo, fi, la, j, t.L, g, natr, HORIZON)
        r1 = K.reentry_engine(hi, lo, fi, la, j, t.i0, t.L, t.E, g, natr, HORIZON)
        d = dict(id=t.id, line=t.line, kind=t.kind, cl=t.cl, mo=t.mo, grp=t.grp, pnl=round(t.pnl / 25.0, 3), hold=int((t.ext - t.ent) / 1000), pcur_below=bool(t.P_cur < t.L - 1e-12),
                 k1=fires_p["K1"].get(t.id, {}).get("fire"), k2=fires_p["K2"].get(t.id, {}).get("fire"), k3=fires_p["K3"].get(t.id, {}).get("fire"), xe=int(t.xe - t.ke))
        for nm, r in (("r2", r2), ("r1", r1)):
            d[nm] = {k: r.get(k) for k in ("filled", "dead", "delay", "cls", "outcome", "r_pct", "cut")}
            if r.get("filled"):
                d[nm]["vs_ent_bps"] = ((t.ent_px / 1e8) - r["f_raw"]) / (t.ent_px / 1e8) * 1e4
        out.append(d)
    return out


def fat_set(T) -> dict:
    """the TK-990 fat set (MFE_b60 >= 670 bps from the confirmed break) matched to our trades by (sym, sig): id -> mfe_b60."""
    rows = {}
    for f in sorted(glob.glob("/data/tk990/out/paths-*.jsonl")):
        for ln in open(f):
            r = json.loads(ln)
            if r.get("block") == "T" and not r.get("unread") and not r.get("cut") and r.get("tc") is not None and r.get("mfe_b"):
                rows[(r["sym"], r["sig"])] = r
    out = {}
    for t in T:
        r = rows.get((t.sym, t.sig))
        if r and r["mfe_b"]["60"] >= 670:
            out[t.id] = dict(mfe60=r["mfe_b"]["60"], tc_rel=int((r["tc"] - t.ent) / 1000), cls90=r.get("cls"), day=r["day"])
    return out


def main(root: str, tape: str, out_json: str, limit: int = 0):
    T = K.load_trades(root, tape)
    if limit:
        T = T[:limit]
    natrs = {t.id: t.natr() for t in T}
    ctxs = Ctxs(tape)
    res = dict(n=len(T), cls=dict(collections.Counter(t.cl for t in T)), grp=dict(collections.Counter(t.grp for t in T)), points={})
    res["geom"] = dict(e_bps=[float(np.percentile([t.e_bps for t in T], q)) for q in (5, 25, 50, 75, 95)], pcur_below=sum(1 for t in T if t.P_cur < t.L - 1e-12),
                       pprev_bps=[float(np.percentile([(t.P_prev / t.L - 1) * 1e4 for t in T if t.P_prev], q)) for q in (5, 50, 95)])
    res["gate"] = base_gate(T, natrs)
    print("gate", res["gate"], flush=True)
    for name, spec in POINTS:
        res["points"][name] = run_point(T, ctxs, natrs, name, spec)
        print(name, {k: len(v) for k, v in res["points"][name]["rows"].items()}, flush=True)
    prim = res["points"]["fix5"]["rows"]
    fires_p = {k: {r["id"]: r for r in prim[k]} for k in KINDS}
    res["stops"] = stops_detail(T, fires_p, natrs)
    res["rt"] = rt_read(T, ctxs, natrs, fires_p)
    res["fat"] = fat_set(T)
    res["trade_meta"] = {t.id: dict(sym=t.sym, day=t.m["day"], ent_px=t.ent_px / 1e8, L=t.L, line=t.line, cl=t.cl, kind=t.kind, hold=int((t.ext - t.ent) / 1000), pnl=round(t.pnl / 25.0, 3),
                                    grp=t.grp, pcur_below=bool(t.P_cur < t.L - 1e-12), path=path_of(t)) for t in T}
    json.dump(res, open(out_json, "w"), default=float)
    print("done", out_json, flush=True)


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], a[3], int(a[a.index("--limit") + 1]) if "--limit" in a else 0)
