#!/usr/bin/env python3
"""TK-834 (verifier item D): why 21 second lots exist in the engine run (xp=1, latx=200) and not in the TK-833 «elat» composition (latx=4).
Reads the engine order journals of /data/p42-tk834/lot2/<w>/r0_x1 (run with --keep-orders) and /data/p42-tk822/exec/<w>/elat, and the raw tape (tick store, read only).
  python3 lot2_check.py  -> stdout and /data/p42-tk834/lot2_check.txt, /data/p42-tk834/lot2_check.csv
Per lot: e1 fill, condition ms (aux of the e2 fill row), arrival t2 = condition + lat (200), e2 fill ms / price, lot-1 trigger ms, lot-1 exit ms in both runs, the tape print at the e2 fill ms.
"""
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk822/code")
import lib822 as L  # noqa: E402
import replica as R  # noqa: E402

X = pd.read_csv("/data/p42-tk834/xpchk/engine_only.csv")
tapes = R.Tapes()
rows = []
for r in X.itertuples():
    z = L.t0_ms(r.win)
    eng = pd.read_csv(f"/data/p42-tk834/lot2/{r.win}/r0_x1/short-orders.csv", keep_default_na=False)
    ela = pd.read_csv(f"/data/p42-tk822/exec/{r.win}/elat/short-orders.csv", keep_default_na=False)
    g = eng[(eng.sym == r.sym) & (eng.sig_ms == r.sig_ms)]
    h = ela[(ela.sym == r.sym) & (ela.sig_ms == r.sig_ms)]
    e1 = int(g[(g.role == "e1") & (g.event == "fill")].ms.iloc[0])
    f2 = g[(g.role == "e2") & (g.event == "fill")].iloc[0]
    x0 = g[(g.lot == 0) & g.role.isin(["rt", "trail", "stop"]) & (g.event == "fill")].iloc[-1]
    x2 = g[(g.lot == 1) & g.role.isin(["rt", "trail", "stop"]) & (g.event == "fill")].iloc[-1]
    hx = h[(h.lot == 0) & h.role.isin(["rt", "trail", "stop"]) & (h.event == "fill")].iloc[-1]
    hc = h[(h.role == "e2") & (h.event == "cancel")].iloc[0]
    cond, fill = int(f2.aux_ms), int(f2.ms)
    t, px, q, bm = tapes.span(r.sym, z + fill - 2, z + fill + 2)
    at = [(int(t[i]) - z, int(px[i])) for i in range(len(t)) if int(t[i]) - z == fill]
    # price of the market entry: last seller print <= arrival within 200 ms (as lot 1), minus 1 bp slip = journal price?
    t, px, q, bm = tapes.span(r.sym, z + fill - 205, z + fill)
    ls = R.last_seller(t, px, bm, z + fill, cap=200)
    p0 = ls[0] if ls else None
    px_ok = p0 is not None and p0 - p0 // 10_000 == int(f2.px_e8)
    # condition print: first print after the lot-1 fill with level < px <= e2 price (real units, short); it must be at the condition ms, none earlier
    e2px = int(g[(g.role == "e2") & (g.event == "place")].px_e8.iloc[0])
    su = pd.read_csv(f"/data/p42-tk834/lot2/{r.win}/r0_x1/short-setup.csv", keep_default_na=False)
    lvl = int(su[(su.sym == r.sym) & (su.sig_ms == r.sig_ms) & (su.role == "zone_near")].px_e8.iloc[0])
    t, px, q, bm = tapes.span(r.sym, z + e1 + 1, z + cond)
    hit = [(int(t[i]) - z, int(px[i])) for i in range(len(t)) if int(px[i]) <= e2px]
    first_hit_ok = bool(hit) and hit[0][0] == cond and lvl < hit[0][1]
    rows.append({"win": r.win, "sym": r.sym, "e1_fill": e1, "cond_ms": cond - e1, "arr_t2": fill - e1, "e2_fill_dt": fill - e1, "e2_px": int(f2.px_e8),
                 "tape_prints_at_fill_ms": len(at), "tape_px_at_fill_ms": at[0][1] if at else None, "entry_px_from_last_seller_ok": px_ok, "cond_print_ok": first_hit_ok, "cond_px": hit[0][1] if hit else None, "level": lvl, "e2_cond_px": e2px,
                 "trig0": int(x0.aux_ms) - e1, "exit0_engine": int(x0.ms) - e1, "exit0_elat": int(hx.ms) - e1, "elat_cancel": int(hc.ms) - e1, "elat_note": hc.note,
                 "t2_minus_exit0_engine": fill - int(x0.ms), "t2_minus_exit0_elat": fill - int(hx.ms), "cond_minus_trig0": cond - int(x0.aux_ms),
                 "engine_note": f2.note, "usd": r.eng_usd})
d = pd.DataFrame(rows)
d.to_csv("/data/p42-tk834/lot2_check.csv", index=False)
nl = chr(10)
out = [d[["win", "sym", "cond_minus_trig0", "t2_minus_exit0_engine", "t2_minus_exit0_elat", "tape_prints_at_fill_ms", "elat_note", "engine_note"]].to_string()]
out.append(f"lots {len(d)}; condition fired {d.cond_minus_trig0.min()}..{d.cond_minus_trig0.max()} ms relative to the lot-1 exit trigger (negative = before); "
           f"lot-2 order arrival t2 minus lot-1 exit in the engine run: {d.t2_minus_exit0_engine.min()}..{d.t2_minus_exit0_engine.max()} ms (all < 0: arrives before the exit); "
           f"in elat: {d.t2_minus_exit0_elat.min()}..{d.t2_minus_exit0_elat.max()} ms (all >= 0 -> cancel «lot 1 closed before the entry», entry.rs `t2 >= lot1_exit_ms`)")
out.append(f"entry price = last seller print <= arrival (200 ms cap) minus 1 bp: {int(d.entry_px_from_last_seller_ok.sum())} of {len(d)}; condition = first print with price <= level + d at the condition ms and above the level: {int(d.cond_print_ok.sum())} of {len(d)}")
out.append(f"e2 fill ms with a tape print: {int((d.tape_prints_at_fill_ms > 0).sum())} of {len(d)}; all elat notes: {sorted(set(d.elat_note))}; engine notes: {sorted(set(d.engine_note))}")
txt = nl.join(out)
open("/data/p42-tk834/lot2_check.txt", "w", encoding="utf-8").write(txt + nl)
print(txt)
