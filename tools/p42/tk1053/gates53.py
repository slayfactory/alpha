#!/usr/bin/env python3
"""TK-1053 gates on the m02 smoke (`--keep-orders`) and the batch outputs (protocol section 11).
  G0-e  maker `fz`: every far take fill of the cell k10n30: fill price = the limit level; fill ms = the first print STRICTLY through the level at or after the lot's entry (± 1 print); lot-1 level offset printed.
  G0-f  share: far notional of every lot = fp % of the lot (stop rows of the far part and `tx` fills), the main ladder sizes of the cell = the base's absolute sizes, the main part's fills up to the base exit = the base's
        fills (role, lot, ms, price), the setups where a market row closed the main part before the base exit are listed. Cells s10k6 / s20k6 / s33k6 of the smoke.
  G0-h  A-pre: every row t <= the next first-come base entry (by construction, counted); a row later than the far part's own end changes nothing against the H0 cell (p10h0 / p10k6 vs h0_10 on the setups whose
        row lies after the H0 exit: identical trade rows); the base's 615 keys present in the A-pre cells (the reader prints lost and overlap).

  srv: PYTHONPATH=/data/tk1053/code:/data/tk1045/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python gates53.py <smoke run root (holds m02/<cell>)> <batch b run root (holds <window>/<cell>)> <xe53.csv> <apre out dir>
"""
import csv
import sys

import numpy as np

import common45 as K
import ev_tape as T


def orders(root, w, cell):
    out = {}
    for r in csv.DictReader(open(f"{root}/{w}/{cell}/short-orders.csv")):
        out.setdefault((r["sym"], r["level"], r["sig_ms"]), []).append(r)
    return out


def trades(root, w, cell):
    return {(r["sym"], r["level"], r["sig_ms"]): r for r in csv.DictReader(open(f"{root}/{w}/{cell}/short-trades.csv"))}


def g0e(root, w="m02", cell="k10n30", fp=10):
    od = orders(root, w, cell)
    b = T.ms_of(T.WINDOWS[w][0])
    st = K.STORES[T.period_of(w)]
    n = ok_px = ok_ms = off1 = 0
    off = []
    e1, e2 = [], []
    for key, rows in od.items():
        lot_e = {}
        for r in rows:
            if r["role"] in ("e1", "e2") and r["event"] == "fill":
                lot_e[r["lot"]] = (int(r["size_u"]), int(r["ms"]), int(r["px_e8"]))
        if "0" in lot_e and "1" in lot_e:
            e1.append((lot_e["1"][2] - lot_e["0"][2]) / lot_e["0"][2] * 100.0)
        places = {}
        for r in rows:
            if r["role"] in ("take1", "take2") and r["event"] == "place" and int(r["px_e8"]) > 0:
                places[(r["lot"], r["role"], r["oid"])] = r
        for r in rows:
            if r["role"] in ("take1", "take2") and r["event"] == "fill" and r["lot"] in lot_e:
                far_half = lot_e[r["lot"]][0] * fp // 100 // 2
                if abs(int(r["size_u"]) - far_half) > 1:
                    continue                                  # the main ladder, not the far take
                p = places.get((r["lot"], r["role"], r["oid"]))
                if p is None:
                    continue
                n += 1
                lvl = int(p["px_e8"])
                ok_px += int(r["px_e8"]) == lvl
                a = b + int(p["ms"])
                tt, pp, _v, _b, _o = st.span(key[0], a, b + int(r["ms"]) + 60_000)
                m = pp < lvl
                j = int(np.argmax(m)) if m.any() else -1
                exp = int(tt[j]) if j >= 0 else -1
                d = (b + int(r["ms"])) - exp
                ok_ms += d == 0
                off1 += (d != 0 and j >= 0 and abs(int(np.searchsorted(tt, b + int(r["ms"]), "left")) - j) <= 1)
                off.append(d)
    off0 = [float(np.median(e1))] if e1 else [float("nan")]
    print(f"G0-e {cell} {w}: far take fills {n}; fill price = the limit level {ok_px}; fill ms = the first strictly-through print {ok_ms}; within 1 print (not equal) {off1}; max |diff| ms {max(map(abs, off)) if off else '-'}; "
          f"lot-1 vs lot-0 entry price, per-setup median offset {off0[0]:+.2f} % (e2 at the level − d)")
    return n, ok_px, ok_ms


def g0f(root, w, cell, fp, base="x_e25_cn"):
    oc, ob = orders(root, w, cell), orders(root, w, base)
    tc, tb = trades(root, w, cell), trades(root, w, base)
    n = ok_far = ok_lad = ok_fill = bad_fill = early = 0
    far_bad = []
    for key, rows in oc.items():
        if key not in ob:
            continue
        n += 1
        lot_e = {r["lot"]: int(r["size_u"]) for r in rows if r["role"] in ("e1", "e2") and r["event"] == "fill"}
        # far stop rows (place, note entry) sizes: the far part's stop = fp % of the lot
        ok = True
        for lot, E in lot_e.items():
            far = [int(r["size_u"]) for r in rows if r["lot"] == lot and r["role"] == "stop" and r["event"] == "place" and r["note"] == "entry" and abs(int(r["size_u"]) - E * fp // 100) <= 1]
            ok &= len(far) >= 1
        ok_far += ok
        if not ok:
            far_bad.append(key)
        sizes = lambda rr: sorted((r["lot"], r["role"], int(r["size_u"])) for r in rr if r["event"] == "place" and r["role"].startswith("take") and int(r["px_e8"]) > 0 and r["note"] == "ladder" and r["oid"] in tuple("01234567"))   # noqa: E731
        ok_lad += int(sizes(oc[key]) == sizes(ob[key]))
        bx = int(tb[key]["exit_ms"])
        fb = sorted((r["lot"], r["role"], int(r["ms"]), int(r["px_e8"])) for r in ob[key] if r["event"] == "fill" and int(r["ms"]) <= bx and r["role"] not in ("e1", "e2"))
        fcell = [(r["lot"], r["role"], int(r["ms"]), int(r["px_e8"])) for r in rows if r["event"] == "fill" and int(r["ms"]) <= bx and r["role"] not in ("e1", "e2")]
        tx_early = any(r["role"] == "tx" and r["event"] == "fill" and int(r["ms"]) <= bx for r in rows)
        if tx_early:
            early += 1
        elif all(f in fcell for f in fb):
            ok_fill += 1
        else:
            bad_fill += 1
    print(f"G0-f {cell} {w}: setups {n}; far part = {fp} % of the lot (stop rows) {ok_far}; main ladder sizes = base {ok_lad}; main part's fills up to the base exit = the base's fills {ok_fill}; "
          f"differing {bad_fill}; a market row closed the main part before the base exit {early}")


def g0h(root, xe, w_list, apre):
    rows41, rows42 = {}, {}
    for r in csv.DictReader(open(xe)):
        if r["cell"] in ("41", "42"):
            (rows41 if r["cell"] == "41" else rows42)[(r["sym"], r["sig_ms"])] = int(r["t_ms"])
    tot = same = diff = tot_after = 0
    for cell, rows in (("p10h0", rows42), ("p10k6", rows41)):
        tot = same = diff = 0
        for w in w_list:
            b = T.ms_of(T.WINDOWS[w][0])
            th, tc = trades(root, w, "h0_10"), trades(root, w, cell)
            for key, h in th.items():
                t = rows.get((key[0], str(int(key[2]) + b)))
                if t is None or key not in tc:
                    continue
                if t > b + int(h["exit_ms"]):                # the row lies after the H0 far part's own end: the cell must equal H0
                    tot += 1
                    same += all(tc[key][c] == h[c] for c in ("entry_ms", "exit_ms", "kind", "net"))
                    diff += not all(tc[key][c] == h[c] for c in ("entry_ms", "exit_ms", "kind", "net"))
        print(f"G0-h {cell} vs h0_10: setups whose row lies after the H0 exit {tot}; identical trade rows {same}; differing {diff}")


def g0f_linear(root):
    """G0-f falsifier, two readings. (1) per trade on the same keys (the exact statement of the share model: net_i(s) - base_i is linear in the share): d20 - 2 d10 and d33 - 3.3 d10, % of the deposit per trade,
    count of keys, mean / max absolute deviation and the pooled sum in pp a month. (2) the protocol's pooled-Δ form (|Δ20 - 2 Δ10| > 0.15, |Δ33 - 3.3 Δ10| > 0.25) printed for reading A: it carries the share-independent
    displacement term (+1,10 pp a month at ANY share), so it trips by the model's own numbers (+0,05 / +1,21 / +2,71); the affine prediction a + b x fp is what the engine is compared with."""
    import lib as L
    import lib53 as Z
    base_all = Z.all_rows(root, "x_e25_cn")
    base = Z.reading_a(base_all)
    bk = {Z.key(r): r["pnl"] / 25.0 for r in base_all}
    out = []
    for stem in ("h0_{}", "s{}k4", "s{}k5", "s{}k6", "s{}k8", "k{}n20", "k{}n25", "k{}n30", "k{}n40"):
        rows = {s: {Z.key(r): r["pnl"] / 25.0 for r in Z.all_rows(root, stem.format(s))} for s in (10, 20, 33)}
        ks = [k for k in bk if all(k in rows[s] for s in rows)]
        dev20 = np.array([(rows[20][k] - bk[k]) - 2 * (rows[10][k] - bk[k]) for k in ks])
        dev33 = np.array([(rows[33][k] - bk[k]) - 3.3 * (rows[10][k] - bk[k]) for k in ks])
        d = {s: L.pp(Z.reading_a(Z.all_rows(root, stem.format(s))), "2025") * 5 / 16 + L.pp(Z.reading_a(Z.all_rows(root, stem.format(s))), "2026") * 11 / 16 - (L.pp(base, "2025") * 5 / 16 + L.pp(base, "2026") * 11 / 16) for s in (10, 20, 33)}
        out.append(f"| {stem.format('·')} | {len(ks)} | {np.mean(np.abs(dev20)):.4f} / {np.max(np.abs(dev20)):.3f} | {np.mean(np.abs(dev33)):.4f} / {np.max(np.abs(dev33)):.3f} | "
                   f"{dev20.sum() / 16:+.3f} / {dev33.sum() / 16:+.3f} | {d[10]:+.2f} / {d[20]:+.2f} / {d[33]:+.2f} | {abs(d[20] - 2 * d[10]):.2f} / {abs(d[33] - 3.3 * d[10]):.2f} |")
    print("G0-f linearity (rows: engine cells at fp 10 / 20 / 33; % of the deposit per trade, pp a month):")
    print("| family | keys in all 3 | per trade |d20 - 2 d10| mean / max | |d33 - 3.3 d10| mean / max | pooled sum of deviations d20 / d33 (pp a month) | reading A Δ pooled 10 / 20 / 33 | protocol form |Δ20 - 2Δ10| / |Δ33 - 3.3Δ10| |")
    print("|---|---|---|---|---|---|---|")
    print("\n".join(out))


def g0d_natr(root, w="m02", cell="k10n30", base="x_e25_cn", N=30, fp=10, lim=20):
    """G0-d (NATR level): the producer's T level (fill x (1 - N x NATR %), NATR = (fill - first ladder take) / fill of the BASE cell lot 0) against the engine's own far-take limit of the cell `k10n<N>` (lot 0 place price)."""
    oc, ob = orders(root, w, cell), orders(root, w, base)
    n = ok = 0
    diffs = []
    for key, rows in oc.items():
        if key not in ob or n >= lim:
            continue
        fill = [int(r["px_e8"]) for r in ob[key] if r["lot"] == "0" and r["role"] == "e1" and r["event"] == "fill"]
        tk1 = [int(r["px_e8"]) for r in ob[key] if r["lot"] == "0" and r["role"] == "take1" and r["event"] == "place" and int(r["px_e8"]) > 0]
        e1 = [int(r["size_u"]) for r in rows if r["lot"] == "0" and r["role"] == "e1" and r["event"] == "fill"]
        far = [int(r["px_e8"]) for r in rows if r["lot"] == "0" and r["role"] == "take1" and r["event"] == "place" and int(r["px_e8"]) > 0 and int(r["size_u"]) == e1[0] * fp // 100 // 2] if e1 else []
        if not (fill and tk1 and far):
            continue
        natr = (fill[0] - tk1[0]) / fill[0]
        lvl = fill[0] * (1 - N * natr)
        n += 1
        diffs.append(abs(far[0] - lvl) / fill[0] * 1e4)
        ok += abs(far[0] - lvl) <= max(2, fill[0] // 20000)
    print(f"G0-d NATR level {cell} {w}: setups {n}; the producer's level within 0,5 bp of the engine's far-take limit {ok}; max |diff| {max(diffs) if diffs else float('nan'):.2f} bps of the fill")


if __name__ == "__main__":
    smoke, bb, xe, apre = sys.argv[1:5]
    g0e(smoke)
    g0d_natr(smoke)
    for c, fp in (("s10k6", 10), ("s20k6", 20), ("s33k6", 33)):
        g0f(smoke, "m02", c, fp)
    g0h(bb, xe, list(K.WINS), apre)
    g0f_linear(bb)
