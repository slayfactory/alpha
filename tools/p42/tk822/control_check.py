#!/usr/bin/env python3
"""TK-822 control builds (PS-1117 «Контрольные сборки»): invariants of one R2 run with --keep-orders, no reference output needed.

  control_check.py <run-root>          (<run-root>/<win>/r2/short-{trades,orders,setup}.csv, all trades of the files)
Every check is a rule of R2 applied to raw data (tick store, raw 1 m klines, raw funding.csv) or to the run's own files:
  LEGS    every exit leg of every lot = Python replica on the tape (take: print strictly through; market exit: first buyer print
          >= trigger + 4 ms, price + 1 bp; sizes 1/16 of the lot)
  MONEY   trade net / gross / fees = legs by the tariff 3.15 / 1.26 bp, net = gross - fees + funding
  ENTRY1  lot 1: fill >= signal + 4 ms, price = last seller print <= fill not older than 5 ms (or a seller print at the fill ms) - 1 bp,
          not beyond the level, inside the zone (dmax)
  ENTRY2  lot 2: immediate = lot 1 time and price; later = trigger print inside (L, L + d], fill = trigger + 4 ms, price rule as lot 1
  ORDERS  stop = entry + 4 %, e2 trigger = L + 0.05 %, ladder consistent with one NATR, ladder NATR = NATR(30) of minute t-1 (raw klines)
  SENSORS coin passes NATR(30) >= 0.4 %, turnover 1 h >= 0.6 M$, 24 h >= 20 M$ on minute t-1 (raw klines)
  SETUP   every touch confirmed before the signal, confirm >= pivot bar end + 2 bars of 30 min, active level version set before the signal
  FUNDING funding column = raw funding.csv x remaining position
  PORTF   no two open positions of one coin; max concurrent positions (reported)
Prints one line per check: name, checked, failed, first examples. Exit 1 if any check failed.
"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(__file__))
import lib822 as L
import lots as LT
import nulls_prep as NP
import replica as R

MIN, DAY = 60_000, 86_400_000
KL = "/data/p42-tk621"


def load_all(root):
    ft, fo, fs = [], [], []
    for w in L.WIN:
        z = L.t0_ms(w)
        t = pd.read_csv(f"{root}/{w}/r2/short-trades.csv")
        t["win"] = w
        for c in ("sig_ms", "entry_ms", "exit_ms"):
            t[c + "_ep"] = t[c] + z
        ft.append(t)
        for lst, name in ((fo, "orders"), (fs, "setup")):
            d = pd.read_csv(f"{root}/{w}/r2/short-{name}.csv", keep_default_na=False)
            d["win"] = w
            lst.append(d)
    return pd.concat(ft, ignore_index=True), pd.concat(fo, ignore_index=True), pd.concat(fs, ignore_index=True)


class Rep:
    def __init__(self):
        self.rows = []

    def add(self, name, n, bad, ex):
        self.rows.append((name, n, len(bad)))
        print(f"{name:8s} checked {n:5d} failed {len(bad):5d}", "" if not bad else "| " + " || ".join(str(x)[:230] for x in bad[:ex]), flush=True)


def kline_vals(w, sym, sig_abs, cache={}):
    """NATR(30), turnover 1 h / 24 h of the closed minute t-1 from raw klines of the coin."""
    d = sig_abs // DAY
    a = []
    for dd in (d - 1, d):
        k = (w, sym, dd)
        if k not in cache:
            if len(cache) > 4000:
                cache.clear()
            cache[k] = NP.load_kday((w, NP.tape_mod.day_date(dd), [sym]))[2]
        a.append(cache[k])
    j = 1440 + (sig_abs % DAY) // MIN - 1
    el, natr, t1h, t24 = NP.sensors(a[0], a[1], j)
    return bool(el[0]), float(natr[0]), float(t1h[0]), float(t24[0])


def main():
    root = sys.argv[1]
    trades, orders, setup = load_all(root)
    lots = LT.build_lots(trades, orders, setup)
    lots.sort(key=lambda x: (x["sym"], x["entry_abs"]))
    tapes = R.Tapes()
    rep = Rep()
    tr = trades.set_index(LT.KEY)
    og = {k: g for k, g in orders.groupby(LT.KEY, sort=False)}
    sg = {k: g for k, g in setup.groupby(LT.KEY, sort=False)}
    b_leg, b_e1, b_e2, b_ord, b_natr, b_sens, money = [], [], [], [], [], [], {}
    n1 = n2 = n_natr = 0
    lot1 = {}
    for lt in lots:
        k = (lt["win"], lt["sym"], lt["sig_ms"])
        z = L.t0_ms(lt["win"])
        lp, e, ea = lt["lp"], lt["e"], lt["entry_abs"]
        t, px, q, bm = tapes.span(lt["sym"], ea - 10, ea)
        ls = R.last_seller(t, px, bm, ea)
        at = set(int(x) for x in px[(t == ea) & bm])
        d = lp * 50 // 100_000
        if lt["lot"] == 0:
            n1 += 1
            p0 = lt["p0"]
            lot1[k] = (ea, e)
            why = []
            if e != p0 - p0 // 10_000:
                why.append(f"fill {e} != proxy {p0} - 1 bp")
            if ea < lt["sig_abs"] + 4:
                why.append(f"fill {ea - lt['sig_abs']} ms after the signal (< 4)")
            if not ((ls and ls[0] == p0) or p0 in at):
                why.append(f"proxy {p0} is not the last seller print <= fill within 5 ms ({ls[0] if ls else None}) nor a seller print at the fill ms")
            if p0 < lp:
                why.append(f"proxy {p0} beyond the level {lp}")
            if (p0 - lp) * 10 ** 8 // lp > 300_000:
                why.append(f"proxy {p0} above the zone of the level {lp}")
            if why:
                b_e1.append((k, why))
        else:
            n2 += 1
            p0 = None
            g = og[k]
            f = g[(g.role == "e2") & (g.event == "fill")].iloc[0]
            why = []
            if f.note.startswith("immediate"):
                p0 = R_p0(e)
                if lot1.get(k) != (ea, e):
                    why.append(f"immediate lot 2 {ea, e} != lot 1 {lot1.get(k)}")
                elif p0 is not None and p0 > lp + d:
                    why.append(f"immediate lot 2: lot 1 proxy {p0} outside L + d {lp + d}")
            else:
                trig = int(f.aux_ms) + z
                tt, tp, _, _ = tapes.span(lt["sym"], trig, trig)
                if not any(lp < int(x) <= lp + d for x in tp):
                    why.append(f"no print inside (L, L + d] at the trigger ms {trig - z}: prints {sorted(set(int(x) for x in tp))[:4]} L {lp} d {d}")
                if ea != trig + 4:
                    why.append(f"fill {ea - trig} ms after the trigger (!= 4)")
                p0 = ls[0] if ls else None
                if p0 is None or e != p0 - p0 // 10_000:
                    why.append(f"fill {e} != last seller print within 5 ms {p0} - 1 bp")
                    p0 = R_p0(e)
                elif p0 < lp:
                    why.append(f"proxy {p0} beyond the level {lp}")
            if why:
                b_e2.append((k, why))
        if p0 is None:
            b_leg.append((k, lt["lot"], "entry price is not a tape price - 1 bp"))
            continue
        # orders of the lot
        why = []
        if abs(lt["stop"] - (e + e * 4 // 100)) > 1:
            why.append(f"stop {lt['stop']} != entry {e} + 4 %")
        if lt["lot"] == 0:
            g = og[k]
            e2p = g[(g.role == "e2") & (g.event == "place")]
            if len(e2p) and int(e2p.iloc[0].px_e8) != lp + d:
                why.append(f"e2 trigger {int(e2p.iloc[0].px_e8)} != L + 0.05 % {lp + d}")
        a_dist, exact, natr_e8 = R.ladder_units(e, lt["takes"])
        if natr_e8 is None:
            why.append("take ladder is not 8 steps of one NATR")
        if why:
            b_ord.append((k, lt["lot"], why))
        if lt["lot"] == 0:
            ok, natr, t1h, t24 = kline_vals(lt["win"], lt["sym"], lt["sig_abs"])
            if not ok:
                b_sens.append((k, f"natr {natr * 100:.4f} % t1h {t1h / 1e6:.3f} M$ t24 {t24 / 1e6:.2f} M$"))
            if natr_e8 is not None:
                n_natr += 1
                # NATR range the integer ladder allows: D_i = floor(e * natr * m_i / 1e11)
                lo_n = max((e - tp) * 1e11 / (m * e) for tp, m in zip(lt["takes"], R.MULTS)) / 1e8
                hi_n = min((e - tp + 1) * 1e11 / (m * e) for tp, m in zip(lt["takes"], R.MULTS)) / 1e8
                if not (lo_n - 2e-6 - 1e-4 * natr <= natr <= hi_n + 2e-6 + 1e-4 * natr):
                    b_natr.append((k, f"ladder NATR {lo_n * 100:.5f}..{hi_n * 100:.5f} % vs klines t-1 {natr * 100:.5f} %"))
        r = R.run_lot(tapes, lt["sym"], lt["sig_abs"], ea, p0, e, lt["takes"], lt["stop"], lp, lt["size_u"])
        if [(a, b, c) for a, b, c, _ in r["legs"]] != [(a, b, c) for a, b, c, _ in lt["legs"]]:
            eng = [(a - z, b, c) for a, b, c, _ in lt["legs"]]
            mine = [(a - z, b, c) for a, b, c, _ in r["legs"]]
            diff = [(x, y) for x, y in zip(eng + [None] * 9, mine + [None] * 9) if x != y][:2]
            b_leg.append((k, lt["lot"], "engine vs tape rule (ms, px, size):", diff, r["kind"]))
        m = money.setdefault(k, [0.0, 0.0])
        m[0] += r["gross"]
        m[1] += r["fees"]
    rep.add("LEGS", len(lots), b_leg, 3)
    rep.add("ENTRY1", n1, b_e1, 3)
    rep.add("ENTRY2", n2, b_e2, 3)
    rep.add("ORDERS", len(lots), b_ord, 3)
    rep.add("NATR", n_natr, b_natr, 4)
    rep.add("SENSORS", n1, b_sens, 4)
    b_money = []
    for k, (gr, fe) in money.items():
        x = tr.loc[k]
        if abs(gr - x.gross) > 2e-5 or abs(fe - x.fees) > 2e-5 or abs(x.gross - x.fees + x.funding - x.net) > 2e-5:
            b_money.append((k, f"gross {x.gross:.6f} vs legs {gr:.6f}; fees {x.fees:.6f} vs tariff {fe:.6f}; net {x.net:.6f} vs g - f + fund {x.gross - x.fees + x.funding:.6f}"))
    rep.add("MONEY", len(money), b_money, 3)
    # setup timing
    b_set, n_set = [], 0
    for k, g in sg.items():
        if k not in tr.index:
            continue
        n_set += 1
        sig = k[2]
        why = []
        for r_ in g[g.role == "touch"].itertuples():
            kv = dict(x.split("=") for x in r_.reason.split(";") if "=" in x)
            cm = int(kv.get("confirm_ms", -1))
            if cm > sig:
                why.append(f"touch confirmed at {cm} after the signal {sig}")
            if cm < int(r_.to_ms) + 2 * 30 * MIN:
                why.append(f"touch confirm {cm} earlier than bar end {r_.to_ms} + 2 bars")
            if not (int(r_.from_ms) <= int(kv.get("extremum_ms", -1)) < int(r_.to_ms)):
                why.append("extremum outside its bar")
        for r_ in g[(g.role == "level") | ((g.role == "ver") & g.reason.str.contains("active"))].itertuples():
            if r_.from_ms != "" and int(r_.from_ms) > sig:
                why.append(f"{r_.role} set at {r_.from_ms} after the signal {sig}")
        if why:
            b_set.append((k, why[:2]))
    rep.add("SETUP", n_set, b_set, 3)
    # funding from the raw file
    import t3_funding as T3
    by = {}
    for lt in lots:
        by.setdefault((lt["win"], lt["sym"], lt["sig_ms"]), []).append(lt)
    b_f = []
    for k, ll in by.items():
        x = tr.loc[k]
        ff = T3.funding_file(k[0], k[1])
        mine = 0.0
        if ff is not None:
            for t_, r_, m_ in zip(*ff):
                fms = (int(t_) // MIN) * MIN
                if int(x.entry_ms_ep) < fms < int(x.exit_ms_ep):
                    mine += sum(r_ * (rem / 1e6) * (m_ * 1e8 / e_) for rem, e_ in T3.rem_at(ll, fms))
        if abs(mine - x.funding) > 2e-6:
            b_f.append((k, f"funding {x.funding:.6f} vs raw file {mine:.6f}"))
    rep.add("FUNDING", len(by), b_f, 3)
    # portfolio
    b_p, mx = [], 0
    for w, g in trades.groupby("win"):
        g = g.sort_values("entry_ms")
        for sym, x in g.groupby("sym"):
            v = x[["entry_ms", "exit_ms"]].values
            for i in range(1, len(v)):
                if v[i][0] < v[i - 1][1]:
                    b_p.append((w, sym, int(v[i][0]), "entered while the previous position of the coin is open"))
        ev = sorted([(a, 1) for a in g.entry_ms] + [(b, -1) for b in g.exit_ms], key=lambda x: (x[0], x[1]))
        c = 0
        for _, s in ev:
            c += s
            mx = max(mx, c)
    rep.add("PORTF", len(trades), b_p, 3)
    period_sum = {}
    own = L.load_trades(root)
    for p in L.PERIODS:
        period_sum[p] = round(float(own[own.period == p].net.sum() * L.MULT), 2)
    print("trades", len(trades), "lots", len(lots), "| max concurrent positions", mx, "| sum $ per period (1 500 $):", period_sum, "| stops", int((trades.kind == "stop").sum()))
    bad = [r for r in rep.rows if r[2]]
    print("VERDICT", "CLEAN" if not bad else "DEFECT: " + ", ".join(f"{n} {b}/{c}" for n, c, b in bad))
    sys.exit(1 if bad else 0)


def R_p0(e):
    c = [p for p in range(e * 10_000 // 9_999 - 2, e * 10_000 // 9_999 + 3) if p - p // 10_000 == e]
    return c[0] if c else None


if __name__ == "__main__":
    main()
