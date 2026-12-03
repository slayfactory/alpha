"""TK-849 phase 1, step 3: tables from the episode / trigger files of ep.py (descriptive, no verdict). Runs on srv.

Tables (sqlite /data/p42-tk849/tk849.sqlite + md): tab_rules (per rule and period: triggers, break shares, distance, adverse), tab_cross (base trades x trigger timing),
tab_proxy (lot-1-only arithmetic proxy on the base trades, labelled proxy, not engine). Own-window days only; A = 01.01-24.09, B = 25.09-24.11 (lib822.PERIODS).
Usage: summ.py <out dir from ep.py>
"""
import datetime as dt
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk816/code")
sys.path.insert(0, "/data/p42-tk822/code")
sys.path.insert(0, "/data/p42-tk824/code")
import lib822 as L  # noqa: E402
from lib824 import boot  # noqa: E402

ORD = "/data/p42-coinwin/ord"
STOP_BP = 400.0  # base stop distance (s_pm 4000): measured from the order log, median = 400 bp for every trade
LOT = 250.0  # engine lot-1 notional, $ at lev 1 (the base's lot 1 = 250 $ of the 500 $ engine notional; position x3 in the money columns of cards)


def load(out):
    ep = pd.concat([pd.read_csv(f"{out}/ep_{w}.csv") for w in L.WIN], ignore_index=True)
    tg = pd.concat([pd.read_csv(f"{out}/trig_{w}.csv") for w in L.WIN], ignore_index=True)
    ep["has_trade"] = ep.has_trade.astype(bool)
    ep["owned"] = ep.owned.map(lambda v: v is True or v == "True")
    ep["own_trade"] = ep.has_trade & ep.owned
    ep["day"] = pd.Series(pd.to_datetime(np.where(ep.own_trade, ep.ent, ep.start), unit="ms")).dt.date
    ep["period"] = ep.day.map(L.period_of)
    ep = ep[ep.period.notna() & (ep.own_start | ep.own_trade)].reset_index(drop=True)
    return ep, tg


def lot1(ep):
    """Per owned base trade: net of lot 1, exit VWAP of lot 1 (absolute price, from the order log fills), entry price, stop distance."""
    fr = []
    for w in L.WIN:
        o = pd.read_csv(f"{ORD}/{w}/base/short-orders.csv", keep_default_na=False)
        l1 = pd.read_csv(f"{ORD}/{w}/base/short-lots.csv")
        f = o[(o.lot == 0) & (o.event == "fill") & (~o.role.isin(["e1", "e2"]))].copy()
        f["pxs"] = f.px_e8.astype(float) * f.size_u.astype(float)
        g = f.groupby(["sym", "level", "sig_ms"]).agg(pxs=("pxs", "sum"), sz=("size_u", lambda s: s.astype(float).sum())).reset_index()
        g["E"] = g.pxs / g.sz
        e1 = o[(o.role == "e1") & (o.event == "fill")][["sym", "level", "sig_ms", "px_e8"]].rename(columns={"px_e8": "e1px"})
        sp = o[(o.role == "stop") & (o.lot == 0) & (o.event == "place")].drop_duplicates(["sym", "level", "sig_ms"])[["sym", "level", "sig_ms", "px_e8"]].rename(columns={"px_e8": "stoppx"})
        g = g.merge(l1[["sym", "level", "sig_ms", "net1", "net2", "lot2"]], on=["sym", "level", "sig_ms"], how="left").merge(e1, on=["sym", "level", "sig_ms"], how="left").merge(sp, on=["sym", "level", "sig_ms"], how="left")
        g["win"] = w
        g["sig_abs"] = g.sig_ms + L.t0_ms(w)
        fr.append(g)
    t = pd.concat(fr, ignore_index=True)
    t["stop_bp"] = (t.stoppx / t.e1px - 1) * 1e4
    return t


def q(s, p):
    s = s.dropna()
    return float(np.percentile(s, p)) if len(s) else np.nan


def rule_table(ep, tg, stop_bp):
    rows = []
    t = tg.merge(ep[["win", "sym", "level", "period", "own_trade", "has_trade", "day"]], on=["win", "sym", "level"], how="inner")
    for per in ("A", "B", "AB"):
        e = ep if per == "AB" else ep[ep.period == per]
        tt = t if per == "AB" else t[t.period == per]
        for rule, g in tt.groupby("rule", sort=False):
            f = g[g.fired]
            n = len(f)
            r = dict(period=per, rule=rule, W=g.W.iloc[0], K=g.K.iloc[0], Z=g.Z.iloc[0], episodes=len(e), triggers=n, with_base_trade=int(f.has_trade.sum()), no_base_trade=int((~f.has_trade).sum()))
            for N in (30, 60, 300):
                r[f"brk{N}"] = float((f.gap_s <= N).sum()) / n * 100 if n else np.nan
            r["brk_any"] = float((f.brk_ms >= 0).sum()) / n * 100 if n else np.nan
            r["dist_med"], r["dist_p25"], r["dist_p75"] = q(f.dist_bp, 50), q(f.dist_bp, 25), q(f.dist_bp, 75)
            r["adv_med"], r["adv_p75"], r["adv_p90"] = q(f.adv_bp, 50), q(f.adv_bp, 75), q(f.adv_bp, 90)
            r["adv300_med"] = q(f.adv300_bp, 50)
            r["adv_ge_stop"] = float((f.adv_bp >= stop_bp).sum()) / n * 100 if n else np.nan
            # the triggers that never saw a break: how many, and their adverse move
            nb = f[f.brk_ms < 0]
            r["nobreak_n"], r["nobreak_adv_med"] = len(nb), q(nb.adv_bp, 50)
            rows.append(r)
    return pd.DataFrame(rows)


def cross_table(ep, tg, tr):
    """Owned base trades (crossed / not crossed) x timing of each rule's trigger against the base touch signal and the level break."""
    b = ep[ep.own_trade][["win", "sym", "level", "sig_abs", "ent", "ext", "kind", "net", "tr_brk_ms", "period"]].astype({"sig_abs": "int64", "ext": "int64", "ent": "int64", "tr_brk_ms": "int64"})
    b["crossed"] = b.tr_brk_ms >= 0
    b["stop"] = b.kind == "stop"
    rows = []
    for rule, g in tg.groupby("rule", sort=False):
        m = b.merge(g[["win", "sym", "level", "fired", "trig_ms"]], on=["win", "sym", "level"], how="left")
        m["fired"] = m.fired.fillna(False).astype(bool)
        for per in ("A", "B", "AB"):
            x = m if per == "AB" else m[m.period == per]
            c = x[x.crossed]
            # crossed: before the touch / after the touch (before the break) / never before the break
            bef = int((c.fired & (c.trig_ms < c.sig_abs)).sum())
            aft = int((c.fired & (c.trig_ms >= c.sig_abs) & (c.trig_ms < c.tr_brk_ms)).sum())
            nev = len(c) - bef - aft
            nc = x[~x.crossed]
            nbef = int((nc.fired & (nc.trig_ms < nc.sig_abs)).sum())
            naft = int((nc.fired & (nc.trig_ms >= nc.sig_abs) & (nc.trig_ms <= nc.ext)).sum())
            nnev = len(nc) - nbef - naft
            st = nc[nc.stop]
            sf = int((st.fired & (st.trig_ms <= st.ext)).sum())
            rows.append(dict(period=per, rule=rule, crossed_n=len(c), c_before=bef, c_after=aft, c_never=nev, notcrossed_n=len(nc), nc_before=nbef, nc_after=naft, nc_never=nnev,
                             stops_n=len(st), stops_fired=sf, c_net_never=float(c[~(c.fired & (c.trig_ms < c.tr_brk_ms))].net.sum()), nc_net_fired=float(nc[nc.fired & (nc.trig_ms <= nc.ext)].net.sum())))
    return pd.DataFrame(rows)


def proxy_table(ep, tg, tr):
    """Lot-1-only arithmetic proxy on the owned base trades: short at the rule's trigger (entry = first seller-aggressor print >= trigger + 4 ms, entry.rs old_entry),
    exits = the base trade's own lot-1 exit prices (VWAP of the lot-1 fills); the base's lot-1 net with the entry-price effect swapped in. Flags where no base trade exists."""
    b = ep[ep.own_trade][["win", "sym", "level", "sig_abs", "ext", "ent", "kind", "net", "period", "day"]].astype({"sig_abs": "int64", "ext": "int64", "ent": "int64"}).merge(tr[["win", "sym", "level", "sig_abs", "net1", "E", "e1px"]], on=["win", "sym", "level", "sig_abs"], how="left")
    ref = tg[tg.rule == "ref_touch03"][["win", "sym", "level", "ent_px"]].rename(columns={"ent_px": "pb"})
    b = b.merge(ref, on=["win", "sym", "level"], how="left")
    rows = []
    daily = {}
    for rule, g in tg.groupby("rule", sort=False):
        m = b.merge(g[["win", "sym", "level", "fired", "trig_ms", "ent_px", "adv_tr_bp", "adv_tr_max"]], on=["win", "sym", "level"], how="left")
        m["fired"] = m.fired.fillna(False).astype(bool)
        # comparable: fired, an entry print exists, the trigger is before the base trade's exit
        m["ok"] = m.fired & (m.ent_px > 0) & (m.pb > 0) & (m.trig_ms <= m.ext) & m.E.notna()
        m["d_entry"] = np.where(m.ok, LOT * m.E * (1.0 / m.pb - 1.0 / m.ent_px.where(m.ent_px > 0, np.nan)), 0.0)
        m["net1_rule"] = np.where(m.ok, m.net1 + m.d_entry, 0.0)
        # stop-aware: the 4 % stop (base `s_pm`) from the rule's own entry is hit if the price rose >= 400 bp above that entry before the break / the base exit
        fees1 = LOT * (m.e1px - m.E) / m.e1px - m.net1
        # calibrate the proxy entry to the engine's: pe_cal = pe * (engine entry / proxy entry of the base signal), so the base row reproduces the 17 engine stops
        pe_cal = m.ent_px.where(m.ent_px > 0, np.nan) * m.e1px / m.pb
        stopped = m.ok & ((m.adv_tr_max / pe_cal - 1) * 1e4 >= STOP_BP)
        m["net1_stop"] = np.where(stopped, -LOT * STOP_BP / 1e4 - fees1, m.net1_rule)
        m["stopped"] = stopped
        m["lost"] = np.where(m.ok, 0.0, m.net1)  # lot 1 not entered (never fired / after exit)
        for per in ("A", "B", "AB"):
            x = m if per == "AB" else m[m.period == per]
            r = dict(period=per, rule=rule, trades=len(x), base_lot1=float(x.net1.sum()), fired_ok=int(x.ok.sum()), not_entered=int((~x.ok).sum()),
                     lot1_rule=float(x.net1_rule.sum()), d_total=float(x.net1_rule.sum() - x.net1.sum()), d_entry_only=float(x.d_entry.sum()), lost_net1=float(x.lost.sum()),
                     stopped_n=int(x.stopped.sum()), d_stop_aware=float(x.net1_stop.sum() - x.net1.sum()))
            dd = x.assign(dlt=x.net1_stop - x.net1).groupby("day").dlt.sum()
            idx = pd.date_range(*L.PERIODS[per], freq="D").date if per != "AB" else pd.date_range(L.PERIODS["A"][0], L.PERIODS["B"][1], freq="D").date
            v = np.array([dd.get(d, 0.0) for d in idx])
            lo, hi, _ = boot(v) if v.any() else (np.nan, np.nan, np.nan)
            r["d_ci_lo"], r["d_ci_hi"] = lo, hi
            rows.append(r)
    return pd.DataFrame(rows)


def notrade_table(ep, tg):
    """Triggers on episodes WITHOUT an owned base trade: no exit exists, so no P&L proxy - counts, how many broke, how many ran past the 4 % stop."""
    e = ep[~ep.own_trade][["win", "sym", "level", "period"]]
    t = tg.merge(e, on=["win", "sym", "level"], how="inner")
    rows = []
    for per in ("A", "B", "AB"):
        x = t if per == "AB" else t[t.period == per]
        for rule, g in x.groupby("rule", sort=False):
            f = g[g.fired]
            n = len(f)
            ns = int((f.adv_bp >= STOP_BP).sum())
            rows.append(dict(period=per, rule=rule, episodes_no_trade=len(g), fired=n, broke_any=int((f.brk_ms >= 0).sum()), broke_300=int((f.gap_s <= 300).sum()), nobreak=int((f.brk_ms < 0).sum()),
                             adv_ge_stop=ns, loss_if_stopped=-ns * (LOT * STOP_BP / 1e4 + 0.13)))
    return pd.DataFrame(rows)


def md(df, fmt="{:.1f}"):
    cols = list(df.columns)
    out = ["| " + " | ".join(cols) + " |", "|" + "---|" * len(cols)]
    for r in df.itertuples(index=False):
        out.append("| " + " | ".join(fmt.format(x) if isinstance(x, (float, np.floating)) else str(x) for x in r) + " |")
    return "\n".join(out)


def main(out):
    ep, tg = load(out)
    tr = lot1(ep)
    chk = ep[ep.own_trade]
    print("owned episodes", len(ep), "| with an owned base trade", len(chk), "| crossed", int((chk.tr_brk_ms >= 0).sum()), "| not crossed", int((chk.tr_brk_ms < 0).sum()),
          "| base Σ net", round(float(chk.net.sum()), 2), "| stops", int((chk.kind == "stop").sum()))
    stop_bp = float(np.nanmedian(tr.stop_bp))
    print("median stop distance of the base, bp", round(stop_bp, 1), "| lot-1 exit fills size check (min, max of E notional share):", round(float((tr.sz / 250e6).min()), 3), round(float((tr.sz / 250e6).max()), 3))
    pb = tg[tg.rule == "ref_touch03"].merge(tr[["win", "sym", "level", "e1px"]], on=["win", "sym", "level"])
    pb = pb[pb.ent_px > 0]
    dd = (pb.ent_px / pb.e1px - 1) * 1e4
    print("proxy entry (first seller print >= signal + 4 ms) against the engine's entry price, bp: n", len(pb), "median", round(float(dd.median()), 2), "p10 / p90", round(float(dd.quantile(.1)), 2), round(float(dd.quantile(.9)), 2), "| share within 1 bp", round(float((dd.abs() <= 1).mean() * 100), 1), "%")
    rt = rule_table(ep, tg, stop_bp)
    cx = cross_table(ep, tg, tr)
    px = proxy_table(ep, tg, tr)
    nt = notrade_table(ep, tg)
    import sqlite3
    c = sqlite3.connect("/data/p42-tk849/tk849.sqlite")
    for name, df in (("ep", ep), ("trig", tg), ("tab_rules", rt), ("tab_cross", cx), ("tab_proxy", px), ("tab_notrade", nt), ("lot1", tr)):
        df.to_sql(name, c, if_exists="replace", index=False)
    c.commit()
    c.close()
    with open("/data/p42-tk849/tables.md", "w", encoding="utf-8") as f:
        f.write(f"stop distance median bp {stop_bp:.1f}\n\n## rules\n" + md(rt) + "\n\n## cross\n" + md(cx) + "\n\n## proxy\n" + md(px) + "\n")
    print("written")


if __name__ == "__main__":
    main(sys.argv[1])
