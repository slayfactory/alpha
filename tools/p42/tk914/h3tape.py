#!/usr/bin/env python3
"""TK-914: the TK-871 H3 no-progress exit on the K0N / K5N trades of 2025 + 2026 (tape replay, the tk871_tape convention).

  /data/tk592/venv/bin/python h3tape.py <tk911 trades.csv> <engine run root /data/tk914/run> <out.csv> [jobs]

Per base trade (orders of the TK-914 engine run, cells cn / c5n, --keep-orders): lots from the order log (tk865 dissect.lots_of), lot 1 = first filled lot,
u = ladder unit of lot 1 (engine NATR as a price fraction, (tp1 − tp8) / (5·tp1 − tp8)), mpp_T = max favourable move (price down) over entry < t ≤ entry + T in % of the lot-1 entry.
Cell H3 (TK-871 «engine NATR 0,3 × T 60 s»): if mpp_60 < 0,3 · u, every lot open at T is closed by a market buy (trigger = first print ≥ entry + T, fill = first
buyer-aggressor print ≥ trigger + 4 ms, × (1 + 1 bp)); takes filled before T stay; a lot whose engine exit is at or before T keeps the engine result; a lot not yet
opened at T never opens. Money = engine net × 5 (500 $ margin, lev 5); fees = owner's tariff (taker 3,5 / maker 1,4 bps, −10 % refund). Base net reconciled to the engine.
Ticks: /data/tk901/tick-store (≤ 11.12.2025), /data/p42-tk599/tick-store (≥ 12.12.2025) via tk911/tick.py.
"""
from __future__ import annotations

import csv
import datetime as dt
import os
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk911"))
import tick as TK  # noqa: E402

FEE_T, FEE_M, REFUND = 3.5e-4, 1.4e-4, 0.9
SLIP, LAT, X_U, T_S = 1e-4, 4, 0.3, 60
T_DESC = [10, 30, 60]


def lots_of(ods, base):
    L = {}
    for o in ods:
        j = int(o["lot"])
        d = L.setdefault(j, dict(takes_px=[], takes_fill=[], exit=None, entry=None))
        ev, role, ms, px = o["event"], o["role"], base + int(o["ms"]), int(o["px_e8"])
        if role in ("e1", "e2") and ev == "fill":
            d["entry"] = (ms, px, int(o["size_u"]))
        elif role.startswith("take") and ev == "place":
            d["takes_px"].append(px)
        elif role.startswith("take") and ev == "fill":
            d["takes_fill"].append((ms, px, int(o["size_u"])))
        elif ev == "fill" and role not in ("e1", "e2"):
            d["exit"] = (ms, px, int(o["size_u"]), role)
    return {j: d for j, d in L.items() if d["entry"] is not None}


def lot_exit_ms(d):
    if d["exit"]:
        return d["exit"][0]
    return d["takes_fill"][-1][0] if d["takes_fill"] else d["entry"][0]


def lot_net(d, upto=None, xpx=None):
    """net (lev 1) of a lot; with upto/xpx: takes filled ≤ upto kept, the rest closed at xpx (taker)."""
    ems, epx, N = d["entry"]
    gross, fee, filled = 0.0, N * FEE_T * REFUND / 1e6, 0
    for (tm, p, s) in d["takes_fill"]:
        if upto is None or tm <= upto:
            gross += s / 1e6 * (1 - p / epx)
            fee += s / 1e6 * FEE_M * REFUND
            filled += s
    if upto is None:
        if d["exit"]:
            _, p, s, _ = d["exit"]
            gross += s / 1e6 * (1 - p / epx)
            fee += s / 1e6 * FEE_T * REFUND
    else:
        rem = max(N - filled, 0)
        gross += rem / 1e6 * (1 - xpx / epx)
        fee += rem / 1e6 * FEE_T * REFUND
    return gross - fee


def one(job):
    key, sym, base, L, eng_net = job
    js = sorted(L)
    e0 = min(L[j]["entry"][0] for j in js)
    j1 = [j for j in js if L[j]["entry"][0] == e0][0]
    epx1 = L[j1]["entry"][1]
    tp = L[j1]["takes_px"]
    u = (tp[0] - tp[-1]) / (5.0 * tp[0] - tp[-1]) if len(tp) >= 2 else float("nan")
    sp = TK.Tape("fut", sym).span(e0 + 1, e0 + (T_S + 65) * 1000)
    row = dict(key=key, u=u, base_net=sum(lot_net(L[j]) for j in js) * 5, eng_net=eng_net * 5, tape=int(sp is not None))
    if sp is None:
        row.update(h3=0, h3_net=row["eng_net"], mpp_10=float("nan"), mpp_30=float("nan"), mpp_60=float("nan"), nopen=0, ncancel=0)
        return row
    t, p, _, tb = sp
    for T in T_DESC:
        m = t <= e0 + T * 1000
        row[f"mpp_{T}"] = max(0.0, (1 - float(p[m].min()) / epx1) * 100) if m.any() else 0.0
    fire = row["mpp_60"] < X_U * u * 100
    Ta = e0 + T_S * 1000
    net, nopen, ncancel = 0.0, 0, 0
    fl = None
    i = int(np.searchsorted(t, Ta, "left"))
    if i < len(t):
        due = t[i] + LAT
        k = i + int(np.argmax((t[i:] >= due) & tb[i:])) if ((t[i:] >= due) & tb[i:]).any() else len(t) - 1
        fl = float(p[k]) * (1 + SLIP)
    for j in js:
        d = L[j]
        if not fire:
            net += lot_net(d)
            continue
        if d["entry"][0] > Ta:
            ncancel += 1
            continue
        if lot_exit_ms(d) <= Ta or fl is None:
            net += lot_net(d)
            continue
        nopen += 1
        net += lot_net(d, Ta, fl)
    row.update(h3=int(fire and (nopen + ncancel) > 0), h3_net=net * 5, nopen=nopen, ncancel=ncancel)
    return row


def main(trades, run, out, jobs=6):
    T = list(csv.DictReader(open(trades)))
    need = {}
    for r in T:
        need.setdefault((r["w"], r["cell"]), set()).add((r["sym"], int(r["sig_min"])))
    jl = []
    for (w, cell), keys in sorted(need.items()):
        d = f"{run}/fwd/{cell}" if w == "fwd" else f"{run}/hist/{w}/{cell}"
        t0 = next(r["t0"] for r in T if r["w"] == w)
        base = int(dt.datetime.fromisoformat(t0).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
        eng = {(x["sym"], int(x["sig_min"])): float(x["net"]) for x in csv.DictReader(open(f"{d}/short-trades.csv"))}
        ods = {}
        for o in csv.DictReader(open(f"{d}/short-orders.csv")):
            k = (o["sym"], int(o["sig_ms"]) // 60000)
            if k in keys:
                ods.setdefault(k, []).append(o)
        for k in keys:
            jl.append((f"{w}|{cell}|{k[0]}|{k[1]}", k[0], base, lots_of(ods.get(k, []), base), eng[k]))
    with ProcessPoolExecutor(jobs) as ex:
        rows = list(ex.map(one, jl, chunksize=8))
    dev = max(abs(r["base_net"] - r["eng_net"]) for r in rows)
    with open(out, "w", newline="") as f:
        w = csv.DictWriter(f, list(rows[0].keys()))
        w.writeheader()
        w.writerows(rows)
    print("trades", len(rows), "no tape", sum(1 - r["tape"] for r in rows), "fired", sum(r["h3"] for r in rows), "max |base − engine| $", round(dev, 4))


if __name__ == "__main__":
    main(*sys.argv[1:4], *([int(sys.argv[4])] if len(sys.argv) > 4 else []))
