#!/usr/bin/env python3
"""TK-1107 Wave 2 · 2A: ONE reader over the stored P-PATH table for the stop rows ST-C1 · ST-A5 · ST-C2 · ST-C3 · ST-C6 and the O20 age twin. Reads `path_trades.csv` and the per-trade `path/<id>.npz` only
(no tick re-decode, no engine, no `--store-verify`); the second lot of every trade from the stored `short-lots.csv`.

  srv:  systemd-run --unit=tk1107-2a --collect -p MemoryMax=20G -p Nice=10 /data/tk592/venv/bin/python -I /data/tk1107/2a/code/tools/p42/tk1107/w2a_read.py /data/tk1107/path/out /data/tk1107/2a/out --jobs 4

Writes <out>/w2a_recs.json (per trade: info, the five rows' records) and <out>/w2a_run.json (checks, wall). Money = % of the deposit (position = deposit, no leverage), model of `w2a_lib.py`.
"""
from __future__ import annotations

import argparse
import csv
import json
import multiprocessing as mp
import os
import sys
import time

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk985"))
os.environ.setdefault("P42_TICKS25", "/data/tk1055/r/tk904w/ticks")
import ev_tape as T  # noqa: E402

import w2a_lib as W  # noqa: E402
import w2a_rules as R  # noqa: E402

ROOT55 = "/data/tk1055/run/chain/all"
ROOT_MIX = "/data/tk1036/unseen/mix"
BASE = "x_e25_cn"
KEYS = ["s_last", "s_hi", "s_lo", "s_cnt", "s_sv", "n_s", "tx_t", "tx_p", "te_t", "te_p", "btc_c", "btc_m0", "p0"] + [f"b{tf}_{k}" for tf in (60, 300, 1800, 3600) for k in ("o", "c", "cnt", "atr", "ok", "t0", "k_ent")] + ["b60_sv"]


def load_lots():
    """{(sym, level, sig ms): (lot2 flag, absolute ms of the second fill, its price e8)} of the base cell, old windows from the TK-1055 chain, n1 + fwd from the unseen mix."""
    T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", "2026-12-10")
    out = {}
    for root, ws in ((ROOT55, [w for w in T.WINDOWS if w not in ("n1", "fwd")]), (ROOT_MIX, ["n1", "fwd"])):
        for w in ws:
            p = f"{root}/{w}/{BASE}/short-lots.csv"
            if not os.path.exists(p):
                continue
            b = T.ms_of(T.WINDOWS[w][0])
            for r in csv.DictReader(open(p, encoding="utf-8")):
                f = int(r["lot2"])
                out[(r["sym"], int(r["level"]), b + int(r["sig_ms"]))] = (f, b + int(r["entry2_ms"]) if f and r["entry2_ms"] else 0, int(r["entry2_px_e8"]) if f and r["entry2_px_e8"] else 0)
    return out


def load_trades(pdir: str):
    lots = load_lots()
    rows = list(csv.DictReader(open(f"{pdir}/path_trades.csv", encoding="utf-8")))
    out, miss = [], 0
    for r in rows:
        key = (r["sym"], int(r["lvl"]), int(r["sig"]))
        if key not in lots:
            miss += 1
            continue
        f, t2, p2 = lots[key]
        out.append(dict(id=r["id"], sym=r["sym"], mo=r["mo"], day=r["day"], unseen=int(r["unseen"]), cl=r["cl"], kind=r["kind"], pnl=float(r["pnl_pct"]), e8=float(r["e8"]), L8=float(r["L8"]),
                        sig=int(r["sig"]), ent=int(r["ent"]), ext=int(r["ext"]), lot2=f, t2=t2, p2=p2, lo24=float(r["pre24_lo"]), btc1h=float(r["btc_ret_1h_bps"]) if r["btc_ret_1h_bps"] not in ("", "nan") else None,
                        mae=float(r["mae_life_bps"]), mfe=float(r["mfe_life_bps"]), life=int(r["life_ms"]), full24=int(r["full24"])))
    return out, miss


def work(args):
    tr, pdir = args
    zf = np.load(f"{pdir}/path/{tr['id']}.npz")
    z = {k: zf[k] for k in KEYS}
    tt, tp = z["tx_t"], z["tx_p"]
    j = int(np.searchsorted(tt, tr["ext"], "left"))
    tr = dict(tr)
    tr["pxe"] = float(tp[min(j, len(tp) - 1)])
    tr["pxe_found"] = int(j < len(tp))
    info = dict(pxe=tr["pxe"], pxe_found=tr["pxe_found"])
    info["mnet"] = W.lot_net_pp(tr["pxe"], tr["e8"]) + (W.lot_net_pp(tr["pxe"], tr["p2"]) if (tr["lot2"] and tr["p2"] and tr["t2"] <= tr["ext"]) else 0.0)
    # pre-entry columns cut at sig: the 1-min bars 0..14 end at the entry-minute start (same minute as sig?); pre24_lo against the prints in (sig, ent]
    info["same_min"] = int(tr["sig"] // 60000 == tr["ent"] // 60000)
    te_t, te_p = z["te_t"], z["te_p"]
    inw = (te_t > tr["sig"]) & (te_t <= tr["ent"])
    pre = te_t <= tr["sig"]
    info["n_4ms"] = int(inw.sum())
    info["lo_in_4ms"] = int(bool(inw.any() and float(te_p[inw].min()) <= tr["lo24"]))
    lo_ub = float(te_p[pre].min()) if pre.any() else float(z["p0"])
    ctx = 100.0 * (tr["e8"] - tr["lo24"]) / tr["lo24"]
    ctx_ub = 100.0 * (tr["e8"] - min(lo_ub, tr["e8"])) / min(lo_ub, tr["e8"])
    info["ctx"], info["ctx_ub"] = ctx, ctx_ub
    P = R.Path(tr, z)
    info["natr_bps"] = 1e4 * P.atr1 / tr["e8"]
    info["U"], info["U1"] = P.U, P.U1
    fires = {}
    fires.update(R.a5_fires(P))
    fires.update(R.a5_twins(P))
    fires.update(R.c2_fires(tr, z))
    fires.update(R.c6_fires(P))
    out = dict(id=tr["id"], info=info, c1=R.c1_bars(tr, z), fires=fires, age={str(k): v for k, v in R.age_records(tr, z).items()}, c2opp=R.c2_opposite(tr, z))
    if tr["cl"] == "stop":
        out["c3"] = R.c3_record(tr, z)
    else:
        out["hold"] = R.a5_hold_state(P)
    # quiet / speed facts for C6's opposite: the largest 1-s high above the fill within 10 min, in NATR
    nb = min(600, P.n)
    info["adv10_natr"] = float((P.hi[:nb].max() - tr["e8"]) / P.atr1) if nb and P.atr1 > 0 else None
    return out, tr


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("pdir")
    ap.add_argument("out")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--smoke", type=int, default=0)
    a = ap.parse_args()
    t0 = time.time()
    trades, miss = load_trades(a.pdir)
    if a.smoke:
        trades = trades[: a.smoke]
    print(f"trades {len(trades)} · lots missing {miss}", flush=True)
    os.makedirs(a.out, exist_ok=True)
    with mp.Pool(a.jobs) as pool:
        res = pool.map(work, [(t, a.pdir) for t in trades], chunksize=4)
    recs = []
    for (o, tr), t in zip(res, trades):
        o["tr"] = {k: tr[k] for k in ("id", "sym", "mo", "day", "unseen", "cl", "kind", "pnl", "e8", "L8", "sig", "ent", "ext", "lot2", "t2", "p2", "lo24", "btc1h", "mae", "mfe", "life", "pxe", "full24")}
        recs.append(o)
    json.dump(recs, open(f"{a.out}/w2a_recs.json", "w"))
    run = dict(trades=len(recs), lots_missing=miss, wall_s=round(time.time() - t0, 1), jobs=a.jobs, settings=dict(
        a5_abs=len(R.A5_ABS), a5_die=len(R.A5_DIE), a5_twin=len(R.A5_TW), a5_fav_twin=len(R.A5_FV), c2_btc=len(R.C2_B), c2_coin=len(R.C2_Y), c6_speed=len(R.C6_S), c6_notouch=len(R.C6_N), c6_price=len(R.C6_P)))
    json.dump(run, open(f"{a.out}/w2a_run.json", "w"))
    print(json.dumps(run), flush=True)


if __name__ == "__main__":
    main()
