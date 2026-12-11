#!/usr/bin/env python3
"""TK-1002: chatter variants of the 60-s stuck-short rule on the whole period 01.08.2025-10.12.2026 — the tape model beside the engine rows (srv).

  python3 -I model.py <tape dir> <out dir>        (srv, unit tk1002-model; /data/tk1002/code, /data/tk996/code, /data/tk991/code on the path; TK985_CODE default)
Engine rows = the rule cell (a) as stored (`rows.py`); only trades that (a) leaves alone and a looser variant fires on are re-priced (tape model of the TK-996 critic: `stall_count.reentry`, `counts.cap`, the money formulas of
`stall_count.money`; +1 bp a market leg). S1 (one re-entry, `ride`) emits two rows like the engine (the exit, the re-entry that rides to the original exit). First-come is recomputed over all rows of the cell.
Writes <out>/model.json: per (shape, line): the engine rows, the decision flags of every candidate, the variant rows. `report.py` reads it.
"""
from __future__ import annotations

import collections
import json
import os
import sys

import numpy as np

for p in ("/data/tk1002/code", "/data/tk996/code", "/data/tk991/code"):
    sys.path.insert(0, p)
import rows as R  # noqa: E402
import stall_count as S  # noqa: E402

K, Cn, C, T = S.K, S.Cn, S.C, R.T
N = 60
COST = 1.0
VARIANTS = ("a", "b", "c", "e", "f")
HOLD = {"b": 5, "c": 15}
CLOSE_GE = {"a": 1.0, "b": 1.0, "c": 1.0, "e": 1.0, "f": 0.999}      # close of bar ke+60 >= entry x this


def longest_run(flags) -> int:
    best = cur = 0
    for f in flags:
        cur = cur + 1 if f else 0
        best = max(best, cur)
    return best


def decide(t, sv) -> dict | None:
    """per-trade flags of the 60-s decision on the tape; None = not decidable (not open at the 61st second / tape too short)."""
    ke, ent, px = t.ke, t.ent_px / 1e8, t.px
    tau = (t.b0 + ke + N + 1) * 1000
    if t.ext <= tau or ke + N >= len(px["last"]):
        return None
    a, b = ke + 1, ke + N + 1
    last = px["last"]
    ow = last[a:b] < ent * 0.999
    a0 = max(0, ke - 1800)
    c = np.concatenate([[0.0], np.cumsum(sv[a0:ke])])
    roll = c[N:] - c[:-N]
    x = float(sv[ke + 1:ke + N + 1].sum())
    busy = bool(len(roll) and x > 0 and x >= float(np.median(roll)))
    return dict(untouched=bool(not (px["lo"][a:b] <= t.L).any()), run=longest_run(ow), ever=bool(ow.any()), close=float(last[ke + N] / ent), busy=busy, sell_x=x)


def fires(d: dict, v: str) -> bool:
    if d is None or not d["untouched"] or not d["busy"]:
        return False
    if d["close"] < CLOSE_GE[v]:
        return False
    if v == "a":
        return not d["ever"]
    if v in HOLD:
        return d["run"] < HOLD[v]
    return True


def meta_of(r: dict, tm: dict) -> dict:
    m = {k: tm[k] for k in ("b0", "n")}
    m.update(id=r["id"], line="both", cl=r["cl"], w=r["w"], sym=r["sym"], sig=r["sig"], ent=r["ent"], ext=r["ext"], kind=r["kind"], mo=r["mo"], period=r["period"], pnl=r["pnl"], ent_px=r["ent_px"],
             level=r["level"], level_e8=r["level_e8"], orders=r["orders"], day=r["day"])
    return m


def reprice(t, ctxs, shape: str) -> dict | None:
    """the counterfactual of an exit at the end of bar ke+60 (the TK-996 critic's `state_exit`, `stall_count.money`): rows to add / replace."""
    b1 = t.ke + N
    cp = Cn.cap(t, ctxs, b1)
    if cp is None:
        return None
    ctx = ctxs.get(t)
    t_ms = int((t.b0 + b1 + 1) * 1000)
    f = sum(C.remaining(L, t_ms) for k, L in ctx.lots.items() if k >= 0 and L["ent_ms"] < t_ms) / S.TOT
    ent, px1 = t.ent_px / 1e8, cp["px"]
    base = t.pnl / 25.0
    no = cp["cf"] / 25.0 - base - 0.01 * COST * f
    out = dict(f=f, base=base, no=no, ride=None, ms=cp["ms"], px=px1, adv_bps=(px1 - ent) / ent * 1e4)
    if shape == "S1":
        r1 = S.reentry(t, b1)
        if r1 is not None and r1[0] != "dead" and r1[0] < t.xe:
            k, f1 = r1
            out["ride"] = 0.01 * f * ((f1 - px1) / ent * 1e4 - S.FEE_RT - 2 * COST)
            out["re_s"] = int(k - b1)
    return out


def variant_rows(rows: list, shape: str, v: str, rp: dict) -> list:
    """engine rows with the newly fired trades of variant v re-priced; first-come recomputed."""
    out = []
    for r in rows:
        x = rp.get((r["id"], r["cell"]))
        if x is None or not fires_cache[(r["id"], r["cell"], v)]:
            out.append(dict(r))
            continue
        e = dict(r, kind="sb", pnl=(x["base"] + x["no"]) * 25.0, ext=x["ms"], new=True, dlt=x["no"])
        e["cl"] = "win" if e["pnl"] > 0 else "small"
        if x["ride"] is not None:
            tot = x["base"] + x["ride"]
            e2 = dict(r, pnl=(tot - (x["base"] + x["no"])) * 25.0, ent=x["ms"], re=True, new=True, dlt=x["ride"] - x["no"])
            e2["cl"] = "stop" if r["kind"] == "stop" else ("win" if e2["pnl"] > 0 else "small")
            e["dlt"] = x["ride"]
            e2["dlt"] = 0.0
            out += [e, e2]
        else:
            out.append(e)
    return R.first_come(out)


fires_cache: dict = {}


def main(tape: str, out: str) -> None:
    os.makedirs(out, exist_ok=True)
    metas = {m["id"]: m for m in (json.loads(ln) for ln in open(f"{tape}/meta.jsonl", encoding="utf-8"))}
    ctxs = Cn.Ctxs(tape)
    setups: dict = {}
    res = dict(cells={}, gate={})
    for shape, (c0, c5) in R.SHAPES.items():
        for line, cell in (("K0N", c0), ("K5N", c5)):
            rows = R.load(cell)
            first_ent = {}
            for r in sorted(rows, key=lambda r: r["ent"]):
                first_ent.setdefault((r["w"], r["sym"], r["level"]), r["ent"])
            cand, rp, nodec, dec = [], {}, collections.Counter(), {}
            for r in rows:
                r["re_row"] = bool(shape == "S1" and first_ent[(r["w"], r["sym"], r["level"])] < r["ent"])
                if r["re_row"] or (r["kind"] != "sb" and r["ext"] - r["ent"] <= 61_000):
                    continue
                tm = metas.get(r["id"])
                if tm is None or tm.get("iso") or not tm.get("n"):
                    nodec["no_tape"] += 1
                    continue
                key = (r["root"], r["w"], r["scell"])
                if key not in setups:
                    setups[key] = K.read_setups(r["root"], r["w"], r["scell"], T.ms_of(T.WINDOWS[r["w"]][0] if r["w"] != "fwd" else "2026-11-05"))
                st = setups[key].get((r["sym"], int(r["level"]), int(r["sig"])))
                if st is None or not st["members"] or "L" not in st:
                    nodec["no_setup"] += 1
                    continue
                t = K.Trade(meta_of(r, tm), st, tape)
                sv = np.load(f"{tape}/{r['id']}.npz")["sv"].astype(float)
                d = decide(t, sv)
                dec[r["id"]] = d
                for v in VARIANTS:
                    fires_cache[(r["id"], r["cell"], v)] = fires(d, v)
                # re-price only the trades that (a) leaves alone and some variant fires on
                if r["kind"] != "sb" and any(fires_cache[(r["id"], r["cell"], v)] for v in VARIANTS):
                    x = reprice(t, ctxs, shape)
                    if x is None:
                        nodec["no_cf"] += 1
                        for v in VARIANTS:
                            fires_cache[(r["id"], r["cell"], v)] = False
                    else:
                        rp[(r["id"], r["cell"])] = x
                cand.append(r["id"])
            # gate G-fire: model (a) against the engine's `sb` exits
            ga = collections.Counter()
            for r in rows:
                if r["id"] in dec and not r["re_row"]:
                    ga[(r["kind"] == "sb", fires_cache[(r["id"], r["cell"], "a")])] += 1
            gate = dict(both=ga[(True, True)], engine_only=ga[(True, False)], model_only=ga[(False, True)], neither=ga[(False, False)], undecided=dict(nodec))
            res["gate"][f"{shape}/{line}"] = gate
            # variant rows
            for v in VARIANTS:
                vr = variant_rows(rows, shape, v, rp) if v != "a" else R.first_come([dict(r) for r in rows])
                res["cells"][f"{shape}/{line}/{v}"] = [{k: x[k] for k in ("sym", "id", "w", "ent", "ext", "day", "mo", "kind", "pnl", "cl", "fc", "new", "dlt", "re", "re_row") if k in x} for x in vr]
            res["cells"][f"{shape}/{line}/dec"] = {i: d for i, d in dec.items()}
            print(shape, line, "gate", gate, "repriced", len(rp), flush=True)
    base = {}
    for line, cell in (("K0N", R.BASE[0]), ("K5N", R.BASE[1])):
        base[line] = [{k: x[k] for k in ("sym", "id", "w", "ent", "ext", "day", "mo", "kind", "pnl", "cl", "fc")} for x in R.load(cell)]
    res["base"] = base
    json.dump(res, open(f"{out}/model.json", "w"))
    print("done")


if __name__ == "__main__":
    main(*sys.argv[1:3])
