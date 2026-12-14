#!/usr/bin/env python3
"""TK-1055 producer + step-0 print pass (one read of the stored prints, NO engine run; ticks < 14.11.2026 only through ev_tape.Store).

Per setup of the base pool (626 rows, 615 first-come) the raw far-part path from the lot-0 fill is read once and kept: the next first-come base entry `t_n`, the far-stop prints for S in 3 / 4 / 6 %, the +kR touch for k 4 / 6 / 8 / 10 (first print <= fill x (1 - k x 2,5 %)),
and the A-pre far-part end for every (k, S) pair exactly as `apre_rows53.one` (first of stop / touch / next entry / 24 h cap; market exit = first print >= decision + 4 ms; exit cost 4,5 bps once; raw, before fees / funding / engine fills).
Also the far MAE of the p10k6 life (max print / fill - 1 up to the end of the far part under S 6, k 6, pre-emption).
Outputs (out dir): pass55.json (per setup), xe55.csv (engine file P42_XE: ids 41 / 42 = apre_rows53 rows, 43 / 44 / 45 = touch k 4 / 8 / 10 or next entry, whichever is first).

  srv: PYTHONPATH=/data/tk1055/code:/data/tk1053/code:/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python pass55.py <out dir>      (one process, read only)
"""
import json
import os
import sys

import numpy as np

import apre_rows53 as AP
import common45 as K

CAP = AP.CAP
KS = (4, 6, 8, 10)
SS = (3, 4, 6)
XE_ID = {4: 43, 6: 41, 8: 44, 10: 45}


def one_multi(r, nxt):
    a, e = r["ent"], r["ent_px"]
    tt, pp, _v, _b, _okd = K.STORES[r["per"]].span(r["sym"], a, a + CAP)
    if len(tt) == 0:
        return None
    full = bool(a + CAP <= K.T.LAST_MS)
    i_s = {S: AP.first_ge_i(pp, e * (1 + S / 100.0)) for S in SS}
    i_t = {k: AP.first_le_i(pp, e * (1 - k * K.R_PCT / 100.0)) for k in KS}
    t_s = {S: (int(tt[i]) if i >= 0 else None) for S, i in i_s.items()}
    t_t = {k: (int(tt[i]) if i >= 0 else None) for k, i in i_t.items()}
    t_n = nxt if (nxt is not None and nxt < a + CAP) else None

    def ret_at(t):
        j = min(int(np.searchsorted(tt, t + K.LAT, "left")), len(tt) - 1)
        return 100.0 * (1 - pp[j] / e)

    def close(S, rows_t):
        ev = [(t_s[S], "stop")] if t_s[S] is not None else []
        ev += [(t, nm) for t, nm in rows_t if t is not None]
        if not ev:
            return ["cap", 100.0 * (1 - pp[-1] / e) - AP.EXIT_COST, None]
        ev.sort(key=lambda x: x[0])
        t, nm = ev[0]
        if nm == "stop":
            return ["stop", 100.0 * (1 - pp[i_s[S]] / e) - AP.EXIT_COST, t]
        return [nm, ret_at(t) - AP.EXIT_COST, t]
    ap = {f"k{k}s{S}": close(S, [(t_t[k], "take"), (t_n, "pre")]) for k in KS for S in SS}
    aph0 = {f"s{S}": close(S, [(t_n, "pre")]) for S in SS}
    h0 = {f"s{S}": close(S, []) for S in SS}
    end6 = ap["k6s6"][2]
    jend = len(tt) - 1 if end6 is None else min(int(np.searchsorted(tt, end6, "right")) - 1, len(tt) - 1)
    mae6 = 100.0 * (float(np.max(pp[:jend + 1])) / e - 1.0)
    return dict(full=full, t_t=t_t, t_s=t_s, t_n=t_n, ap=ap, aph0=aph0, h0=h0, mae6=mae6, nxt_h=(None if nxt is None else (nxt - a) / K.HOUR))


def main(out):
    os.makedirs(out, exist_ok=True)
    pool = K.pool()
    nxts = AP.next_entries(pool)
    res = []
    for i, (r, nx) in enumerate(zip(pool, nxts)):
        x = one_multi(r, nx)
        res.append(dict(sym=r["sym"], sig=r["sig"], per=r["per"], fc=int(r["fc"]), ent=r["ent"], day=r["day"], w=r["w"], level=r["level"], x=x))
        if i % 100 == 0:
            print(f"{i}/{len(pool)}", flush=True)
    json.dump(res, open(f"{out}/pass55.json", "w"))
    rows = []
    for k in KS:
        touch = {(y["sym"], y["sig"]): y["x"]["t_t"][k] for y in res if y["x"] and y["x"]["t_t"][k] is not None}
        for c, sym, sig, t in AP.rows_for(pool, nxts, touch):
            if c == 41:
                rows.append((XE_ID[k], sym, sig, t))
            elif k == 6:
                rows.append((42, sym, sig, t))
    with open(f"{out}/xe55.csv", "w") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for c, sym, sig, t in sorted(rows):
            f.write(f"{c},{sym},{sig},{t}\n")
    ids = {c: sum(1 for x in rows if x[0] == c) for c in sorted({x[0] for x in rows})}
    print("rows by id", ids, "setups", len(res), "full-window", sum(1 for y in res if y["x"] and y["x"]["full"]))


if __name__ == "__main__":
    main(sys.argv[1])
