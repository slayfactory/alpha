#!/usr/bin/env python3
"""TK-997 count 2 (PS-1365 § 2): «do not buy back while a long-liquidation cluster runs» on the 616 stored trades. Stored order logs + 1-s tape (tape75), clusters as `s1b_vessels` (PS-1354 § 5, long side). No engine run.

  python3 p2_hold.py /data/tk985/s1b/a3L /data/tk991/tape75 /data/tk997/p2.json      (srv system python3; /data/tk985/code-s1b-a3 on the path)

Action H (hold): each take fill (maker) inside a running cluster window [start second, end second] is cancelled; its size exits at the first of (a) the next non-take exit of the same lot in the base log (rt / stop / trail) if it comes
before the cluster end, at that price; (b) the 1-s stop in force hit before the cluster end (stop x (1 + 1 bp), taker); (c) the cluster end: market, first trade after the end second + 4 ms (`ev_cf.exec_at`, taker).
Action X (opposite): `ev_cf` E8 (close the remainder of every lot) at the end of the START second of the first cluster in the life. Money: engine net x 5 on 2 500 $, % = $ / 25 (position = deposit).
"""
import json
import sys

import numpy as np

sys.path.insert(0, "/data/tk985/code-s1b-a3")
import ev_cf as C  # noqa: E402
import ev_twin as W  # noqa: E402
import s1b_life as LF  # noqa: E402
import s1b_vessels as V  # noqa: E402

SL = C.SL
DAYS = {"2025": 153.0, "2026<=13.04": 103.15, "2026>=14.04": 213.85}
MON = 30.44
CLS = ("stop", "small", "win")


def part_of(day: str, ent: int) -> str:
    return "2025" if day < "2026" else ("2026<=13.04" if ent < LF.SW_MS else "2026>=14.04")


def months(p: str) -> float:
    if p == "2026":
        return (DAYS["2026<=13.04"] + DAYS["2026>=14.04"]) / MON
    return (DAYS[p] if p in DAYS else sum(DAYS.values())) / MON


def hold_cf(ctx, wins):
    """returns (delta engine $ at the 500 scale, n fills deferred, cut flag, n trades-lots changed); wins = [(start_ms, end_ms)] (end_ms = the end of the cluster's end second)."""
    lots0 = C.base_lots(ctx)
    lots, nfill, cut = {}, 0, False
    for key, L in lots0.items():
        outs = list(L["outs"])
        later = sorted((o for o in outs if o[4] != "take"), key=lambda o: o[0])
        keep, held = [], []
        for o in outs:
            w = next((w for w in wins if w[0] <= o[0] < w[1]), None)
            if o[4] == "take" and w is not None:
                held.append((o[0], o[2], w[1]))
                nfill += 1
            else:
                keep.append(o)
        for ms, sz, tend in held:
            tn = next((o for o in later if o[0] > ms), None)
            if tn is not None and tn[0] <= tend:
                keep.append((tn[0], tn[1], sz, tn[3], tn[4]))
                continue
            k0 = ms // 1000 - ctx.b0 + 1
            k1 = min(ctx.n - 1, tend // 1000 - ctx.b0 - 1)
            hit = None
            if k1 >= k0:
                ks = np.arange(k0, k1 + 1)
                lvl = C._stop_level(L, (ctx.b0 + ks) * 1000)
                m = ctx.hi[k0:k1 + 1] >= lvl
                if m.any():
                    j = int(np.argmax(m))
                    hit = ((ctx.b0 + int(ks[j])) * 1000, float(lvl[j]) * (1.0 + SL))
            if hit is not None:
                keep.append((hit[0], hit[1], sz, False, "stop"))
            else:
                ms2, px2, c = C.exec_at(ctx, tend)
                cut = cut or c
                keep.append((ms2, px2, sz, False, "mkt"))
        lots[key] = dict(L, outs=keep) if held else L
    delta = C.book_pnl(lots) - C.book_pnl(lots0) if nfill else 0.0
    return delta, nfill, cut


def main(a_dir, tape, outp):
    trades = LF.load_trades(a_dir)
    rows = V.classify(trades)
    metas = {}
    for ln in open(f"{tape}/meta.jsonl", encoding="utf-8"):
        m = json.loads(ln)
        metas[m["id"]] = m
    rng = np.random.default_rng(7)
    out = []
    for r in rows:
        t = r["t"]
        m = metas.get(t.id)
        if m is None or m.get("n", 0) == 0:
            out.append(dict(id=t.id, ok=False))
            continue
        ctx = W.load_ctx(dict(m), tape, None)
        b0 = ctx.b0
        wA = [((b0 + c["s"]) * 1000, (b0 + c["e"] + 1) * 1000) for c in r["clusters"]]
        wC = [((b0 + r["fireC"]["s"]) * 1000, (b0 + r["fireC"]["e"] + 1) * 1000)] if r["C"] else []
        row = dict(id=t.id, ok=True, cl=m["cl"], line=m.get("line", t.line), part=part_of(t.day, t.ent), day=t.day, base=float(m["pnl"]), cov=bool(r["cov"]), A=bool(r["A"]), C=bool(r["C"]),
                   recon=float(C.recon_error(ctx)), ke=ctx.ke, xe=t.xe, b0=b0, wA=wA, wC=wC)
        for nm, wins in (("A", wA), ("C", wC), ("U", wA + wC)):
            d, nf, cut = hold_cf(ctx, wins) if wins else (0.0, 0, False)
            row[f"h{nm}"] = dict(dpct=5.0 * d / 25.0, nfill=nf, cut=cut)
        if r["A"]:
            c0 = r["clusters"][0]
            cf = C.counterfactual(ctx, "E8", int((b0 + c0["s"] + 1) * 1000))
            row["x"] = dict(dpct=(float(cf["cf_pnl"]) - float(m["pnl"])) / 25.0, changed=int(cf["changed"]), cut=int(cf["cut"]))
        # twin: the same window lengths placed at random inside the life, 1000 draws
        if row["hA"]["nfill"]:
            tw = []
            for _ in range(1000):
                ww = []
                for s, e in wA:
                    ln = e - s
                    lo, hi = ctx.ke * 1000 + b0 * 1000, max(ctx.ke * 1000 + b0 * 1000 + 1, t.xe * 1000 + b0 * 1000 - ln)
                    st = int(rng.integers(lo, hi))
                    ww.append((st, st + ln))
                d, _, _ = hold_cf(ctx, ww)
                tw.append(5.0 * d / 25.0)
            row["twin"] = tw
        out.append(row)
    json.dump(out, open(outp, "w"), default=lambda o: o.item() if hasattr(o, "item") else str(o))
    ok = [x for x in out if x["ok"]]
    print("trades", len(out), "with tape", len(ok), "max recon", max(x["recon"] for x in ok), "A", sum(x["A"] for x in ok), "C", sum(x["C"] for x in ok))


if __name__ == "__main__":
    main(*sys.argv[1:4])
