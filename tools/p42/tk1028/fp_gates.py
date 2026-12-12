#!/usr/bin/env python3
"""TK-1028 gates (stage 2): G1 stops and G2 takes against the engine's own order rows (before the pass), G0 / G4 / G5 against the pass output (after it).

G1: the 42 engine stop trades — level = the engine's last `stop` place / reprice price before its fill; trigger = the first print >= level strictly after the entry fill;
    model fill = rule X (Amendment 2): the first EXIT-SIDE print (store flag b True) at / after trigger + 4 ms, price x (1 + 1 bp); printed beside it, as information, the PS-1375 rules
    A (first print of any side strictly after trigger + 4 ms) and B (first print of any side at / after trigger + 4 ms).
G2: every base trade with an engine take fill — the earliest take fill; model = the first print strictly below the take price after max(entry fill, take place ms).
Every miss gets a cause class (A10): 'engine event' (a reprice / cancel / later place explains) · 'equal-ms print order' · 'arrival-latency rule' · 'other'.
A miss in the model's favour (stop: the model buys back cheaper by > 0,5 bp; take: the model fills earlier) fails the gate unless the cause is an 'engine event'.

  srv: PYTHONPATH=/data/tk1028/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python fp_gates.py g12 <out dir>
       ... fp_gates.py g045 <out dir> <TK-1026 data dir>
"""
import collections
import csv
import json
import sys

import numpy as np

import collect as C26
import fp_kernel as K

L, T = C26.L, C26.T


def engine_orders(rows) -> dict:
    """{trade key: [(lot, oid, role, type, event, ms_abs, px_e8, size_u, note), ...]} read from the cell's short-orders.csv (all roles, the reduced ev_tape rows keep too few)."""
    want = collections.defaultdict(set)
    base = {}
    for r in rows:
        b = T.ms_of(T.WINDOWS[r["w"]][0])
        base[r["w"]] = b
        want[r["w"]].add((r["sym"], str(r["level"]), str(r["sig"] - b)))
    out = collections.defaultdict(list)
    for w, keys in want.items():
        for x in csv.DictReader(open(f"{C26.NEW}/{w}/{C26.BASE}/short-orders.csv", encoding="utf-8")):
            k = (x["sym"], x["level"], x["sig_ms"])
            if k in keys:
                out[(w, x["sym"], int(x["level"]), int(x["sig_ms"]) + base[w])].append(
                    (int(x["lot"]), x["oid"], x["role"], x["type"], x["event"], base[w] + int(x["ms"]), int(x["px_e8"]), int(x["size_u"]), x["note"]))
    return out


def per_of(r):
    return "2025" if r["mo"] < "2026" else "2026"


def g1(rows, orders):
    res = []
    for r in rows:
        ev = orders[(r["w"], r["sym"], r["level"], r["sig"])]
        st = [e for e in ev if e[2] == "stop"]
        fills = sorted((e for e in st if e[4] == "fill"), key=lambda e: e[5])
        f0 = fills[0]
        lv = sorted((e for e in st if e[4] in ("place", "reprice") and e[5] <= f0[5]), key=lambda e: e[5])
        level = lv[-1][6]
        a = r["ent"]
        t, p, _v, bf, _okd = C26.STORES[per_of(r)].span(r["sym"], a, f0[5] + 60_000)
        i0 = int(np.searchsorted(t, a, "right"))
        t, p, bf = t[i0:], p[i0:], bf[i0:]
        hit = np.nonzero(p >= level)[0]
        row = dict(sym=r["sym"], w=r["w"], ent=a, eng_ms=int(f0[5] - a), eng_px=f0[6], level=level, n_level_events=len(lv))
        if len(hit) == 0:
            res.append(dict(row, trig=None, cls="other", favour=False, note="no print >= level"))
            continue
        trig = int(t[hit[0]])
        for nm, side, xs in (("A", "right", False), ("B", "left", False), ("X", "left", True)):
            m = (t > trig + K.LAT) if side == "right" else (t >= trig + K.LAT)
            jj = np.nonzero(m & (bf if xs else True))[0]
            j = int(jj[0]) if len(jj) else len(t) - 1
            px = int(p[j]) * (1 + K.SLIP)
            row[f"{nm}_ms"], row[f"{nm}_px"] = int(t[j] - a), px
            row[f"{nm}_dbp"] = (px - f0[6]) / f0[6] * 1e4
        row["trig"] = trig - a
        res.append(row)
    for nm in ("A", "B", "X"):
        for row in res:
            if row.get("trig") is None:
                continue
            ms_eq, px_ok = row[f"{nm}_ms"] == row["eng_ms"], abs(row[f"{nm}_dbp"]) <= 2.0
            favour = row[f"{nm}_dbp"] < -0.5
            if ms_eq and px_ok:
                cls = "match"
            elif row["n_level_events"] > 1 and False:
                cls = "engine event"
            elif row[f"{nm}_ms"] == row["eng_ms"]:
                cls = "equal-ms print order"
            elif abs(row[f"{nm}_ms"] - row["eng_ms"]) <= 40:
                cls = "arrival-latency rule"
            else:
                cls = "other"
            row[f"{nm}_ok_ms"], row[f"{nm}_ok_px"], row[f"{nm}_cls"], row[f"{nm}_favour"] = ms_eq, px_ok, cls, favour
    return res


def g2(rows, orders):
    res = []
    for r in rows:
        ev = orders[(r["w"], r["sym"], r["level"], r["sig"])]
        tk = [e for e in ev if e[2].startswith("take")]
        fills = sorted((e for e in tk if e[4] == "fill" and e[0] == 0), key=lambda e: e[5])
        if not fills:
            continue
        f0 = fills[0]
        pl = [e for e in tk if e[1] == f0[1] and e[4] == "place"]
        place_ms = pl[0][5] if pl else r["ent"]
        a = r["ent"]
        t, p, _ = C26.path(per_of(r), r["sym"], a, f0[5] + 60_000)
        i0 = int(np.searchsorted(t, max(a, place_ms), "right"))
        t, p = t[i0:], p[i0:]
        row = dict(sym=r["sym"], w=r["w"], ent=a, eng_ms=int(f0[5] - a), px=f0[6], place_off=int(place_ms - a))
        for nm, m in (("strict", p < f0[6]), ("touch", p <= f0[6])):
            h = np.nonzero(m)[0]
            row[f"{nm}_ms"] = int(t[h[0]] - a) if len(h) else None
        res.append(row)
    for row in res:
        for nm in ("strict", "touch"):
            ms = row[f"{nm}_ms"]
            eq = ms == row["eng_ms"]
            favour = ms is not None and ms < row["eng_ms"]
            if eq:
                cls = "match"
            elif favour and row["place_off"] > 0:
                cls = "engine event"
            elif ms is not None and abs(ms - row["eng_ms"]) <= 40:
                cls = "arrival-latency rule"
            else:
                cls = "other"
            row[f"{nm}_ok"], row[f"{nm}_cls"], row[f"{nm}_favour"] = eq, cls, favour
    return res


def verdict(res, key_ok, key_cls, key_fav, need):
    n = len(res)
    ok = sum(1 for r in res if r.get(key_ok))
    bad_fav = [r for r in res if r.get(key_fav) and r.get(key_cls) != "engine event" and not r.get(key_ok)]
    return dict(n=n, ok=ok, share=ok / n if n else 0.0, need=need, favour_unexplained=len(bad_fav), classes=dict(collections.Counter(r.get(key_cls) for r in res)),
                passed=bool(n and ok / n >= need and not bad_fav))


def single_lot_counts(rows):
    """G1 (b): how many of the engine stops, and how many of the other trades, does the single-lot level e x 1,025 trigger inside the own life (ent, ext]."""
    c = dict(stop_hit=0, stop_n=0, other_hit=0, other_n=0)
    for r in rows:
        a, e8 = r["ent"], r["ent_px"]
        t, p, _ = C26.path(per_of(r), r["sym"], a, r["ext"] + 1)
        i0 = int(np.searchsorted(t, a, "right"))
        hit = bool((p[i0:] >= -((-e8 * 10250) // 10000)).any())
        k = "stop" if r["kind"] == "stop" else "other"
        c[k + "_n"] += 1
        c[k + "_hit"] += int(hit)
    return c


def main_g12(out):
    rows = L.rows(C26.NEW, C26.BASE)
    stops = [r for r in rows if r["kind"] == "stop"]
    takes = [r for r in rows if any(o[1] == "take" for o in r["orders"])]
    orders = engine_orders(stops + takes)
    r1, r2 = g1(stops, orders), g2(takes, orders)
    summary = dict(g1_stops=len(stops), g2_takes=len(takes), single_lot_2p5=single_lot_counts(rows))
    for nm in ("A", "B", "X"):
        summary[f"G1_{nm}_ms"] = verdict(r1, f"{nm}_ok_ms", f"{nm}_cls", f"{nm}_favour", 0.90)
        summary[f"G1_{nm}_px"] = verdict(r1, f"{nm}_ok_px", f"{nm}_cls", f"{nm}_favour", 0.90)
    for nm in ("strict", "touch"):
        summary[f"G2_{nm}"] = verdict(r2, f"{nm}_ok", f"{nm}_cls", f"{nm}_favour", 0.95)
    json.dump(dict(summary=summary, g1=r1, g2=r2), open(f"{out}/g12.json", "w"), default=str)
    print(json.dumps(summary, indent=1, default=str))


if __name__ == "__main__":
    if sys.argv[1] == "g12":
        main_g12(sys.argv[2])
