#!/usr/bin/env python3
"""TK-935: the shapes seen on the 160 microscope pictures, defined mechanically (prereg — Chronicle, written after the looking stage and
before this count), measured on every ok event of the TK-930 windows and counted by outcome vs expected.

  python3 shapes.py measure <rundir> <geom.csv> <out.csv> [jobs]   # outcome-blind measures per event
  python3 shapes.py count <measures.csv> <out.md>                   # flags + tables (outcome joined here)

Reference moment R (the same for every event): trades — the signal t (the price is E, 10–30 bps above L); held touches — the first
trade at <= the nominal entry E = L · (1 + median trades' entry distance) inside [t − 60 s, t] (the moment the touch was where a
trade would have been signalled); no such trade -> no R («no data»). All «before» measures use only data < R.
"""
import collections
import csv
import os
import sys
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import micro  # noqa: E402
import pressure  # noqa: E402

OUTS = ["win", "loss", "stop", "touch"]
NAMES = {"win": "win", "loss": "small minus", "stop": "stop", "touch": "held touch"}


def ref_time(meta, z):
    if meta["ev"] == "trade":
        return int(meta["t"])
    L = float(meta["L"])
    E = L * (1 + micro.NOMINAL["E"] / 1e4)
    t = int(meta["t"])
    m = (z["tr_t"] >= t - 60_000) & (z["tr_t"] <= t) & (z["tr_px"] <= E)
    return int(z["tr_t"][np.where(m)[0][0]]) if m.any() else None


def measure(meta):
    try:
        z = micro.clean(dict(np.load(f"{micro.RUN}/w/{meta['sym']}-{meta['t']}.npz")))
        R = ref_time(meta, z)
        base = dict(sym=meta["sym"], t=meta["t"], t_in=meta["t_in"], ev=meta["ev"], src=meta["src"], out=meta["out"], pnl=meta["pnl"],
                    day=meta["day"], R=R)
        if R is None:
            base["error"] = "no R"
            return base
        if R - (int(meta["t"]) - 60_000) < 30_000:
            base["short_pre"] = 1  # touches: less than 30 s of window before R
        mr = dict(meta, t=R)
        f, _ = micro.facts_full(mr, z, False)
        p = pressure.pressure(mr, z)
        out = dict(base)
        for k, v in f.items():
            if k not in out and k != "desc":
                out[k] = v
        for k, v in p.items():
            if k not in out:
                out[k] = v
        return out
    except Exception as ex:  # noqa: BLE001 — counted, never silent
        return dict(sym=meta["sym"], t=meta["t"], out=meta["out"], error=f"{type(ex).__name__}: {ex}")


def do_measure(rundir, gpath, out, jobs):
    micro.RUN = rundir
    micro.GEOM, micro.NOMINAL = micro.load_geom(gpath)
    ok = micro.ok_metas(rundir)
    with Pool(jobs, initializer=_init, initargs=(rundir, gpath)) as p:
        rows = p.map(measure, ok, chunksize=1)
    keys = []
    for r in rows:
        keys += [x for x in r if x not in keys]
    with open(out, "w", newline="") as fo:
        w = csv.DictWriter(fo, keys)
        w.writeheader()
        w.writerows(rows)
    print(f"{len(rows)} rows, errors {collections.Counter(r.get('error', 'ok')[:20] for r in rows)}")


def _init(rundir, gpath):
    micro.RUN = rundir
    micro.GEOM, micro.NOMINAL = micro.load_geom(gpath)


# ───────────── flags (prereg definitions) ─────────────

def x(r, k):
    v = r.get(k)
    if v in (None, "", "None"):
        return None
    try:
        return float(v)
    except ValueError:
        return None


def sm(r, keys):
    v = [x(r, k) for k in keys]
    return sum(a for a in v if a is not None)


def pre(r, name, buckets):
    return sm(r, [f"{b}_{name}" for b in buckets])


B30 = ["b-3", "b-2", "b-1"]  # [R − 30 s, R)
B60 = ["b-6", "b-5", "b-4"]  # [R − 60 s, R − 30 s) — the event's own baseline
B10 = ["b-1"]


def ratio(a, b):
    return None if a is None or b is None or b <= 0 else a / b


def flags(r, q):
    """r = one event's measures; q = outcome-blind quartile cuts over all events. Returns {shape: True / False / None (no data)}."""
    F = {}
    zb, zu, za, za30 = x(r, "Zbr_t"), x(r, "Zur_t"), x(r, "Zar_t"), x(r, "Za_m30")
    # S1 thick bids between the price and L
    F["S1 thick bids between price and L"] = None if zb is None else zb >= 2
    # S2 a bid wall right under the price above L (the price «parked» on it)
    wb, wbb = x(r, "Wb_r_t"), x(r, "Wb_bps_t")
    F["S2 bid wall under the price, above L"] = None if zb is None else (wb is not None and wb >= 5 and wbb is not None and wbb <= 15)
    # S3 asks stacking down onto the price in the last 30 s
    a_now = x(r, "Za_t")
    F["S3 asks stacking onto the price"] = None if a_now is None or za30 is None or za is None else (za30 > 0 and a_now / za30 >= 1.5 and za >= 1.5)
    # S4 thin gap under L to the take
    F["S4 thin gap under L to the take"] = None if zu is None else zu <= 0.5
    # S5 ask wall above the entry (a single level >= 10 × normal within 100 bps above E)
    am, ab = x(r, "Amax_r_t"), x(r, "Amax_bps_t")
    F["S5 ask wall within 100 bps above E"] = None if am is None else (am >= 10 and ab is not None and ab <= 100)
    # S6 bids under L pulled before R (Zu down >= 50 % in the last 30 s)
    zu30, zu0 = x(r, "Zu_m30"), x(r, "Zu_t")
    F["S6 bids under L pulled before R"] = None if not zu30 or zu0 is None else zu0 / zu30 <= 0.5
    # S7 taker-sell burst into R
    s10, b10 = pre(r, "taker_sell", B10), pre(r, "taker_buy", B10)
    sbase = pre(r, "taker_sell", B60 + ["b-3", "b-2"]) / 5
    F["S7 taker-sell burst in the last 10 s"] = None if r.get("b-1_rows") in (None, "") else (s10 >= 3 * sbase and s10 >= 2 * b10 and s10 > 0)
    # S8 sells absorbed (best bid holds) in the last 10 s
    ab10 = x(r, "b-1_absorb")
    F["S8 sells absorbed at the best bid"] = None if ab10 is None else (ab10 >= 0.7 and s10 >= b10)
    # S9 / S10 blinking («моргание») share of updates in the last 30 s, top quartile
    rows30 = pre(r, "rows", B30)
    bl_b = sm(r, [f"{b}_blink_n_{z}" for b in B30 for z in ("bnear", "bL", "bunder")])
    bl_a = sm(r, [f"{b}_blink_n_{z}" for b in B30 for z in ("anear", "aabove")])
    F["S9 blinking bids (top 25 %)"] = None if rows30 <= 0 else bl_b / rows30 >= q["blink_b"]
    F["S10 blinking asks (top 25 %)"] = None if rows30 <= 0 else bl_a / rows30 >= q["blink_a"]
    # S11 iceberg refill on bids near the price / at L in the last 30 s
    fill = sm(r, [f"{b}_fill_{z}" for b in B30 for z in ("bnear", "bL")])
    refill = sm(r, [f"{b}_refill_{z}" for b in B30 for z in ("bnear", "bL")])
    F["S11 iceberg refill on bids"] = None if rows30 <= 0 else (fill > 0 and refill >= 0.5 * fill)
    fa = sm(r, [f"{b}_fill_anear" for b in B30])
    ra = sm(r, [f"{b}_refill_anear" for b in B30])
    F["S12 iceberg refill on asks"] = None if rows30 <= 0 else (fa > 0 and ra >= 0.5 * fa)
    # S13 / S14 ladders (layering) in the last 30 s
    F["S13 ask ladder (layering)"] = None if rows30 <= 0 else pre(r, "ladder_a", B30) >= 1
    F["S14 bid ladder (layering)"] = None if rows30 <= 0 else pre(r, "ladder_b", B30) >= 1
    # S15 quote stuffing: update rate in the last 10 s >= 3 × the baseline
    r10, r60 = x(r, "b-1_rate"), sm(r, [f"{b}_rate" for b in B60]) / 3
    F["S15 update-rate surge (stuffing)"] = None if r10 is None or r60 <= 0 else r10 >= 3 * r60
    # S16 / S17 queue at the best price in the last 10 s
    im = x(r, "b-1_imb")
    F["S16 ask-heavy top of book"] = None if im is None else im <= -0.5
    F["S17 bid-heavy top of book"] = None if im is None else im >= 0.5
    # S18 quiet tape: taker $ in the last 60 s in the bottom quartile (÷ the coin's normal level)
    tot = pre(r, "taker_sell", B60 + B30) + pre(r, "taker_buy", B60 + B30)
    F["S18 quiet tape (bottom 25 %)"] = None if r.get("b-1_rows") in (None, "") else tot <= q["quiet"]
    # S19 cancels near the price dominate on the bid side (bids pulled > added) in the last 30 s
    cb = sm(r, [f"{b}_cancel_{z}" for b in B30 for z in ("bnear", "bL")])
    ad = sm(r, [f"{b}_add_{z}" for b in B30 for z in ("bnear", "bL")])
    F["S19 bids near the price pulled > added"] = None if rows30 <= 0 or ad + cb <= 0 else cb >= 1.2 * ad
    # amendment L-799: S1–S5 with the picture's unit (÷ the coin's mean $ per tick within 1 %, not the per-distance median)
    zbm, zum, zam = x(r, "Zbrm_t"), x(r, "Zurm_t"), x(r, "Zarm_t")
    F["S1m thick bids between price and L (mean unit)"] = None if zbm is None else zbm >= 2
    wm, wmb = x(r, "Wbm_r_t"), x(r, "Wbm_bps_t")
    F["S2m bid wall under the price, above L (mean unit)"] = None if r.get("Wbm_r_t") is None and zbm is None else (wm is not None and wm >= 5 and wmb is not None and wmb <= 15)
    F["S3m asks stacking onto the price (mean unit)"] = None if a_now is None or za30 is None or zam is None else (za30 > 0 and a_now / za30 >= 1.5 and zam >= 1.5)
    F["S4m thin gap under L to the take (mean unit)"] = None if zum is None else zum <= 0.5
    amm, amb = x(r, "Amm_r_t"), x(r, "Amm_bps_t")
    F["S5m ask wall within 100 bps above E (mean unit)"] = None if r.get("Amm_r_t") in (None, "") else (amm >= 10 and amb is not None and amb <= 100)
    # after R (descriptive; not an entry sign): where the price stopped and what stood there
    lo, lr = x(r, "lo_pct"), x(r, "lo_r")
    E = x(r, "E")
    L = x(r, "L")
    if lo is not None and E and L:
        above_l = lo > 100 * 3 * x(r, "tick") / L
        F["A1 after R: low above L on a bid wall (>= 3 ×)"] = above_l and lr is not None and lr >= 3
        F["A2 after R: low above L, no wall"] = above_l and not (lr is not None and lr >= 3)
    else:
        F["A1 after R: low above L on a bid wall (>= 3 ×)"] = F["A2 after R: low above L, no wall"] = None
    s5, b5 = x(r, "sell_post10"), x(r, "buy_post10")
    F["A3 after R: buyers >= sellers in the first 10 s"] = None if s5 is None else (b5 or 0) >= s5
    return F


def quartiles(rows):
    bb, ba, qt = [], [], []
    for r in rows:
        rows30 = pre(r, "rows", B30)
        if rows30 > 0:
            bb.append(sm(r, [f"{b}_blink_n_{z}" for b in B30 for z in ("bnear", "bL", "bunder")]) / rows30)
            ba.append(sm(r, [f"{b}_blink_n_{z}" for b in B30 for z in ("anear", "aabove")]) / rows30)
        if r.get("b-1_rows") not in (None, ""):
            qt.append(pre(r, "taker_sell", B60 + B30) + pre(r, "taker_buy", B60 + B30))
    return dict(blink_b=float(np.percentile(bb, 75)), blink_a=float(np.percentile(ba, 75)), quiet=float(np.percentile(qt, 25)))


def do_count(path, out):
    rows = [r for r in csv.DictReader(open(path)) if not r.get("error")]
    allr = list(csv.DictReader(open(path)))
    q = quartiles(rows)  # outcome-blind cuts
    fl = [(r, flags(r, q)) for r in rows]
    names = list(fl[0][1])
    md = ["# TK-935 shape counts (generated by tools/p42/tk935/shapes.py)", "",
          f"Events: {len(allr)} measured, {len(rows)} with a reference moment R; skipped: "
          + ", ".join(f"{k} {v}" for k, v in collections.Counter(r.get('error') for r in allr if r.get('error')).items()), "",
          f"Outcome-blind cuts: blinking bids share >= {q['blink_b']:.4f}, blinking asks >= {q['blink_a']:.4f} of updates in [R − 30 s, R); "
          f"quiet tape <= {q['quiet']:.1f} normal levels of taker $ in [R − 60 s, R).", "",
          "Expected = shape total × the outcome's share among events with data (no difference). Trades: wins / small minuses / stops, "
          "expected among the 3 trade outcomes; held touches separately (vs trades + touches).", "",
          "| shape | n with shape | win n (exp) · $ | small minus n (exp) · $ | stop n (exp) · $ | held touch n (exp) | stops cut % vs trades cut % |",
          "|---|---|---|---|---|---|---|"]
    per = []
    for nm in names:
        d = [(r, f[nm]) for r, f in fl if f[nm] is not None]
        tr = [(r, v) for r, v in d if r["out"] in ("win", "loss", "stop")]
        n_tr = len(tr)
        hit_tr = [r for r, v in tr if v]
        cnt = collections.Counter(r["out"] for r in hit_tr)
        tot = collections.Counter(r["out"] for r, _ in tr)
        usd = collections.defaultdict(float)
        for r in hit_tr:
            usd[r["out"]] += float(r["pnl"])
        cells = []
        for o in ("win", "loss", "stop"):
            e = len(hit_tr) * tot[o] / n_tr if n_tr else 0
            cells.append(f"{cnt[o]} ({e:.1f}) · {usd[o]:+.0f} $")
        allc = collections.Counter(r["out"] for r, _ in d)
        hit_all = [r for r, v in d if v]
        ea = len(hit_all) * allc["touch"] / len(d) if d else 0
        th = sum(1 for r in hit_all if r["out"] == "touch")
        sc = 100 * cnt["stop"] / tot["stop"] if tot["stop"] else 0
        tc = 100 * len(hit_tr) / n_tr if n_tr else 0
        md.append(f"| {nm} | {len(hit_all)} of {len(d)} | " + " | ".join(cells) + f" | {th} ({ea:.1f}) | {sc:.0f} % vs {tc:.0f} % |")
        per.append((nm, cnt, tot, len(hit_tr), n_tr))
    md += ["", "Years (second view): stops n (exp) with the shape, 2025 / 2026:", ""]
    for nm in names:
        parts = []
        for y in ("2025", "2026"):
            d = [(r, f[nm]) for r, f in fl if f[nm] is not None and r["out"] in ("win", "loss", "stop") and r["day"].startswith(y)]
            h = [r for r, v in d if v]
            ns = sum(1 for r, _ in d if r["out"] == "stop")
            hs = sum(1 for r in h if r["out"] == "stop")
            hw = sum(1 for r in h if r["out"] == "win")
            nw = sum(1 for r, _ in d if r["out"] == "win")
            e = len(h) * ns / len(d) if d else 0
            ew = len(h) * nw / len(d) if d else 0
            parts.append(f"{y} stops {hs} ({e:.1f}), wins {hw} ({ew:.1f})")
        md.append(f"- {nm}: " + " · ".join(parts))
    open(out, "w").write("\n".join(md) + "\n")
    with open(out.replace(".md", "-flags.csv"), "w", newline="") as fo:
        w = csv.writer(fo)
        w.writerow(["sym", "t", "ev", "out", "pnl", "day"] + names)
        for r, f in fl:
            w.writerow([r["sym"], r["t"], r["ev"], r["out"], r["pnl"], r["day"]] + ["" if f[n] is None else int(f[n]) for n in names])
    print("\n".join(md))


if __name__ == "__main__":
    a = sys.argv
    if a[1] == "measure":
        do_measure(a[2], a[3], a[4], int(a[5]) if len(a) > 5 else 2)
    else:
        do_count(a[2], a[3])
