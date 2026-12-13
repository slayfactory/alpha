#!/usr/bin/env python3
"""TK-1042 reader (PS-1382 §5; seen data only): every stage-2 cell against its line's control, with the reader of TK-1036 (`read36`, `tools/p42/tk1024/lib.py`: first-come rows, entries <= 13.11.2026, % of the deposit at position = deposit).
Hard assertion on every cell: all 16 windows present, max entry day <= 2026-11-13 (no unseen row is ever read). Per cell and year: stats, paired Δ vs control (90 % 7-day-block interval, own bar, same-count null), pooled interval, groups, efficiency per touched setup
(conversion share / payoff per runner / cost per deeper rt exit, beside A8 on the same setups), the pair reads, the A8m give-ups, and for the re-sell cells B the setup-by-setup pairing against A8 (re-entry P&L credited to its parent setup).
  srv: S2ROOTS=<root1>:<root2>:... PYTHONPATH=/data/tk1042/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 python read42.py <any run root> <retests.csv> <out dir>
"""
import csv
import json
import os
import sys

import numpy as np

import ev_tape as T
import lib as L
import read36 as RD
import read_knee as RK

R = L.R
OUT = RD.OUT
ROOTS = os.environ["S2ROOTS"].split(":")
CTL = {"l1": "x_e25_cn", "l2": "cn_s6p0_m2"}
BE = 0.27
S2 = ["a8m_l1", "a8m_l2", "a12_l1", "a12_l2", "d03_l1", "d01_l1", "a5_l1", "a5_l2", "a6_l1", "a6_l2"]
BC = ["b1_l1", "b2_l1", "b6_l1", "b1t_l1", "b2t_l1", "b3_l1", "b4_l1", "b5_l1"]
OLD = ["a8_l1", "a8_l2", "a9_l1", "a9_l2", "a2_l1", "a10_l1", "a11_l1"]
PAIRS = [("a6_l1", "a8_l1"), ("a5_l1", "a6_l1"), ("a6_l2", "a8_l2"), ("a5_l2", "a6_l2"), ("d03_l1", "a6_l1"), ("d01_l1", "d03_l1"), ("d01_l1", "a8_l1"), ("d03_l1", "a8_l1"),
         ("a12_l1", "a8_l1"), ("a9_l1", "a12_l1"), ("a12_l2", "a8_l2"), ("a9_l2", "a12_l2"), ("a8m_l1", "a8_l1"), ("a8m_l2", "a8_l2")]
assert L.LAST_DAY == "2026-11-13"
_c = {}


def ctl_of(c):
    return CTL["l2"] if c.endswith("_l2") or c == CTL["l2"] else CTL["l1"]


def find_root(c):
    for r in ROOTS:
        if all(os.path.exists(f"{r}/{w}/{c}/short-trades.csv") for w in T.WINDOWS):
            return r
    raise SystemExit(f"cell {c}: no root with all {len(T.WINDOWS)} windows")


def rows(c):
    if c not in _c:
        rr = L.rows(find_root(c), c)
        assert rr and max(x["day"] for x in rr) <= "2026-11-13", f"unseen entry in {c}"
        _c[c] = rr
    return _c[c]


def per_of(r):
    return "2025" if r["mo"] < "2026" else "2026"


def cls_of(cr):
    return "stop" if cr["kind"] == "stop" else "deeper" if cr["kind"] == "rt" else "runner"


def touched(c, per):
    """control-rt setups of the cell's line whose outcome differs in the cell -> keys."""
    cs, bs = {L.skey(r): r for r in L.sel(rows(c), per)}, {L.skey(r): r for r in L.sel(rows(ctl_of(c)), per)}
    return [k for k, b in bs.items() if b["kind"] == "rt" and k in cs and (cs[k]["ext"], round(cs[k]["pnl"], 6)) != (b["ext"], round(b["pnl"], 6))]


def eff(c, keys, per):
    cs, bs = {L.skey(r): r for r in L.sel(rows(c), per)}, {L.skey(r): r for r in L.sel(rows(ctl_of(c)), per)}
    x = [(cls_of(cs[k]), (cs[k]["pnl"] - bs[k]["pnl"]) / 25.0) for k in keys if k in cs and k in bs]
    run, dp = [v for k, v in x if k == "runner"], [v for k, v in x if k == "deeper"]
    pay, cost = (sum(run) / len(run) if run else None), (sum(dp) / len(dp) if dp else None)
    return dict(n=len(x), runners=len(run), share=100.0 * len(run) / len(x) if x else None, pay=pay, deeper=len(dp), cost=cost, stops=sum(1 for k, _ in x if k == "stop"), net=sum(v for _, v in x),
                be=100.0 * -cost / (pay - cost) if pay and cost is not None and pay - cost > 0 else None)


def efficiency(c):
    a8 = "a8_l2" if c.endswith("_l2") else "a8_l1"
    res = {}
    for per in ("2025", "2026"):
        keys = touched(c, per)
        res[per] = dict(cell=eff(c, keys, per), a8_same=eff(a8, keys, per), a8_all=eff(a8, touched(a8, per), per))
    d = res
    ok = all(d[p]["cell"]["share"] is not None and d[p]["a8_same"]["share"] is not None and d[p]["cell"]["cost"] is not None and d[p]["a8_same"]["cost"] is not None
             and d[p]["cell"]["share"] > d[p]["a8_same"]["share"] and d[p]["cell"]["cost"] > d[p]["a8_same"]["cost"] for p in d)
    res["keeps_gain_pays_less"] = bool(ok)
    return res


def okeys(c):
    """(w, sym, level, sig_abs) -> att from short-att.csv of the cell (att 2 = the re-sell lot of rre)."""
    out, root = {}, find_root(c)
    for w in T.WINDOWS:
        b = T.ms_of(T.WINDOWS[w][0])
        for r in csv.DictReader(open(f"{root}/{w}/{c}/short-att.csv", encoding="utf-8")):
            out[(w, r["sym"], int(r["level"]), b + int(r["sig_ms"]))] = int(r["att"])
    return out


def giveups(c):
    """A8m: per trade the fate of the maker return limit (fill / given up / marketable / none), from short-orders.csv; Δ vs A8 by fate per year, fees saved."""
    a8 = c.replace("a8m", "a8")
    fate, root = {}, find_root(c)
    for w in T.WINDOWS:
        b = T.ms_of(T.WINDOWS[w][0])
        ev = {}
        for r in csv.DictReader(open(f"{root}/{w}/{c}/short-orders.csv", encoding="utf-8")):
            if r["role"] == "rt" and r["type"] == "limit":
                k = (w, r["sym"], int(r["level"]), b + int(r["sig_ms"]))
                ev.setdefault(k, set()).add("fill" if r["event"] == "fill" else r["note"] if r["event"] == "cancel" and r["note"] in ("given up", "marketable") else None)
        for k, s in ev.items():
            fate[k] = "give-up" if "given up" in s else "maker fill" if "fill" in s else "marketable" if "marketable" in s else "none"
    out = {}
    cs, bs = {L.skey(r): r for r in rows(c)}, {L.skey(r): r for r in rows(a8)}
    for per in ("2025", "2026"):
        g = {}
        for k, r in cs.items():
            if per_of(r) != per or k not in bs:
                continue
            f = fate.get(k, "no limit")
            x = g.setdefault(f, [0, 0.0, 0.0])
            x[0] += 1
            x[1] += (r["pnl"] - bs[k]["pnl"]) / 25.0
            x[2] += (bs[k]["fees"] - r["fees"]) / 25.0
        out[per] = {f: dict(n=v[0], d_pp=v[1], d_pp_month=v[1] / L.MONTHS[per], fees_saved_pp=v[2]) for f, v in g.items()}
        out[per]["fees_saved_total_pp_month"] = sum(v[2] for v in g.values()) / L.MONTHS[per]
    return out


def credit(c):
    """B cell: re-entry (att 2) P&L credited to the parent setup = the att-1 trade of the same window / symbol / level whose exit most recently precedes the re-entry entry."""
    att = okeys(c)
    rr = rows(c)
    base = [r for r in rr if att.get(L.skey(r), 1) != 2]
    re = [r for r in rr if att.get(L.skey(r), 1) == 2]
    byl = {}
    for r in base:
        byl.setdefault((r["w"], r["sym"], r["level"]), []).append(r)
    cred, un = {}, []
    for r in re:
        cand = [p for p in byl.get((r["w"], r["sym"], r["level"]), []) if p["ext"] <= r["ent"]]
        if not cand:
            un.append(r)
            continue
        p = max(cand, key=lambda z: z["ext"])
        x = cred.setdefault(L.skey(p), [])
        x.append(r)
    assert all(len(v) == 1 for v in cred.values()), "more than one re-entry per parent"
    return base, re, cred, un


def read_b(c, grp):
    base, re, cred, un = credit(c)
    a8 = {L.skey(r): r for r in rows("a8_l1")}
    ctl = {L.skey(r): r for r in rows("x_e25_cn")}
    bb = {L.skey(r): r for r in base}
    res = dict(n_re={p: sum(1 for r in re if per_of(r) == p) for p in ("2025", "2026")}, unmatched=len(un))
    for per in ("2025", "2026"):
        rp = [k for k, r in ctl.items() if per_of(r) == per and r["kind"] == "rt" and grp.get((r["w"], r["sym"], r["sig"])) == "R"]
        pse, tot = [], {"b": 0.0, "a8": 0.0, "ctl": 0.0}
        for k in rp:
            tb = (bb[k]["pnl"] if k in bb else 0.0) + sum(r["pnl"] for r in cred.get(k, []))
            ta = a8[k]["pnl"] if k in a8 else 0.0
            tc = ctl[k]["pnl"]
            pse.append(dict(pnl=tb - ta, ext=ctl[k]["ent"], mo=ctl[k]["mo"], day=ctl[k]["day"]))
            tot["b"] += tb
            tot["a8"] += ta
            tot["ctl"] += tc
        d = R.daily_sum(L.sel(pse, per), per)
        lo, hi = L.blocks_sum(d, np.random.default_rng(4242), per)
        fills = [r for r in re if per_of(r) == per]
        ko_in = [r for k, r in bb.items() if k not in ctl and per_of(r) == per]
        ko_out = [r for k, r in ctl.items() if k not in bb and per_of(r) == per]
        res[per] = dict(rpool_n=len(rp), b_minus_a8_pp_month=(tot["b"] - tot["a8"]) / 25.0 / L.MONTHS[per], lo=lo, hi=hi, b_minus_ctl_pp_month=(tot["b"] - tot["ctl"]) / 25.0 / L.MONTHS[per],
                        a8_minus_ctl_pp_month=(tot["a8"] - tot["ctl"]) / 25.0 / L.MONTHS[per], fills=len(fills), E_pp_per_fill=(sum(r["pnl"] for r in fills) / 25.0 / len(fills)) if fills else None,
                        stop_first=sum(1 for r in fills if r["kind"] == "stop"), fees_pp_per_fill=(sum(r["fees"] for r in fills) / 25.0 / len(fills)) if fills else None,
                        knock_in_n=len(ko_in), knock_in_pp_month=sum(r["pnl"] for r in ko_in) / 25.0 / L.MONTHS[per], knock_out_n=len(ko_out), knock_out_pp_month=-sum(r["pnl"] for r in ko_out) / 25.0 / L.MONTHS[per])
    return res


def has(c):
    return any(all(os.path.exists(f"{r}/{w}/{c}/short-trades.csv") for w in T.WINDOWS) for r in ROOTS)


def main():
    global S2, BC, PAIRS
    os.makedirs(OUT, exist_ok=True)
    grp = RD.groups(RD.RT)
    if os.environ.get("S2STRICT") != "1":                      # debugging on a partial run; the final read runs with S2STRICT=1 and needs every cell
        S2, BC = [c for c in S2 if has(c)], [c for c in BC if has(c)]
        PAIRS = [(x, y) for x, y in PAIRS if has(x) and has(y)]
        print("partial read (not final): cells", S2 + BC)
    ctls = list(CTL.values())
    allc = ctls + OLD + S2 + BC
    res = dict(stats={}, paired={}, pooled={}, pairs={}, groups={}, eff={}, rm={}, b={}, assertion="all cells: 16 windows, max entry day <= 2026-11-13")
    for c in allc:
        res["stats"][c] = {per: RD.stats(rows(c), per) for per in L.PER}
    for i, c in enumerate(S2 + BC):
        b = ctl_of(c)
        res["paired"][f"{c} vs {b}"] = {per: RD.paired(rows(c), rows(b), per, 5042 + i) for per in L.PER}
        res["pooled"][c] = RK.pooled(rows(c), rows(b))
        res["groups"][c] = {per: RD.by_group(rows(c), rows(b), per, grp) for per in L.PER}
    for i, (x, y) in enumerate(PAIRS):
        res["pairs"][f"{x} - {y}"] = {per: RD.paired(rows(x), rows(y), per, 6042 + i) for per in L.PER}
        res["pairs"][f"{x} - {y}"]["pooled"] = RK.pooled(rows(x), rows(y))
    for c in S2 + ["a8_l1", "a8_l2", "a9_l1", "a9_l2", "a2_l1", "a10_l1", "a11_l1"]:
        res["eff"][c] = efficiency(c)
    for c in [x for x in ("a8m_l1", "a8m_l2") if x in S2]:
        res["rm"][c] = giveups(c)
    for c in BC:
        res["b"][c] = read_b(c, grp)
    json.dump(res, open(f"{OUT}/read42.json", "w"), indent=1, default=float)
    print("ok", len(res["stats"]), "cells,", len(res["paired"]), "paired,", len(res["pairs"]), "pair reads")


if __name__ == "__main__":
    main()
