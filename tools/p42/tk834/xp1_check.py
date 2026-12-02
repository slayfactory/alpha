#!/usr/bin/env python3
"""TK-834 (PS-1132 «Сверка метода»): `xp=1` of the first lots recomputed from the tape by the REGISTERED definition and compared lot by lot with the engine.

Registered definition (PS-1132, key `xp`): exit time = trigger + latx (arrival); price = the last exit-side print (short: buyer aggressor, `bm = False`) with time <= arrival,
searched over the whole tape (it may precede the trigger, even the entry); takes keep filling on prints strictly before the arrival; + 1 bp and taker fee as the engine.
Composition = TK-833 «elat» (/data/p42-tk822/exec): lot 0 (first lots), trigger of the base R2 rule (sim2 of TK-833, validated against the engine order log, latx = 4).
Does NOT use the verifier's copy (tape.py LB200) for the price; the copy columns (`copy_*`) are read only to explain the gap.
Runs on srv (numba, numpy, pandas, tick store read only):  python3 xp1_check.py [out-dir]  -> <out>/xp1_lots.csv, xp1_summary.txt
"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk822/code")
sys.path.insert(0, "/data/p42-tk833/code")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import exits as E  # noqa: E402
import lib822 as L  # noqa: E402
import lots as LT  # noqa: E402
import replica as R  # noqa: E402

OUT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk834/xpchk"
ROOT, VAR, LATX = "/data/p42-tk822/exec", "elat", 200
ANA = "/data/p42-tk833/rev/tape_elat_ana.csv"
ENG = os.environ.get("XP_ENGINE_ID", "r0_x1")


def mine():
    trades = L.load_trades(ROOT, VAR)
    lots = LT.build_lots(trades, E.load_orders(ROOT, VAR), LT.load_setup(ROOT, VAR))
    lots.sort(key=lambda x: (x["sym"], x["entry_abs"]))
    tapes = R.Tapes()
    rows = []
    for lt in lots:
        sym, ea, sa = lt["sym"], lt["entry_abs"], lt["sig_abs"]
        EWV = max(5, 200)
        t, px, q, bm = tapes.span(sym, ea - EWV - 5, ea)
        ls = R.last_seller(t, px, bm, ea, cap=EWV)
        p0 = ls[0] if ls else None
        if p0 is None or p0 - p0 // 10_000 != lt["e"]:
            c = [p for p in range(lt["e"] * 10_000 // 9_999 - 2, lt["e"] * 10_000 // 9_999 + 3) if p - p // 10_000 == lt["e"]]
            p0 = c[0] if c else None
        e, takes, lp, size_u = lt["e"], lt["takes"], lt["lp"], lt["size_u"]
        a_dist, _, _ = R.ladder_units(e, takes)
        rt_d = lp * 200 // 100_000
        tps = np.array([-x for x in takes], np.int64)
        days = 2
        while True:
            t, px, q, bm = tapes.span(sym, sa - 10, (ea // R.DAY_MS + days) * R.DAY_MS - 1)
            i0 = int(np.searchsorted(t, ea, "right"))
            j0 = int(np.searchsorted(t, sa, "left"))
            touched0 = bool(np.any(px[j0:i0] <= lp))
            arg = (t, px, bm, i0, -p0, -e, tps, -lt["stop"], -lp, rt_d, a_dist, a_dist, touched0)
            tr, x4, kind, nt_tr, _ = E.sim2(*arg, 4)
            if x4 >= 0 or days > 40:
                break
            days += 8
        if x4 < 0:
            continue
        T = int(t[tr])
        A = T + LATX
        # takes filled on prints strictly before the arrival (engine: fill_takes only while ms < due), continuing from the trigger print
        nt = nt_tr
        hi_lt = int(np.searchsorted(t, A, "left"))  # prints with time < A
        for i in range(tr + 1, hi_lt):
            while nt < len(tps) and -int(px[i]) > tps[nt]:
                nt += 1
        # last buyer print with time <= A over the whole span (may precede trigger / entry)
        hi_le = int(np.searchsorted(t, A, "right"))
        bi = np.flatnonzero(~bm[:hi_le])
        if len(bi) == 0:
            continue
        j = int(bi[-1])
        pxj = int(px[j])
        net = E.money(e, size_u, takes, nt, pxj)[0] * L.MULT
        # engine-side convention check: the same with takes up to and including the arrival ms
        nt_le = nt
        for i in range(hi_lt, hi_le):
            while nt_le < len(tps) and -int(px[i]) > tps[nt_le]:
                nt_le += 1
        # T0 price as the copy: first buyer print >= trigger print
        rows.append({"win": lt["win"], "sym": sym, "sig_ms": lt["sig_ms"], "lot": lt["lot"] + 1, "kind": R.KIND[kind], "entry_ms": int(ea), "trig_ms": T, "arr_ms": A,
                     "px_def": pxj, "px_ms": int(t[j]), "px_before_entry": bool(t[j] <= ea), "px_before_trig": bool(j < tr), "trig_is_buyer": bool(~bm[tr]),
                     "takes_def": nt, "takes_le": nt_le, "net_def": net, "e": e, "size_u": size_u})
    return pd.DataFrame(rows)


def main():
    os.makedirs(OUT, exist_ok=True)
    m = mine()
    ana = pd.read_csv(ANA)
    ana = ana[ana.comp == "elat"].copy()
    ana["lot"] = ana.lot + 1
    ana = ana[["win", "sym", "sig_ms", "lot", "period", "lb200_px", "net_lb200", "net_d200"]].rename(
        columns={"lb200_px": "copy_px", "net_lb200": "copy_net", "net_d200": "copy_d200"})
    m = m.merge(ana, on=["win", "sym", "sig_ms", "lot"], how="outer", indicator="_c")
    import importlib.util
    spec = importlib.util.spec_from_file_location("ev834", os.path.join(os.path.dirname(os.path.abspath(__file__)), "eval.py"))
    ev = importlib.util.module_from_spec(spec)
    sys.argv = [sys.argv[0]]
    spec.loader.exec_module(ev)
    lots = ev.load_lots(ENG)
    # funding: the engine net holds the funding credit of the trade (short receives); the tape money has none. Only trades with one lot are split exactly.
    fr = []
    for w in L.WIN:
        tr, mk = ev.own_trades(ENG, w)
        x = tr[mk][["sym", "sig_ms", "funding"]].copy()
        x["win"] = w
        fr.append(x)
    fund = pd.concat(fr, ignore_index=True)
    nl = lots.groupby(["win", "sym", "sig_ms"]).lot.transform("count")
    lots["n_lots"] = nl
    lots = lots.merge(fund, on=["win", "sym", "sig_ms"], how="left")
    lots["fund_usd"] = lots.funding * ev.G.MULT
    eng = lots[["win", "sym", "sig_ms", "lot", "usd", "kind", "period", "n_lots", "fund_usd"]].rename(columns={"usd": "eng_usd", "kind": "eng_kind"})
    j = m.merge(eng, on=["win", "sym", "sig_ms", "lot"], how="outer", suffixes=("", "_e"), indicator=True)
    j["period"] = j.period.fillna(j.period_e)
    # engine money without the funding credit (single-lot trades) for the exact comparison
    j["eng_ex"] = j.eng_usd - j.fund_usd.where(j.n_lots == 1, 0.0).fillna(0.0)
    j.to_csv(f"{OUT}/xp1_lots.csv", index=False)
    out = []
    for p in ("A", "B"):
        for lot in (1, 2):
            x = j[(j.period == p) & (j.lot == lot)]
            both = x[x._merge == "both"].copy()
            both["d"] = both.eng_ex - both.net_def
            bad = both[both.d.abs() > 1e-5]
            two = both[both.n_lots == 2]
            out.append(f"[{p} lot {lot}] engine lots {int((x._merge != 'left_only').sum())}, tape lots {int((x._merge != 'right_only').sum())}, both {len(both)}; "
                       f"only engine {int((x._merge == 'right_only').sum())} ({x[x._merge == 'right_only'].eng_usd.sum():+.2f} $), only tape {int((x._merge == 'left_only').sum())} ({x[x._merge == 'left_only'].net_def.sum():+.2f} $)")
            out.append(f"   engine (funding removed on single-lot trades) {both.eng_ex.sum():+.4f} $ vs definition {both.net_def.sum():+.4f} $; lots with |d| > 1e-5: {len(bad)}; "
                       f"max|d| {both.d.abs().max():.6f}; funding left in two-lot trades {two.fund_usd.sum():+.4f} $ ({len(two)} lots); definition px before trigger print {int(both.px_before_trig.sum())}, before entry {int(both.px_before_entry.sum())}; takes_le != takes_def {int((both.takes_le != both.takes_def).sum())}")
            if len(bad):
                out.append(bad.sort_values("d", key=abs, ascending=False).head(8)[["win", "sym", "sig_ms", "kind", "px_def", "takes_def", "net_def", "eng_ex", "eng_usd", "d", "n_lots", "fund_usd"]].to_string())
            g = both.dropna(subset=["copy_net"]).copy()
            g["gap"] = g.copy_net - g.net_def
            g["px_diff"] = g.copy_px != g.px_def
            out.append(f"   copy (Н200) {g.copy_net.sum():+.2f} $ vs definition {g.net_def.sum():+.2f} $ on {len(g)} lots (in all three), gap {g.gap.sum():+.2f} $; lots with price differing: {int(g.px_diff.sum())}; "
                       f"lots with money gap != 0 at equal price (takes filled in the wait window): {int(((g.gap.abs() > 1e-6) & ~g.px_diff).sum())}, gap {g[~g.px_diff].gap.sum():+.2f} $; "
                       f"price differs: {int(g.px_diff.sum())} lots, gap {g[g.px_diff].gap.sum():+.2f} $")
            out.append(f"   copy lots without a tape row of mine: {int((x._c == 'right_only').sum())}; tape rows without a copy row: {int((x._c == 'left_only').sum())}")
    # total gap to the copy per period
    for p in ("A", "B"):
        x = j[j.period == p]
        cp = x.copy_net.sum()
        en = x.eng_usd.sum()
        out.append(f"[{p}] total: copy Н200 {cp:+.2f} $ (all lots) vs engine {en:+.2f} $ -> gap {cp - en:+.2f} $; copy lots {int(x.copy_net.notna().sum())}, engine lots {int(x.eng_usd.notna().sum())}")
    nl = chr(10)
    txt = nl.join(out)
    open(f"{OUT}/xp1_summary.txt", "w", encoding="utf-8").write(txt + nl)
    print(txt)


if __name__ == "__main__":
    main()
