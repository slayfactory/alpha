#!/usr/bin/env python3
"""TK-1053 (protocol v2, A-pre = critic item 9): producer of the pre-emption rows (engine key `xx`, file `P42_XE`) and the pre-count of the A-pre accounting on STORED prints (step 0, no engine run).

A-pre: the far part (fp 10, F-structure `fzf -1 fzs 6 fzt 1440`) is closed at market when the next first-come base trade ENTERS (the place is needed again), so the base's 615 trades stay and the occupancy price
disappears with no leverage. Row time t = min(+kR touch, entry of the next first-come base trade after this setup's entry) for the cell p10k6 (xx id 41), t = the next entry only for p10h0 (xx id 42);
a row later than the far part's own stop / cap is ignored by the engine (`tz_due = min(entry + fzt, xx row)`, `pos.rs:340`).

Pre-count (descriptive: raw prints, before fees / funding / engine fills; the exit cost 4,5 bps = taker 3,5 + slip 1 is subtracted once from every market exit of the model line):
  per setup the far-part life is cut at the first of: own stop (first print >= fill x 1,06), 24 h cap, +kR touch (first print <= fill x (1 - k x 2,5 %)), next first-come base entry;
  the exit print = the first print >= decision + 4 ms (the engine's market exit; the exit-side flag is not used here, the model is raw), the far return = 1 - exit / fill in % of the far notional.
  Printed: counts by end kind (take / pre-empted / stop / cap) by year, sums and means of the far return, against H0 (structure only) and the plain +kR take (no pre-emption, = reading A / B far part),
  the distribution of the time to the next entry, and a raw MODEL of the money at fp 10: Δ_i = fp/100 x (far_i - base_i) summed over the 615 trades / 16 months (base_i = the base trade's own net, % of position);
  the same model for the plain take (reading B-like: no pre-emption) is the calibration against the stored engine reading B (+1,54 at fp 10, `disp.md`).

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python apre_rows53.py <out dir>      (one process, read only; ticks < 14.11.2026 through ev_tape.Store)
"""
import json
import os
import sys

import numpy as np

import common45 as K

CAP = 24 * K.HOUR
S_PCT = 6.0
EXIT_COST = 0.045        # % of the far notional: taker 3,5 bps + slip 1 bp, once per market exit (model line only)
FP = 10
MONTHS = {"2025": 5.0, "2026": 11.0}


def next_entries(pool):
    """for every pool setup: the entry ms of the next FIRST-COME base trade strictly after its own entry (None when there is none)."""
    ents = np.array(sorted(r["ent"] for r in pool if r["fc"]), dtype=np.int64)
    out = []
    for r in pool:
        j = int(np.searchsorted(ents, r["ent"], "right"))
        out.append(int(ents[j]) if j < len(ents) else None)
    return out


def first_ge_i(p, thr):
    m = p >= thr
    return int(np.argmax(m)) if m.any() else -1


def first_le_i(p, thr):
    m = p <= thr
    return int(np.argmax(m)) if m.any() else -1


def one(r, nxt, k=6):
    """one setup: the raw far-part ends under H0 / plain take / A-pre take / A-pre without take. None when no prints."""
    a, e = r["ent"], r["ent_px"]
    tt, pp, _v, _b, _okd = K.STORES[r["per"]].span(r["sym"], a, a + CAP)
    if len(tt) == 0:
        return None
    full = bool(a + CAP <= K.T.LAST_MS)
    i_s = first_ge_i(pp, e * (1 + S_PCT / 100.0))
    i_t = first_le_i(pp, e * (1 - k * K.R_PCT / 100.0))
    t_s = int(tt[i_s]) if i_s >= 0 else None
    t_t = int(tt[i_t]) if i_t >= 0 else None
    t_n = nxt if (nxt is not None and nxt < a + CAP) else None

    def ret_at(t):
        """far return % at a market exit decided at t: first print >= t + 4 ms (the last print of the window when none)."""
        j = int(np.searchsorted(tt, t + K.LAT, "left"))
        j = min(j, len(tt) - 1)
        return 100.0 * (1 - pp[j] / e)

    def close(rows_t):
        """end of the far part: the first of stop / row decision (a market exit, cost applied) / cap."""
        ev = [(t_s, "stop")] if t_s is not None else []
        for t, nm in rows_t:
            if t is not None:
                ev.append((t, nm))
        if not ev:
            return "cap", 100.0 * (1 - pp[-1] / e) - EXIT_COST, None
        ev.sort(key=lambda x: x[0])
        t, nm = ev[0]
        if nm == "stop":
            return "stop", 100.0 * (1 - pp[i_s] / e) - EXIT_COST, t
        return nm, ret_at(t) - EXIT_COST, t
    h0 = close([])
    plain = close([(t_t, "take")])
    ap = close([(t_t, "take"), (t_n, "pre")])
    aph0 = close([(t_n, "pre")])
    return dict(full=full, h0=h0, plain=plain, ap=ap, aph0=aph0, t_t=t_t, t_n=t_n, t_s=t_s, nxt_h=(None if nxt is None else (nxt - a) / K.HOUR))


def rows_for(pool, nxts, paths=None):
    """xx rows of the A-pre cells: (cell id 41 touch or next entry, 42 next entry only), one row per setup that has a decision moment before its 24 h cap."""
    out = []
    for r, nx in zip(pool, nxts):
        a = r["ent"]
        t_n = nx if (nx is not None and nx < a + CAP) else None
        t_t = None
        if paths is not None:
            t_t = paths.get((r["sym"], r["sig"]))
        if t_n is not None:
            out.append((42, r["sym"], r["sig"], t_n))
        t41 = min([t for t in (t_t, t_n) if t is not None], default=None)
        if t41 is not None:
            out.append((41, r["sym"], r["sig"], t41))
    return out


def q(a, ps):
    a = np.asarray(a, float)
    return [float(np.percentile(a, p)) for p in ps] if len(a) else [float("nan")] * len(ps)


def main(out):
    os.makedirs(out, exist_ok=True)
    pool = K.pool()
    nxts = next_entries(pool)
    res = []
    for r, nx in zip(pool, nxts):
        res.append(one(r, nx))
    touch = {}
    for r, x in zip(pool, res):
        if x and x["t_t"] is not None:
            touch[(r["sym"], r["sig"])] = x["t_t"]
    rows = rows_for(pool, nxts, touch)
    with open(f"{out}/xe_apre.csv", "w") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for c, sym, sig, t in rows:
            f.write(f"{c},{sym},{sig},{t}\n")
    json.dump([None if x is None else {k: v for k, v in x.items()} for x in res], open(f"{out}/apre_counts.json", "w"), default=float)
    fcs = [(r, x) for r, x in zip(pool, res) if r["fc"] and x is not None and x["full"]]
    L_ = []
    P = L_.append
    P("# TK-1053 step 0: the A-pre pre-count on stored prints (descriptive, seen data, no engine run; raw before fees / funding / engine fills; model lines carry the market-exit cost 4,5 bps once)\n")
    P(f"Pool {len(pool)} setups, first-come base trades {sum(1 for r in pool if r['fc'])}; with a complete 24 h window and prints: {len(fcs)} "
      f"(2025 {sum(1 for r, x in fcs if r['per'] == '2025')} · 2026 {sum(1 for r, x in fcs if r['per'] == '2026')}). Rows written: {len(rows)} "
      f"(id 41: {sum(1 for x in rows if x[0] == 41)}, id 42: {sum(1 for x in rows if x[0] == 42)}). k 6 = +6R = 15 % of the fill; fp 10.\n")
    nh = [x["nxt_h"] for r, x in fcs if x["nxt_h"] is not None]
    P("## A. How long is the place free: hours from the fill to the next first-come base entry (the pre-emption moment)\n")
    P("| n with a next entry | p10 / p25 / p50 / p75 / p90 (hours) | next entry inside 1 h · 4 h · 24 h (n) | next entry after the cap (n, no pre-emption) |")
    P("|---|---|---|---|")
    P(f"| {len(nh)} | " + " / ".join(f"{v:.2f}" for v in q(nh, (10, 25, 50, 75, 90))) + f" | {sum(1 for v in nh if v < 1)} · {sum(1 for v in nh if v < 4)} · {sum(1 for v in nh if v < 24)} | {sum(1 for v in nh if v >= 24)} + {len(fcs) - len(nh)} none |")
    P("\n## B. How the far part ends (n; sum / mean of the far return, % of far notional, raw; every exit carries the 4,5 bps exit cost), by year\n")
    P("| structure | year | n | take n | pre-empted n | stop n | cap n | sum % (take / pre / stop / cap) | mean % per far part | base net mean % of the same trades |")
    P("|---|---|---|---|---|---|---|---|---|---|")
    base_net = {id(r): r["pnl"] / 25.0 for r, _ in fcs}
    tab = {}
    for nm, key in (("H0 structure (stop / cap only)", "h0"), ("plain take +6R (no pre-emption)", "plain"), ("A-pre p10k6 (take or pre-empt)", "ap"), ("A-pre p10h0 (pre-empt only)", "aph0")):
        for per in ("2025", "2026", "all"):
            X = [(r, x[key]) for r, x in fcs if per == "all" or r["per"] == per]
            kinds = {k: [v for r, (kk, v, t) in X if kk == k] for k in ("take", "pre", "stop", "cap")}
            tot = [v for r, (kk, v, t) in X]
            bn = [base_net[id(r)] for r, _ in X]
            tab[(key, per)] = (len(X), float(np.sum(tot)), float(np.mean(tot)))
            P(f"| {nm} | {per} | {len(X)} | {len(kinds['take'])} | {len(kinds['pre'])} | {len(kinds['stop'])} | {len(kinds['cap'])} | "
              + " / ".join(f"{sum(kinds[k]):+.0f}" for k in ("take", "pre", "stop", "cap")) + f" | {np.mean(tot):+.2f} | {np.mean(bn):+.3f} |")
    P("\n## C. Raw MODEL of the money at fp 10 (pp of the deposit a month; Δ = fp/100 × Σ (far return − base net of the same trade) / 16 months; before fees on the far entry, funding and engine fills)\n")
    P("The base trade's own net stands for what the fp share would have earned on the base ladder; the far entry is the base fill (no extra fee on the entry). Calibration: the plain take model against the stored engine reading B at fp 10 (+1,54 pp a month, Sharpe 3,79, `disp.md`).\n")
    P("| structure | Δ model pp a month: 2025 / 2026 / pooled | note |")
    P("|---|---|---|")
    for nm, key, note in (("H0 (structure only, B-like: no pre-emption)", "h0", "stored engine B H0 fp 10 = +0,53 (`disp.md`, F0n)"), ("plain take +6R (B-like)", "plain", "stored engine B = +1,54 (F3n scaled)"),
                          ("A-pre p10k6", "ap", "no stored comparator: a model; the occupancy price +1,10 pp a month (reading A) is absent by construction"), ("A-pre p10h0", "aph0", "the structure price of A-pre")):
        d = {}
        for per in ("2025", "2026"):
            X = [(r, x[key]) for r, x in fcs if r["per"] == per]
            d[per] = FP / 100.0 * sum(x[1] - base_net[id(r)] for r, x in X) / MONTHS[per]
        X = [(r, x[key]) for r, x in fcs]
        dp = FP / 100.0 * sum(x[1] - base_net[id(r)] for r, x in X) / 16.0
        P(f"| {nm} | {d['2025']:+.2f} / {d['2026']:+.2f} / **{dp:+.2f}** | {note} |")
    P("\nThe model counts trades with a complete 24 h window only (614 of 615 for the base; the first-come set is the base's own: A-pre has no displacement by construction, an overlap of the far exit with the next entry is of the order of the 4 ms latency and is counted at the engine gate G0-h).")
    open(f"{out}/apre_precount.md", "w").write("\n".join(L_) + "\n")
    print("\n".join(L_))


if __name__ == "__main__":
    main(sys.argv[1])
