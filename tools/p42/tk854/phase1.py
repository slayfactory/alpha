#!/usr/bin/env python3
"""TK-854 phase 1 (descriptive, no engine run beyond the detail base): pre-touch adverse excursion of each lot on the base В-254
(= TK-847 x4_t190_p3, detail run /data/p42-tk854/d0/<w>/base, byte-equal 10 / 10) and a what-if cost table of pre-touch exits.

  python3 phase1.py [detail-root] -> /data/p42-tk854/phase1.json, /data/p42-tk854/phase1.md

Short side: the level L is below; touch = first tape trade p <= L at t >= signal (engine rt_p = 1 reads the tape from the signal).
Lot 1 enters at ~0.30 % above L, lot 2 at ~0.05 %. Pre-touch window of a lot = [lot entry, min(touch, lot exit)].
MAE of a lot = max over the window of (p / entry - 1), in % of price; also in NATR (natr_e8 of the detail record, % = natr_e8 / 1e6)
and as a multiple of the lot-1 distance (entry1 / L - 1). nx distance = (max p / L - 1) / NATR (nx is measured from the level).

What-if (MODEL, not the engine): a lot whose pre-touch window crosses the threshold exits at the first crossing trade at its price,
P&L = (entry - p) / entry * lot notional - lot fees (the trade's fee rate); lot 2 is cancelled if lot 1 exits before lot 2's fill
(engine: "lot 1 closed first"). Keys modelled as in src/breakout/tick/stops.rs / pos.rs:
  ax X %   - per lot, from its own entry;  nx k NATR - all lots, price >= L * (1 + k * NATR);  tu T min - per lot, first trade >= entry + T, no touch.
Money: engine notional 500 $ = lev 1 (w2 50: 250 $ per lot); owner money = lev 3. Periods A 01.01-24.09, B 25.09-24.11 (entry day UTC). Nothing >= 25.11 is read.
"""
import datetime as dt
import json
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk822/code")
sys.path.insert(0, "/data/p42-tk816/code")
import lib822 as L  # noqa: E402
import tape as TP  # noqa: E402

ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk854/d0"
OUT = "/data/p42-tk854"
MULT = 3.0
AX = [0.3, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0]
NX = [0.5, 1.0, 1.5, 2.0, 3.0, 5.0]
TU = [15, 30, 60, 90, 120, 180, 240]


def load():
    rows = []
    for w in L.WIN:
        t0 = L.t0_ms(w)
        lo, hi = dt.date.fromisoformat(L.WIN[w][1]), dt.date.fromisoformat(L.WIN[w][2])
        lots = pd.read_csv(f"{ROOT}/{w}/base/short-lots.csv").set_index(["sym", "level", "sig_ms"])
        for line in open(f"{ROOT}/{w}/base/short-detail.jsonl"):
            r = json.loads(line)
            day = dt.datetime.utcfromtimestamp((r["entry_ms"] + t0) / 1000).date()
            if not (lo <= day <= hi):
                continue
            per = L.period_of(day)
            if per is None:
                continue
            lt = lots.loc[(r["sym"], r["level"], r["sig_ms"])]
            l2 = r.get("lot2")
            rows.append({"win": w, "sym": r["sym"], "day": day, "period": per, "t0": t0, "sig": r["sig_ms"] + t0,
                         "L": r["level_px_e8"], "natr": r["natr_e8"] / 1e6, "e1": r["entry_px_e8"], "t1": r["entry_ms"] + t0,
                         "x1": (r["exit_ms"] if not l2 else max(x[0] for x in r["legs"]) if r["legs"] else r["exit_ms"]) + t0,
                         "kind": r["kind"], "kind1": r.get("kind1", r["kind"]), "net": r["net"], "fees": r["fees"],
                         "net1": float(lt.net1), "net2": float(lt.net2), "both": int(lt.lot2) == 1,
                         "e2": l2["entry_px_e8"] if l2 else None, "t2": l2["entry_ms"] + t0 if l2 else None,
                         "x2": l2["exit_ms"] + t0 if l2 else None, "kind2": l2["kind"] if l2 else None})
    return rows


def lot_exit_ms(r):
    # lot 1 exit = last leg of lot 1 (detail "legs" are lot 1 legs when lot2 exists); trade exit_ms otherwise
    return r["x1"]


def main():
    rows = load()
    tapes = {}
    fee_rate = []
    for r in rows:
        tp = tapes.setdefault(r["sym"], TP.Tape(r["sym"], keep=4))
        end = max(r["x1"], r["x2"] or 0)
        t, p, _, _ = tp.span(r["sig"], end)
        L_ = r["L"]
        i_t = np.flatnonzero(p <= L_)
        touch = int(t[i_t[0]]) if len(i_t) else None
        r["touch"] = touch
        r["touch_min"] = (touch - r["t1"]) / 60000 if touch is not None else None
        r["touched_before_x1"] = touch is not None and touch <= r["x1"]
        r["dist1_pct"] = 100 * (r["e1"] / L_ - 1)
        lots = [(1, r["e1"], r["t1"], r["x1"])] + ([(2, r["e2"], r["t2"], r["x2"])] if r["both"] else [])
        r["path"] = {}
        for k, e, te, tx in lots:
            hi = min(tx, touch) if touch is not None and touch >= te else (tx if touch is None else te)
            m = (t >= te) & (t <= hi)
            tt, pp = t[m], p[m]
            mae = 100 * (pp.max() / e - 1) if len(pp) else 0.0
            r["path"][k] = (tt, pp, e, te, hi)
            r[f"mae{k}"] = max(0.0, mae)
            r[f"maxp{k}"] = int(pp.max()) if len(pp) else e
        r["mae1_natr"] = r["mae1"] / r["natr"] if r["natr"] else None
        r["mae1_xdist"] = r["mae1"] / r["dist1_pct"] if r["dist1_pct"] > 0 else None
        r["nx_reach"] = (100 * (r["maxp1"] / L_ - 1)) / r["natr"] if r["natr"] else None
        lot_n = 2 if r["both"] else 1
        fee_rate.append(r["fees"] / (250.0 * lot_n))
    fr = float(np.median(fee_rate))

    def group(r):
        if r["both"]:
            return "both"
        if r["kind"] == "stop":
            return "only1_stop"
        return "only1_touched" if r["touch"] is not None and r["touch"] <= r["x1"] else "only1_untouched"

    for r in rows:
        r["grp"] = group(r)

    def trig(r, k, key, x):
        """first trigger ms and price of lot k under key=x (pre-touch), or None."""
        tt, pp, e, te, hi = r["path"][k]
        if len(tt) == 0:
            return None
        if key == "ax":
            j = np.flatnonzero(pp >= e * (1 + x / 100))
        elif key == "nx":
            j = np.flatnonzero(pp >= r["L"] * (1 + x * r["natr"] / 100))
        else:
            j = np.flatnonzero(tt >= te + x * 60000)
        return (int(tt[j[0]]), int(pp[j[0]])) if len(j) else None

    def whatif(key, x):
        out = {g: {"n": 0, "hit": 0, "act": 0.0, "mod": 0.0} for g in ("both", "only1_stop", "only1_touched", "only1_untouched")}
        per = {"A": 0.0, "B": 0.0}
        cut = []
        for r in rows:
            g = out[r["grp"]]
            g["n"] += 1
            h1 = trig(r, 1, key, x)
            mod1, mod2 = r["net1"], r["net2"]
            hit = False
            if h1:
                hit = True
                mod1 = (r["e1"] - h1[1]) / r["e1"] * 250.0 - fr * 250.0
                if r["both"] and h1[0] < r["t2"]:
                    mod2 = 0.0
            if r["both"] and not (h1 and h1[0] < r["t2"]):
                h2 = trig(r, 2, key, x)
                if h2:
                    hit = True
                    mod2 = (r["e2"] - h2[1]) / r["e2"] * 250.0 - fr * 250.0
            if hit:
                g["hit"] += 1
                g["act"] += MULT * (r["net1"] + r["net2"])
                g["mod"] += MULT * (mod1 + mod2)
                per[r["period"]] += MULT * (mod1 + mod2 - r["net1"] - r["net2"])
                cut.append({"sym": r["sym"], "day": str(r["day"]), "grp": r["grp"], "kind": r["kind"], "act": round(MULT * (r["net1"] + r["net2"]), 2),
                            "mod": round(MULT * (mod1 + mod2), 2)})
        tot = sum(g["mod"] - g["act"] for g in out.values())
        return {"key": key, "x": x, "groups": out, "delta": tot, "dA": per["A"], "dB": per["B"], "cut": cut}

    wi = [whatif("ax", x) for x in AX] + [whatif("nx", x) for x in NX] + [whatif("tu", x) for x in TU]

    df = pd.DataFrame([{k: v for k, v in r.items() if k != "path"} for r in rows])
    df["usd3"] = MULT * (df.net1 + df.net2)
    q = lambda s, p: float(np.quantile(s.dropna(), p)) if s.notna().any() else float("nan")  # noqa: E731
    desc = []
    for g, d in [("all", df)] + list(df.groupby("grp")):
        desc.append({"grp": g, "n": len(d), "usd3": float(d.usd3.sum()),
                     **{f"mae_{p}": q(d.mae1, p) for p in (0.5, 0.75, 0.9, 1.0)},
                     **{f"natr_{p}": q(d.mae1_natr, p) for p in (0.5, 0.9, 1.0)},
                     **{f"xd_{p}": q(d.mae1_xdist, p) for p in (0.5, 0.9, 1.0)},
                     **{f"nxr_{p}": q(d.nx_reach, p) for p in (0.5, 0.9, 1.0)},
                     "touched_n": int(d.touch.notna().sum()), "touch_min_p50": q(d.touch_min, 0.5), "touch_min_p90": q(d.touch_min, 0.9),
                     "untouched_before_exit1": int((~d.touched_before_x1).sum())})
    stops = df[df.grp == "only1_stop"][["win", "sym", "day", "period", "usd3", "mae1", "mae1_natr", "mae1_xdist", "nx_reach", "touch_min", "touched_before_x1", "natr", "dist1_pct"]]
    stops = stops.assign(dur_min=(df.loc[stops.index, "x1"] - df.loc[stops.index, "t1"]) / 60000)
    res = {"n": len(df), "fee_rate": fr, "groups": df.groupby("grp").size().to_dict(), "desc": desc, "stops": stops.to_dict("records"),
           "whatif": [{k: v for k, v in w.items() if k != "cut"} for w in wi], "cut": {f"{w['key']}{w['x']}": w["cut"] for w in wi}}
    df.drop(columns=["day"]).to_csv(f"{OUT}/phase1-trades.csv", index=False)
    json.dump(res, open(f"{OUT}/phase1.json", "w"), indent=1, default=str)

    md = [f"## Phase 1: pre-touch excursion of lot 1 (base, {len(df)} trades, fee rate {100 * fr:.4f} % per lot round trip)\n",
          "| group | n | Σ $ lev 3 | MAE % p50 / p75 / p90 / max | MAE NATR p50 / p90 / max | × lot-1 distance p50 / p90 / max | reach above L, NATR p50 / p90 / max | touched n | touch min p50 / p90 | untouched before lot-1 exit |",
          "|---|---|---|---|---|---|---|---|---|---|"]
    for d in desc:
        md.append(f"| {d['grp']} | {d['n']} | {d['usd3']:+.2f} | {d['mae_0.5']:.2f} / {d['mae_0.75']:.2f} / {d['mae_0.9']:.2f} / {d['mae_1.0']:.2f} | "
                  f"{d['natr_0.5']:.2f} / {d['natr_0.9']:.2f} / {d['natr_1.0']:.2f} | {d['xd_0.5']:.1f} / {d['xd_0.9']:.1f} / {d['xd_1.0']:.1f} | "
                  f"{d['nxr_0.5']:.2f} / {d['nxr_0.9']:.2f} / {d['nxr_1.0']:.2f} | {d['touched_n']} | {d['touch_min_p50']:.1f} / {d['touch_min_p90']:.1f} | {d['untouched_before_exit1']} |")
    md += ["\n## The lot-1-only stops\n", "| win | coin | day | $ lev 3 | MAE % | MAE NATR | × dist | reach NATR | touch min | touched before stop | minutes to stop |", "|---|---|---|---|---|---|---|---|---|---|---|"]
    for s in res["stops"]:
        tm = "—" if s["touch_min"] is None or s["touch_min"] != s["touch_min"] else f"{s['touch_min']:.1f}"
        md.append(f"| {s['win']} | {s['sym']} | {s['day']} | {s['usd3']:+.2f} | {s['mae1']:.2f} | {s['mae1_natr']:.2f} | {s['mae1_xdist']:.1f} | {s['nx_reach']:.2f} | {tm} | {s['touched_before_x1']} | {s['dur_min']:.0f} |")
    md += ["\n## What-if (MODEL): pre-touch exit, lev 3 $; hit n / actual Σ $ → model Σ $ per group\n",
           "| key | x | Δ A+B $ | Δ A $ | Δ B $ | stops lot-1-only hit / saved $ | lot-1-only touched (winners) hit / Δ $ | lot-1-only untouched hit / Δ $ | both lots hit / Δ $ |", "|---|---|---|---|---|---|---|---|---|"]
    for w in wi:
        g = w["groups"]
        c = lambda k: f"{g[k]['hit']} / {g[k]['mod'] - g[k]['act']:+.2f}"  # noqa: E731
        md.append(f"| {w['key']} | {w['x']} | {w['delta']:+.2f} | {w['dA']:+.2f} | {w['dB']:+.2f} | {c('only1_stop')} | {c('only1_touched')} | {c('only1_untouched')} | {c('both')} |")
    open(f"{OUT}/phase1.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
    print("\n".join(md))


if __name__ == "__main__":
    main()
