#!/usr/bin/env python3
"""TK-1028 report (stage 2): the first-passage map from the pass output (`fp_collect.py`), read by Amendment 2 (the owner's vessel reading) and Amendments 1 / PS-1375.

Per cell (T x S, 17 x 17 with the no-take / no-stop lines), per year: the per-trade ORDER map (P(T first), E, shares of exits, ratios, funding, ties) for V0 / V1 / V4 / V2 / V3 / V5 and the
twins T0 / T1 / T3 / T2; the CAPACITY read (first-come, one position) for V0 / V1 / V4 / X8 and for every twin draw: the three vessel lines (wins = «длинная прибыль», small minuses =
«короткие убытки», stops and tails = «длинный убыток») in pp a month against the engine base; regions per vessel with price and persistence; the per-vessel nulls from the twin draws.

  srv: PYTHONPATH=/data/tk1028/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python fp_report.py <pass dir> <out dir>
"""
import csv
import datetime as dt
import json
import sys

import numpy as np

import fp_kernel as K
import lib as L

R = L.R
MONTHS, PER = R.MONTHS, R.PER
DAY = 86_400_000
EPOCH = dt.date(1970, 1, 1).toordinal()
D0 = {"2025": dt.date(2025, 8, 1).toordinal(), "2026": dt.date(2026, 1, 1).toordinal()}
ND = {"2025": 153, "2026": 317}
BASE_MONTH = {"2025": 3.05, "2026": 3.25}                  # the engine base K0N + e, pp a month (TK-1024 stored cell; cross-model)
TI = list(range(K.NT)) + [None]
SJ = list(range(K.NS)) + [None]
TLAB = [f"{x / 100:g}".replace(".", ",") for x in K.T_BP] + ["∞"]
SLAB = [f"{x / 100:g}".replace(".", ",") for x in K.S_BP] + ["∞"]
BLOCK = {(i, j) for j in range(K.NS) if 400 <= K.S_BP[j] <= 800 for i in range(K.NT) if K.T_BP[i] >= K.S_BP[j]}   # (ti, sj): S 4..8, finite T >= S
VESSELS = ("W", "S", "L")
VNAME = {"W": "wins (длинная прибыль)", "S": "small minuses (короткие убытки)", "L": "stops and tails (длинный убыток)"}
VARS = {"V0": ("base", 2, "strict", 0, K.MAKER, K.TAKER), "V1": ("base", 1, "strict", 0, K.MAKER, K.TAKER), "V4": ("base", 0, "strict", 0, K.MAKER, K.TAKER),
        "V2": ("base", 2, "touch", 0, K.MAKER, K.TAKER), "V3": ("base", 2, "strict", 0, K.MAKER_REB, K.TAKER_REB), "V5": ("base", 2, "strict", 1, K.MAKER, K.TAKER),
        "T0": ("t0", 2, "strict", 0, K.MAKER, K.TAKER), "T1": ("t0", 1, "strict", 0, K.MAKER, K.TAKER), "T3": ("t0", 0, "strict", 0, K.MAKER, K.TAKER),
        "T2": ("t2", 2, "strict", 0, K.MAKER, K.TAKER)}
rng_seed = 1028
DRAWS = 4000


def fnum(x, w=2, sign=False):
    if x is None or (isinstance(x, float) and not np.isfinite(x)):
        return "—"
    return (f"{x:+.{w}f}" if sign else f"{x:.{w}f}").replace(".", ",")


# ───────────────────────────── loading ─────────────────────────────

def load(out, nm):
    z = np.load(f"{out}/{nm}.npz")
    G = {k: z[k] for k in z.files}
    G["e8"], G["nst"] = G["e8"][:, 0], G["nst"][:, 0]
    G["fund_cum"] = np.concatenate([np.zeros((len(G["e8"]), 1)), np.cumsum(G["fund_val"], axis=1)], axis=1)
    meta = json.load(open(f"{out}/{nm}_meta.json", encoding="utf-8"))
    G["ent"] = np.array([m.get("ent", m.get("a")) for m in meta], np.int64)
    G["per"] = np.array([m["per"] for m in meta])
    G["draw"] = np.array([m.get("draw", -1) for m in meta])
    if nm == "base":
        G["fc"] = np.array([m["fc"] for m in meta], bool)
        G["wild"] = np.array([m["wild"] for m in meta], bool)
        G["pre24"] = np.array([m["pre24"] for m in meta], float)
    return G, meta


def eval_all(G, h, take, liq, maker, taker):
    return {(a, b): K.eval_cell(G, TI[a], SJ[b], h, take, liq, maker, taker) for a in range(17) for b in range(17)}


def classes(r, fund=True):
    nt = (r["net"] + (r["fund"] if fund else 0.0)) * 100.0
    Lc = (r["kind"] == 1) | (r["kind"] == 2) | (nt < -2.5)
    Wc = ~Lc & (nt > 0)
    return nt, Lc, Wc, ~Lc & ~Wc


def dayidx(ms, per):
    return np.clip(np.asarray(ms) // DAY + EPOCH - D0[per], 0, ND[per] - 1).astype(int)


# ───────────────────────────── per-trade order map ─────────────────────────────

def cell_stats(r, mask, a, b):
    """order / money stats of one cell over the rows of `mask` (already year / complete / object)."""
    m = mask & r["ok"]
    n = int(m.sum())
    out = dict(n=n)
    if n == 0:
        return out
    nt, Lc, Wc, Sc = classes(r)
    nt0 = r["net"] * 100.0
    k = r["kind"]
    for nm, c in (("T", 0), ("S", 1), ("L", 2), ("X", 3)):
        out["n" + nm] = int(((k == c) & m).sum())
        out["P" + nm] = out["n" + nm] / n
    xn = (k == 3) & m
    out["nXpos"], out["nXneg"] = int((xn & (nt > 0)).sum()), int((xn & (nt <= 0)).sum())
    out["ties"], out["inlat"] = int((r["ties"] & m).sum()), int((r["inlat"] & m).sum())
    out["E"] = float(nt[m].mean())
    out["E_nofund"] = float(nt0[m].mean())
    out["fund_n"] = int(((r["fund"] != 0) & m).sum())
    out["fund_mean"] = float((r["fund"][m] * 100).mean())
    sf = m & ((k == 1) | (k == 2))
    for nm, c in (("w", m & Wc), ("sm", m & Sc), ("L", m & Lc), ("stopfirst", sf), ("loss", m & (nt <= 0))):
        out[nm + "_n"] = int(c.sum())
        out[nm + "_avg"] = float(nt[c].mean()) if c.any() else float("nan")
    out["WR"] = out["w_n"] / n
    out["ratio_stop"] = out["w_avg"] / abs(out["stopfirst_avg"]) if out["w_n"] and out["stopfirst_n"] else float("nan")
    out["rr_mixed"] = out["w_avg"] / abs(out["loss_avg"]) if out["w_n"] and out["loss_n"] else float("nan")
    out["BE_WR"] = 1 / (1 + out["rr_mixed"]) if np.isfinite(out["rr_mixed"]) else float("nan")
    Sp = K.S_BP[SJ[b]] / 100.0 if SJ[b] is not None else None
    Tp = K.T_BP[TI[a]] / 100.0 if TI[a] is not None else None
    out["R_mean"] = out["E"] / Sp if Sp else float("nan")
    out["RW"] = Sp / (Sp + Tp) if Sp and Tp else float("nan")
    return out


def day_series(r, mask, per, ent, fund=True):
    nt, _, _, _ = classes(r, fund)
    m = mask & r["ok"]
    d = dayidx(ent[m], per)
    return np.bincount(d, weights=nt[m], minlength=ND[per]), np.bincount(d, minlength=ND[per]).astype(float)


def block_counts(nd, rng, block=7, draws=DRAWS):
    """counts matrix C (draws x days) of the 7-day-block resample (the `affected.boot_ci` scheme)."""
    k = -(-nd // block)
    st = rng.integers(0, nd - block + 1, (draws, k))
    idx = (st[:, :, None] + np.arange(block)[None, None, :]).reshape(draws, -1)[:, :nd]
    C = np.zeros((draws, nd))
    rows = np.repeat(np.arange(draws), idx.shape[1])
    np.add.at(C, (rows, idx.ravel()), 1.0)
    return C


# ───────────────────────────── capacity read (vessel lines) ─────────────────────────────

def engine_lines(rows, per):
    """the three vessel lines of engine rows by the same definitions (tails = non-stop trades < -2,5 % are in the long-loss line)."""
    rr = []
    for x in rows:
        if x["kind"] != "stop" and x["pnl"] / 25.0 < -2.5:
            x = dict(x, kind="stop")
        rr.append(x)
    return vessel_pack(R.metrics(rr, per), per, rr)


def vessel_pack(m, per, rows_eng=None, daily=None):
    mo = MONTHS[per]
    d = dict(n=m["n"], pp=m["pp"], wr=m["wr"], rehigh=m["rehigh"], sharpe=m["sharpe"], max_stops=m["max_stops_row"], max_minus=m["max_minus_row"], rr=m["rr"])
    for v, key in (("W", "win"), ("S", "small"), ("L", "stop")):
        n, s = m[key]
        d[v] = dict(n=n, sum=s, pp=s / mo, avg=(s / n if n else float("nan")))
    return d


def capacity(ent, off, nt, Lc, kind, ok, sym, per_mask, per, mo_of, day_of_ent):
    """first-come selection (one position, the engine's `fc` rule: entry ms >= busy-until) over the rows of one year; the first liquidation ends the account.
    Returns (selected indices, wiped day or None)."""
    ix = np.nonzero(per_mask & ok)[0]
    ix = ix[np.lexsort((np.array([sym[i] for i in ix]), ent[ix]))] if len(ix) else ix
    busy, sel, cum, wiped = -1, [], 0.0, None
    for i in ix:
        if ent[i] >= busy:
            sel.append(i)
            busy = ent[i] + off[i]
            cum += nt[i]
            if kind[i] == 2 or 100.0 + cum <= 0:
                wiped = dt.datetime.fromtimestamp((ent[i] + off[i]) / 1000, dt.timezone.utc).date().isoformat()
                break
    return np.array(sel, int), wiped


def cap_cell(G, meta, r, per, mask, ent_ms, syms):
    """capacity read of one cell and year: vessel pack by `report.metrics` + drawdown + the per-vessel day series."""
    nt, Lc, Wc, Sc = classes(r)
    sel, wiped = capacity(ent_ms, r["off"], nt, Lc, r["kind"], r["ok"], syms, mask & (G["per"] == per), per, None, None)
    rows = []
    for i in sel:
        rows.append(dict(pnl=float(nt[i]) * 25.0, kind="stop" if Lc[i] else "x", ext=int(ent_ms[i] + r["off"][i]), day=meta[i].get("day") or dt.datetime.fromtimestamp(
            ent_ms[i] / 1000, dt.timezone.utc).date().isoformat(), mo=meta[i]["mo"]))
    if rows:
        m = R.metrics(rows, per)
        pk = vessel_pack(m, per)
    else:
        z = dict(n=0, sum=0.0, pp=0.0, avg=float("nan"))
        pk = dict(n=0, pp=0.0, wr=0.0, rehigh=None, sharpe=None, max_stops=0, max_minus=0, rr=None, W=dict(z), S=dict(z), L=dict(z))
    ext = np.array([r_["ext"] for r_ in rows], np.int64)
    dd = dayidx(ext, per) if len(ext) else np.array([], int)
    ser = {}
    for v, c in (("W", Wc), ("S", Sc), ("L", Lc)):
        ser[v] = np.bincount(dd, weights=np.where(c[sel], nt[sel], 0.0), minlength=ND[per]) if len(sel) else np.zeros(ND[per])
    cumd = np.cumsum(sum(ser[v] for v in VESSELS))
    peak = np.maximum.accumulate(np.concatenate([[0.0], cumd]))
    pk["dd"] = float((peak[1:] - cumd).max()) if len(cumd) else 0.0
    pk["wiped"] = wiped
    pk["ser"] = ser
    pk["taken"] = int(len(sel))
    return pk


# ───────────────────────────── regions ─────────────────────────────

def components(mask):
    """side-connected components of a boolean 16 x 16 array -> list of lists of (i, j)."""
    seen, out = np.zeros_like(mask, bool), []
    for i in range(mask.shape[0]):
        for j in range(mask.shape[1]):
            if mask[i, j] and not seen[i, j]:
                comp, stack = [], [(i, j)]
                seen[i, j] = True
                while stack:
                    x, y = stack.pop()
                    comp.append((x, y))
                    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        u, w = x + dx, y + dy
                        if 0 <= u < mask.shape[0] and 0 <= w < mask.shape[1] and mask[u, w] and not seen[u, w]:
                            seen[u, w] = True
                            stack.append((u, w))
                out.append(comp)
    return out


def improved(g):
    """g[v][per] 17 x 17 arrays (pp a month vs the base) -> boolean 16 x 16 'v improved in both years' per vessel."""
    return {v: (g[v]["2025"][:16, :16] > 0) & (g[v]["2026"][:16, :16] > 0) for v in VESSELS}


def regions(g, minsize=6):
    imp = improved(g)
    out = {}
    for v in VESSELS:
        regs = [c for c in components(imp[v]) if len(c) >= minsize]
        out[v] = sorted(regs, key=len, reverse=True)
    return out


def m_block(regs):
    """the size of the largest region touching block B per vessel (0 if none) — cells are (ti, sj)."""
    return {v: max([len(c) for c in regs[v] if any(x in BLOCK for x in c)] or [0]) for v in VESSELS}


# ───────────────────────────── main ─────────────────────────────

def vessel_grid(cap):
    """cap[(a, b)][per] pack -> g[v][per] 17 x 17 = cell pp a month (per vessel) in a dict."""
    return {v: {per: np.array([[cap[(a, b)][per][v]["pp"] for b in range(17)] for a in range(17)]) for per in PER} for v in VESSELS}


def main(out, rep):
    rng = np.random.default_rng(rng_seed)
    B, Bm = load(out, "base")
    T0, T0m = load(out, "t0")
    T2, T2m = load(out, "t2")
    base_fc = B["fc"]
    syms_b = [m["sym"] for m in Bm]
    res = {}
    for name, (grp, h, take, liq, mk, tk) in VARS.items():
        G = {"base": B, "t0": T0, "t2": T2}[grp]
        res[name] = eval_all(G, h, take, liq, mk, tk)
        print("evaluated", name, flush=True)
    # ── per-trade maps
    cells = []
    stat = {}
    def masks_for(name):
        grp = VARS[name][0]
        G = {"base": B, "t0": T0, "t2": T2}[grp]
        if grp == "base":
            yield "obj", G["fc"], G
            yield "X8", G["fc"] & ~G["wild"], G
            if name == "V0":
                big = np.abs(G["pre24"]) >= 35.0
                yield "split_ge35", G["fc"] & big, G
                yield "split_lt35", G["fc"] & ~big & np.isfinite(G["pre24"]), G
        else:
            yield "obj", np.ones(len(G["e8"]), bool), G
    for name in VARS:
        for tag, mask, G in masks_for(name):
            if tag != "obj" and name != "V0":
                continue
            for per in PER:
                pm = mask & (G["per"] == per)
                for (a, b), r in res[name].items():
                    s = cell_stats(r, pm, a, b)
                    stat[(name, tag, per, a, b)] = s
                    cells.append(dict(variant=name, subset=tag, year=per, T=TLAB[a], S=SLAB[b], **{k: v for k, v in s.items()}))
    # twin draws as separate objects (A6 a): E by cell for draw d
    # ── intervals: E of V0 / T0 / T2 by day-block bootstrap on the entry-day series
    Cm = {per: block_counts(ND[per], rng) for per in PER}
    Ct0 = {per: block_counts(ND[per], rng) for per in PER}
    Ct2 = {per: block_counts(ND[per], rng) for per in PER}
    Edraw = {}
    for name, C_ in (("V0", Cm), ("T0", Ct0), ("T2", Ct2), ("V1", Cm), ("V4", Cm), ("T1", Ct0), ("T3", Ct0)):
        grp = VARS[name][0]
        G = {"base": B, "t0": T0, "t2": T2}[grp]
        for per in PER:
            mask = (G["fc"] if grp == "base" else np.ones(len(G["e8"]), bool)) & (G["per"] == per)
            sums, cnt = [], None
            for a in range(17):
                for b in range(17):
                    s, c = day_series(res[name][(a, b)], mask, per, G["ent"])
                    sums.append(s)
                    cnt = c
            S_ = np.array(sums)
            den = C_[per] @ cnt
            Edraw[(name, per)] = (C_[per] @ S_.T) / np.maximum(den, 1)[:, None]
    print("bootstrap E done", flush=True)
    # ── capacity reads
    ent_b = B["ent"]
    cap = {}
    for name in ("V0", "V1", "V4", "X8"):
        vn = "V0" if name == "X8" else name
        for a in range(17):
            for b in range(17):
                r = res[vn][(a, b)]
                cap[(name, a, b)] = {}
                for per in PER:
                    mask = np.ones(len(ent_b), bool) if name != "X8" else ~B["wild"]
                    cap[(name, a, b)][per] = cap_cell(B, Bm, r, per, mask, ent_b, syms_b)
        print("capacity", name, flush=True)
    base_rows = {per: [x for x in L.sel(L.rows("/data/tk1024/run", "x_e25_cn"), per)] for per in PER}
    ref_rows = {per: [x for x in L.sel(L.rows("/data/tk1024/run", "cn_s6p0_m2"), per)] for per in PER}
    eng = {per: engine_lines(base_rows[per], per) for per in PER}
    ref = {per: engine_lines(ref_rows[per], per) for per in PER}
    # twin draws: each draw its own first-come set
    tcap = {}
    for tname, G, meta in (("T0", T0, T0m), ("T2", T2, T2m)):
        syms = [m["sym"] for m in meta]
        for d in range(3):
            dm = G["draw"] == d
            for a in range(17):
                for b in range(17):
                    r = res[tname][(a, b)]
                    tcap[(tname, d, a, b)] = {per: cap_cell(G, meta, r, per, dm, G["ent"], syms) for per in PER}
        print("twin capacity", tname, flush=True)
    # ── g (cell - engine base), per vessel / year
    def gof(capd, key_fn):
        return {v: {per: np.array([[capd[key_fn(a, b)][per][v]["pp"] - eng[per][v]["pp"] for b in range(17)] for a in range(17)]) for per in PER} for v in VESSELS}
    g = {name: gof(cap, lambda a, b, n=name: (n, a, b)) for name in ("V0", "V1", "V4", "X8")}
    gt = {(tn, d): gof(tcap, lambda a, b, tn=tn, d=d: (tn, d, a, b)) for tn in ("T0", "T2") for d in range(3)}
    # ── bootstrap of g (V0): the base's own day series resampled with the same draws
    base_ser = {per: {v: sum_series(base_rows[per], per, v) for v in VESSELS} for per in PER}
    gdraw = {}
    for per in PER:
        for v in VESSELS:
            Vc = np.array([[cap[("V0", a, b)][per]["ser"][v] for b in range(17)] for a in range(17)]).reshape(289, -1)
            gdraw[(v, per)] = (Cm[per] @ (Vc - base_ser[per][v][None, :]).T) / MONTHS[per]
    print("bootstrap g done", flush=True)
    S = dict(B=B, Bm=Bm, T0=T0, T0m=T0m, T2=T2, T2m=T2m, res=res, stat=stat, cells=cells, Edraw=Edraw, cap=cap, tcap=tcap, g=g, gt=gt, gdraw=gdraw, eng=eng, ref=ref)
    write_all(S, out, rep)


def sum_series(rows, per, v):
    """per-day sums of one vessel line of the engine rows by exit day (same classes)."""
    s = np.zeros(ND[per])
    for x in rows:
        nt = x["pnl"] / 25.0
        c = "L" if (x["kind"] == "stop" or nt < -2.5) else ("W" if nt > 0 else "S")
        if c == v:
            s[dayidx([x["ext"]], per)[0]] += nt
    return s


# ───────────────────────────── writer ─────────────────────────────

def tbl(title, M, fmt):
    head = "| S \\ T | " + " | ".join(TLAB) + " |\n" + "|---" * 18 + "|\n"
    rows = [f"| {SLAB[b]} | " + " | ".join(fmt(M[a][b]) for a in range(17)) + " |" for b in range(17)]
    return f"\n**{title}** (rows S %, columns T %)\n\n" + head + "\n".join(rows) + "\n"


def arr(stat, name, tag, per, key):
    return [[stat.get((name, tag, per, a, b), {}).get(key, float("nan")) for b in range(17)] for a in range(17)]


def cellset(g, a, b):
    I = [v for v in VESSELS if g[v]["2025"][a][b] > 0 and g[v]["2026"][a][b] > 0]
    C = [v for v in VESSELS if g[v]["2025"][a][b] < 0 and g[v]["2026"][a][b] < 0]
    return "".join(I), "".join(C)


def pct(x):
    return "—" if x is None or not np.isfinite(x) else f"{100 * x:.0f}"


def region_text(name, regs, g, cap, gdraw=None):
    out = []
    for v in VESSELS:
        for k, comp in enumerate(regs[v]):
            tb = sorted({K.T_BP[a] / 100 for a, b in comp})
            sb = sorted({K.S_BP[b] / 100 for a, b in comp})
            inb = sum(1 for x in comp if x in BLOCK)
            pr = {u: (min(g[u][per][a][b] for per in PER for a, b in comp), max(g[u][per][a][b] for per in PER for a, b in comp)) for u in VESSELS if u != v}
            gn = [cap[(name, a, b)][per]["pp"] - 0 for per in PER for a, b in comp]
            rh = {per: [cap[(name, a, b)][per]["rehigh"] for a, b in comp if cap[(name, a, b)][per]["rehigh"] is not None] for per in PER}
            pers = "—"
            if gdraw is not None:
                idx = [a * 17 + b for a, b in comp]
                pers = f"{100 * float(((gdraw[(v, '2025')][:, idx] > 0).all(1) & (gdraw[(v, '2026')][:, idx] > 0).all(1)).mean()):.0f} %"
            price = "; ".join(f"{u}: min {fnum(lo, 2, True)} max {fnum(hi, 2, True)}" for u, (lo, hi) in pr.items())
            rhs = " · ".join(f"{per}: {min(x):.0f} / {int(np.median(x))} / {max(x):.0f}" if x else f"{per}: —" for per, x in rh.items())
            out.append(f"- {name} · vessel {v} · region {k + 1}: size {len(comp)}, T {tb[0]:g}…{tb[-1]:g} %, S {sb[0]:g}…{sb[-1]:g} %, cells in block B {inb}, persistence {pers}; price (g of the others, pp a month, both years, min / max): {price}; перехай days min / median / max {rhs}")
    return out or ["- no region of ≥ 6 cells"]


def write_all(S, out, rep):
    import os
    os.makedirs(rep, exist_ok=True)
    stat, cap, g, gt, gdraw, eng, ref, Edraw = S["stat"], S["cap"], S["g"], S["gt"], S["gdraw"], S["eng"], S["ref"], S["Edraw"]
    # E and ΔE intervals (PS-1375 §7 / §11; Critic of the result R3): 5-95 % of the day-block draws, per cell and year
    def q(x):
        return float(np.percentile(x, 5)), float(np.percentile(x, 95))
    for c in S["cells"]:
        if c["subset"] != "obj" or (c["variant"], c["year"]) not in Edraw:
            continue
        i = TLAB.index(c["T"]) * 17 + SLAB.index(c["S"])
        d = Edraw[(c["variant"], c["year"])][:, i]
        c["E_lo"], c["E_hi"] = q(d)
        if c["variant"] == "V0":
            for tn, tag in (("T0", "dE0"), ("T2", "dE2")):
                c[tag + "_lo"], c[tag + "_hi"] = q(d - Edraw[(tn, c["year"])][:, i])
    keys = []
    for c in S["cells"]:
        for k in c:
            if k not in keys:
                keys.append(k)
    with open(f"{rep}/cells.csv", "w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, fieldnames=keys)
        w.writeheader()
        w.writerows(S["cells"])
    vrows = []
    for name in ("V0", "V1", "V4", "X8"):
        for per in PER:
            for a in range(17):
                for b in range(17):
                    p = cap[(name, a, b)][per]
                    row = dict(variant=name, year=per, T=TLAB[a], S=SLAB[b], taken=p["taken"], wiped=p["wiped"] or "", net_pp=p["pp"], g_net=p["pp"] - eng[per]["pp"], perehai=p["rehigh"],
                               dd=p["dd"], wr=p["wr"], sharpe=p["sharpe"], max_stops=p["max_stops"], max_minus=p["max_minus"])
                    for v in VESSELS:
                        row.update({f"{v}_n": p[v]["n"], f"{v}_pp": p[v]["pp"], f"{v}_avg": p[v]["avg"], f"g_{v}": p[v]["pp"] - eng[per][v]["pp"]})
                        if name == "V0":
                            d = gdraw[(v, per)][:, a * 17 + b]
                            row[f"g_{v}_lo"], row[f"g_{v}_hi"] = float(np.percentile(d, 5)), float(np.percentile(d, 95))
                    vrows.append(row)
    vk = []
    for r_ in vrows:
        for k in r_:
            if k not in vk:
                vk.append(k)
    with open(f"{rep}/vessels.csv", "w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, fieldnames=vk)
        w.writeheader()
        w.writerows(vrows)
    md = ["# TK-1028 maps (generated by `tools/p42/tk1028/fp_report.py`; measured, seen data; Amendment 2 reading: vessel split vs the engine base)\n",
          "Units: per-trade tables — % of the position at the lot-0 fill per trade (simple return, VIP 3 maker 1,4 / taker 3,5 bp, slip 1 bp, funding by the engine's rows where it has them, liquidation at e × 1,90); "
          "vessel tables — pp a month of the deposit at position = deposit, no leverage, months 5 / 11, first-come one position (a model, not the engine); g = cell minus the engine base `x_e25_cn` (cross-model, not comparable at the decimal). "
          "Rows S, columns T; ∞ = no stop / no take. No cell is crowned.\n"]
    md.append("## Engine reference lines (same classes, pp a month and counts)\n")
    for nm, pk in (("engine base x_e25_cn (615 first-come rows)", eng), ("engine S 6 × M 2 `cn_s6p0_m2` (K0N)", ref)):
        for per in PER:
            p = pk[per]
            md.append(f"- {nm} {per}: wins n {p['W']['n']} Σ {fnum(p['W']['sum'], 1, True)} % ({fnum(p['W']['pp'], 2, True)} pp a month, avg {fnum(p['W']['avg'], 2, True)}) · small minuses n {p['S']['n']} Σ {fnum(p['S']['sum'], 1, True)} % ({fnum(p['S']['pp'], 2, True)}, avg {fnum(p['S']['avg'], 2, True)}) · stops and tails n {p['L']['n']} Σ {fnum(p['L']['sum'], 1, True)} % ({fnum(p['L']['pp'], 2, True)}, avg {fnum(p['L']['avg'], 2, True)}) · NET {fnum(p['pp'], 2, True)} pp a month · перехай {p['rehigh']} days")
    md.append("\n## Regions per vessel (a region = ≥ 6 side-connected cells with the vessel improved against the base in BOTH years)\n")
    regsV = {nm: regions(g[nm]) for nm in g}
    for nm in ("V0", "V1", "V4", "X8"):
        md.append(f"\n**{nm}** — m_B (largest region touching block B of 45 cells): " + ", ".join(f"{v} {m_block(regsV[nm])[v]}" for v in VESSELS))
        md.extend(region_text(nm, regsV[nm], g[nm], cap, gdraw if nm == "V0" else None))
    md.append("\n## Nulls: each twin draw is its own first-come set, compared with the same engine base (Amendment 1 A6 a)\n")
    for (tn, d), gg in gt.items():
        rg = regions(gg)
        md.append(f"- {tn} draw {d}: " + " · ".join(f"{v}: {len(rg[v])} regions, largest {max([len(c) for c in rg[v]] or [0])}, m_B {m_block(rg)[v]}" for v in VESSELS))
    # info columns: the PP / BT of PS-1375 and the three readings
    E = {nm: {per: np.array(arr(stat, nm, "obj", per, "E")) for per in PER} for nm in ("V0", "V1", "V4", "V2", "V3", "V5", "T0", "T1", "T3", "T2")}
    md.append("\n## Info columns (not the reading): PS-1375 PP / BT, Amendment 1 readings (a) (b) (c)\n")
    for nm in ("V0", "V1", "V4", "V2", "V3", "V5"):
        pp_ = (E[nm]["2025"][:16, :16] > 0) & (E[nm]["2026"][:16, :16] > 0)
        comps = [c for c in components(pp_) if len(c) >= 6]
        md.append(f"- {nm}: PP cells {int(pp_.sum())} of 256, regions ≥ 6: {len(comps)}, largest {max([len(c) for c in comps] or [0])}, in block B: {sum(1 for x in BLOCK if pp_[x])} of 45")
    for tn in ("T0", "T2", "T1", "T3"):
        pp_ = (E[tn]["2025"][:16, :16] > 0) & (E[tn]["2026"][:16, :16] > 0)
        comps = [c for c in components(pp_) if len(c) >= 6]
        md.append(f"- {tn} (twin, E per trade): PP cells {int(pp_.sum())} of 256, regions ≥ 6: {len(comps)}, largest {max([len(c) for c in comps] or [0])}, in block B: {sum(1 for x in BLOCK if pp_[x])}")
    bt0 = (E["V0"]["2025"] - E["T0"]["2025"] > 0) & (E["V0"]["2026"] - E["T0"]["2026"] > 0)
    bt2 = (E["V0"]["2025"] - E["T2"]["2025"] > 0) & (E["V0"]["2026"] - E["T2"]["2026"] > 0)
    md.append(f"- V0 cells with ΔE > 0 in both years: against T0 {int(bt0[:16, :16].sum())} of 256, against T2 {int(bt2[:16, :16].sum())}, against both {int((bt0 & bt2)[:16, :16].sum())}")
    ra = np.zeros((17, 17), bool)
    rb, rc = ra.copy(), ra.copy()
    for a in range(17):
        for b in range(17):
            s25, s26 = stat.get(("V0", "obj", "2025", a, b), {}), stat.get(("V0", "obj", "2026", a, b), {})
            ra[a][b] = s25.get("E", -1) > 0 and s26.get("E", -1) > 0
            rb[a][b] = ra[a][b] and s25.get("ratio_stop", 0) >= 1 and s26.get("ratio_stop", 0) >= 1
            rc[a][b] = cap[("V0", a, b)]["2025"]["pp"] >= BASE_MONTH["2025"] and cap[("V0", a, b)]["2026"]["pp"] >= BASE_MONTH["2026"]
    for nm, M in (("(a) E > 0 both years", ra), ("(b) (a) and avg win / abs(avg stop-first loss) ≥ 1", rb), ("(c) model month % ≥ base in both years (+3,05 · +3,25)", rc)):
        md.append(f"- reading {nm}: {int(M[:16, :16].sum())} of 256 cells, in block B {sum(1 for x in BLOCK if M[x])} of 45")
    ties = max(s.get("ties", 0) for k, s in stat.items() if k[0] == "V0" and k[1] == "obj")
    inl = max(s.get("inlat", 0) for k, s in stat.items() if k[0] == "V0" and k[1] == "obj")
    md.append(f"- V0: ties (equal ms take-through vs stop trigger) max over cells {ties}; take inside the stop latency max over cells {inl}")
    mism = sum(1 for s_ in stat.values() if s_.get("n", 0) and s_["n"] != s_["nT"] + s_["nS"] + s_["nL"] + s_["nX"])
    md.append(f"- G4: cells (all variants, subsets, years) where n ≠ take + stop + liquidation + time exits: {mism} of {len(stat)}")
    # tables (V0 base)
    md.append("\n## Per-trade order map, V0 (24 h, strict take), object = 615 base trades, per year\n")
    for per in PER:
        md.append(tbl(f"P(T first), % — {per}", arr(stat, "V0", "obj", per, "PT"), pct))
    for per in PER:
        md.append(tbl(f"P(stop or liquidation first), % — {per}", [[(stat.get(("V0", "obj", per, a, b), {}).get("PS", float('nan')) + stat.get(("V0", "obj", per, a, b), {}).get("PL", float('nan'))) for b in range(17)] for a in range(17)], pct))
    for per in PER:
        md.append(tbl(f"E, % per trade — {per}", E["V0"][per].tolist(), lambda x: fnum(x, 2, True)))
    for tn in ("T0", "T2"):
        for per in PER:
            md.append(tbl(f"ΔE = E − E({tn}), % per trade — {per}", (E["V0"][per] - E[tn][per]).tolist(), lambda x: fnum(x, 2, True)))
    # intervals of E and ΔE (5-95 % of 4 000 seven-day block draws of the entry days; the V0 and twin draws are independent)
    def iv(name, per):
        D = Edraw[(name, per)]
        return np.percentile(D, 5, axis=0).reshape(17, 17), np.percentile(D, 95, axis=0).reshape(17, 17)
    lo0 = {per: iv("V0", per)[0] for per in PER}
    hi0 = {per: iv("V0", per)[1] for per in PER}
    for per in PER:
        md.append(tbl(f"E, % per trade, 5–95 % day-block interval — {per}", [[(lo0[per][a, b], hi0[per][a, b]) for b in range(17)] for a in range(17)], lambda x: f"[{fnum(x[0], 2, True)}; {fnum(x[1], 2, True)}]"))
    dl = {}
    for tn in ("T0",):
        for per in PER:
            D = Edraw[("V0", per)] - Edraw[(tn, per)]
            dl[(tn, per)] = np.percentile(D, 5, axis=0).reshape(17, 17), np.percentile(D, 95, axis=0).reshape(17, 17)
            md.append(tbl(f"ΔE vs T0, % per trade, 5–95 % interval — {per}", [[(dl[(tn, per)][0][a, b], dl[(tn, per)][1][a, b]) for b in range(17)] for a in range(17)], lambda x: f"[{fnum(x[0], 2, True)}; {fnum(x[1], 2, True)}]"))
    fin = (slice(0, 16), slice(0, 16))
    both_E = (lo0["2025"][fin] > 0) & (lo0["2026"][fin] > 0)
    both_d = (dl[("T0", "2025")][0][fin] > 0) & (dl[("T0", "2026")][0][fin] > 0)
    md.append("\n## Intervals of the per-trade E (V0, finite cells)\n")
    md.append(f"- E interval above 0: 2025 {int((lo0['2025'][fin] > 0).sum())} of 256 cells, 2026 {int((lo0['2026'][fin] > 0).sum())}, both years {int(both_E.sum())}; interval below 0: 2025 {int((hi0['2025'][fin] < 0).sum())}, 2026 {int((hi0['2026'][fin] < 0).sum())}")
    md.append(f"- ΔE vs T0 interval above 0: 2025 {int((dl[('T0', '2025')][0][fin] > 0).sum())} of 256 cells, 2026 {int((dl[('T0', '2026')][0][fin] > 0).sum())}, both years {int(both_d.sum())}")
    md.append(f"- in block B (45 cells): E interval above 0 in 2025 {sum(1 for x in BLOCK if lo0['2025'][x] > 0)}, in 2026 {sum(1 for x in BLOCK if lo0['2026'][x] > 0)}; ΔE vs T0 above 0 in 2025 {sum(1 for x in BLOCK if dl[('T0', '2025')][0][x] > 0)}, in 2026 {sum(1 for x in BLOCK if dl[('T0', '2026')][0][x] > 0)}")
    # Sharpe against the engine in the capacity read (R1)
    sh_eng = {per: eng[per]["sharpe"] for per in PER}
    cnt_sh = sum(1 for a in range(17) for b in range(17) if all(cap[("V0", a, b)][per]["sharpe"] > sh_eng[per] for per in PER))
    md.append(f"- capacity read: Sharpe above the engine base (2025 {sh_eng['2025']:.2f} · 2026 {sh_eng['2026']:.2f}) in both years in {cnt_sh} of 289 cells")
    md.append("\n## Vessel maps, V0: g = cell − engine base, pp a month (positive = this vessel pays more / loses less)\n")
    for v in VESSELS:
        for per in PER:
            md.append(tbl(f"g_{v} — {VNAME[v]} — {per}", g["V0"][v][per].tolist(), lambda x: fnum(x, 1, True)))
    for per in PER:
        md.append(tbl(f"g_NET = model month % minus base — {per}", [[cap[("V0", a, b)][per]["pp"] - eng[per]["pp"] for b in range(17)] for a in range(17)], lambda x: fnum(x, 1, True)))
    md.append(tbl("improved vessels in both years (W wins, S small minuses, L stops and tails)", [[cellset(g["V0"], a, b)[0] or "·" for b in range(17)] for a in range(17)], str))
    md.append(tbl("worsened vessels in both years (the cost)", [[cellset(g["V0"], a, b)[1] or "·" for b in range(17)] for a in range(17)], str))
    for per in PER:
        md.append(tbl(f"перехай, days (exit-day axis) — {per}", [[cap[("V0", a, b)][per]["rehigh"] if cap[("V0", a, b)][per]["rehigh"] is not None else float('nan') for b in range(17)] for a in range(17)], lambda x: "—" if not np.isfinite(x) else f"{x:.0f}"))
    for per in PER:
        md.append(tbl(f"trades taken (first-come) / wiped — {per}", [[f"{cap[('V0', a, b)][per]['taken']}{'W' if cap[('V0', a, b)][per]['wiped'] else ''}" for b in range(17)] for a in range(17)], str))
    open(f"{rep}/maps.md", "w", encoding="utf-8").write("\n".join(md))
    json.dump(dict(eng={per: {k: v for k, v in eng[per].items()} for per in PER}, ref={per: {k: v for k, v in ref[per].items()} for per in PER}), open(f"{rep}/eng_ref.json", "w"), default=str)
    print("written", rep, flush=True)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
