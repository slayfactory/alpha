"""TK-985 amendment 11 (PS-1349): EVENT SPEC calculator — the yardstick for arm-3 event rules (stored rows, arithmetic only).

  PYTHONUTF8=1 python tools/p42/tk985/evspec.py data/tk985/p3 data/tk985 kb/task/TK-985/data/evspec.md data/tk985/evspec.json
"""
import csv
import json
import math
import sys

import numpy as np

sys.path.insert(0, "tools/p42/tk985")
import lib as L  # noqa: E402

PER = {"Aug–Dec 2025": ("2025-08-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-01")}
BASES = {"K0N + e": "x_e25_cn", "K5N + e": "k5n_e25"}
XS = (0.2, 0.3, 0.5, 1.0)
RS = (0.25, 0.5, 0.75, 1.0)
PG = np.round(np.arange(0.01, 1.0001, 0.01), 2)


def load(root, root2, cell):
    l2 = {(r["sym"], int(r["ent"])): r for r in csv.DictReader(open(f"{root2}/lot2-{cell}.csv", encoding="utf-8"))}
    out, miss = [], 0
    for r in csv.DictReader(open(f"{root}/rows-{cell}.csv", encoding="utf-8")):
        if r["fc"] != "1":
            continue
        x = l2.get((r["sym"], int(r["ent"])))
        if x is None:
            miss += 1
        imm = x is not None and x["l2ev"] == "fill" and int(x["l2dt"] or 0) == 0
        inp_stop = r["cl"] == "stop" and (x is None or x["l2ev"] != "fill")
        out.append(dict(day=r["day"], mo=r["mo"], pnl=float(r["pnl"]), cl=r["cl"], fees=float(r["fees"]), notional=float(r["notional"]),
                        imm=imm, rej=x is not None and x["l2ev"] != "fill" and x["l2note"].startswith("rejected"), stop_in_p=inp_stop))
    return out, miss


def spec(rows, state, x, nmo, all_rows):
    """per class: saving / cost ($ → % of deposit), counts; cf at exit loss x % of price on the event size."""
    pool = [r for r in rows if (not r["imm"]) or state == "overall"]
    cf = []
    for r in pool:
        sz = 1250.0 if state == "P" else r["notional"]
        cf.append(-x / 100 * sz - r["fees"] * sz / r["notional"])
    cf = np.array(cf) / 25
    pnl = np.array([r["pnl"] for r in pool]) / 25
    cl = np.array([r["cl"] for r in pool])
    o = dict(N=len(pool), n_st=int((cl == "stop").sum()), n_w=int((cl == "win").sum()), n_sm=int((cl == "small").sum()), nmo=nmo,
             st_in_p=sum(1 for r in pool if r["stop_in_p"]), rej=sum(1 for r in pool if r["rej"]))
    for k, c in (("st", "stop"), ("w", "win"), ("sm", "small")):
        m = cl == c
        o["pnl_" + k] = float(pnl[m].mean()) if m.any() else 0.0
        o["cf_" + k] = float(cf[m].mean()) if m.any() else 0.0
    o["S"] = o["cf_st"] - o["pnl_st"]
    ds = (cf - pnl)[cl == "stop"]
    o["S_se"] = float(ds.std(ddof=1) / math.sqrt(len(ds))) if len(ds) > 1 else 0.0
    o["st_after_1311"] = sum(1 for r in pool if r["cl"] == "stop" and r["day"] >= "2026-11-14")
    o["n_after_1311"] = sum(1 for r in pool if r["day"] >= "2026-11-14")
    o["Cw"] = o["pnl_w"] - o["cf_w"]
    o["Cs"] = o["pnl_sm"] - o["cf_sm"]
    nf = o["n_w"] + o["n_sm"]
    o["C"] = (o["n_w"] * o["Cw"] + o["n_sm"] * o["Cs"]) / nf
    o["b"] = o["n_st"] / o["N"]
    o["pstar"] = o["C"] / (o["S"] + o["C"])
    o["pstar_hi"] = o["C"] / (o["S"] - 2 * o["S_se"] + o["C"])   # S − 2 SE → higher break-even
    o["pstar_lo"] = o["C"] / (o["S"] + 2 * o["S_se"] + o["C"])
    o["rest"] = (sum(r["pnl"] for r in all_rows) / 25 - float(pnl.sum())) / nmo   # trades outside the pool (immediate fills), unchanged
    o["month"] = float(pnl.sum()) / nmo + o["rest"]
    return o


def after(o, p, r):
    """vessels after a rule with precision p, recall r (counts over the period); None if not enough non-stops for the false alarms."""
    c = r * o["n_st"]
    f = c / p - c
    nf = o["n_w"] + o["n_sm"]
    if f > nf + 1e-9:
        return None
    fw, fs = f * o["n_w"] / nf, f * o["n_sm"] / nf
    nw = o["n_w"] - fw
    win_sum = nw * o["pnl_w"]
    loss_n = (o["n_st"] - c) + c + fw + (o["n_sm"] - fs) + fs
    loss_sum = (o["n_st"] - c) * o["pnl_st"] + c * o["cf_st"] + fw * o["cf_w"] + fs * o["cf_sm"] + (o["n_sm"] - fs) * o["pnl_sm"]
    month = (win_sum + loss_sum) / o["nmo"] + o["rest"]
    rr = (o["pnl_w"] / abs(loss_sum / loss_n)) if loss_n and loss_sum < 0 else float("inf")
    return dict(month=month, rr=rr, wr=nw / o["N"] * 100)


def min_p(o, r, test):
    for p in PG:
        a = after(o, p, r)
        if a is not None and test(a):
            return float(p)
    return None


def mde(o, r):
    """smallest p distinguishable from b at 2 SE, and smallest p shown to pay (p − 2 SE > p*), firings k = r · n ÷ p."""
    b, ps = o["b"], o["pstar"]
    d1 = d2 = None
    for p in PG:
        k = r * o["n_st"] / p
        if k < 1:
            continue
        if d1 is None and p - 2 * math.sqrt(b * (1 - b) / k) > b:
            d1 = float(p)
        if d2 is None and p - 2 * math.sqrt(p * (1 - p) / k) > ps:
            d2 = float(p)
    return d1, d2


# amendment 12 (PS-1352): measured level per line × deposit WITH the book depth cost — TK-984 Part B card «Ladder В-271» (critic PASS rounds 7–8), not recomputed
LEVEL = {("K0N + e", "Aug–Dec 2025"): {500: 3.26, 2500: 2.20, 5000: 1.18}, ("K0N + e", "2026"): {500: 3.25, 2500: 2.18, 5000: 1.17},
         ("K5N + e", "Aug–Dec 2025"): {500: 3.85, 2500: 2.87, 5000: 1.92}, ("K5N + e", "2026"): {500: 3.90, 2500: 2.99, 5000: 2.14}}
RG = np.round(np.arange(0.01, 1.0001, 0.01), 2)


def rung(level):
    """(rung reached, next rung target): below 2 → 2; 2 → 3; 3 → 4; ≥ 4 → 5; nothing above 5 (В-271)."""
    if level < 2.0:
        return None, 2
    r = int(math.floor(level))
    return r, min(5, r + 1)


def ladder(o, level):
    """amendment 12: requirement on the engine scale = T − d, d = level (with depth) − engine month now."""
    reached, T = rung(level)
    d = level - o["month"]
    need = T - d
    req = {str(r): min_p(o, r, lambda a: a["month"] >= need) for r in RS}
    r_min = next((float(r) for r in RG if (a := after(o, 1.0, r)) is not None and a["month"] >= need), None)
    a1 = after(o, 1.0, r_min) if r_min is not None else None
    p5 = req["0.5"]
    a5 = after(o, p5, 0.5) if p5 is not None else None
    return dict(level=level, reached=reached, T=T, d=d, need=need, req=req, r_min=r_min, st_mo=(r_min * o["n_st"] / o["nmo"]) if r_min is not None else None,
                rr1=a1["rr"] if a1 else None, rr5=a5["rr"] if a5 else None)


def fp(v):
    return "not reachable" if v is None else f"{round(v * 100)}"


def main():
    root, root2, out_md, out_js = sys.argv[1:5]
    J, W = {}, []
    o_ = W.append
    o_("### EVENT SPEC calculator (amendment 11, PS-1349) — the yardstick for arm-3 event rules; stored first-come rows, position = deposit, L1\n")
    o_("Exit at the event at a loss of x of the price from lot 1's entry; in P the open size is lot 1 = half the position; «overall» uses the trade's final size (approximation). "
       "% = of the deposit. S = saving per caught stop; C = cost per false alarm (win / small; C̄ = mix-weighted). p* = break-even precision = C̄ ÷ (S + C̄). "
       "Bias: cf exits exactly at −x with the measured fee — no market-exit spread / slippage, and wins that exited as maker would pay taker — so S is overstated, C understated and p* biased low; read the x 0,5 row as «x 0,3 + 20 bps». "
       "Base rates and the false-alarm mix are over all trades of the state, not over the trades that reach −x (b_x comes from the arm-3 tape). Targets: R:R is read only with month ≥ today (false alarms turn wins into small losses and raise R:R while the month falls — deviation from PS-1349 §3, stated). The smallest precision (of 100 firings N future stops) that reaches the target at recall r; MDE: the smallest precision the sample can show at 2 SE.\n")
    for ln, cell in BASES.items():
        rows, miss = load(root, root2, cell)
        J[ln + " missing lot2"] = miss
        for per, (lo, hi) in PER.items():
            pr = [r for r in rows if lo <= r["day"] < hi]
            nmo = len({r["mo"] for r in pr})
            for state in ("P", "overall"):
                key = f"{ln} · {per} · {state}"
                J[key] = {}
                for x in XS:
                    o = spec(pr, state, x, nmo, pr)
                    o["targets"] = {}
                    for r in RS:
                        o["targets"][str(r)] = dict(
                            m4=min_p(o, r, lambda a: a["month"] >= 4.0), m5=min_p(o, r, lambda a: a["month"] >= 5.0),
                            rr2=min_p(o, r, lambda a: a["rr"] >= 2.0 and a["month"] >= o["month"]), rr3=min_p(o, r, lambda a: a["rr"] >= 3.0 and a["month"] >= o["month"]))
                    o["mde"] = {str(r): mde(o, r) for r in (0.5, 1.0)}
                    J[key][str(x)] = o
                o = J[key]["0.3"]
                o_(f"\n## {key} — N {o['N']} trades ({nmo} months), stops {o['n_st']} (in P at the stop: {o['st_in_p']}), wins {o['n_w']}, small {o['n_sm']}"
                   + (f", lot 2 rejected (lot 1 alone for life) {o['rej']}" if state == "P" else "") + f"; month now {L.f(o['month'])} %\n")
                o_(f"Stops / trades on the arm-3 window (2026 ends 13.11): {o['n_st'] - o['st_after_1311']} / {o['N'] - o['n_after_1311']} (stops after 13.11: {o['st_after_1311']}). "
                   f"Break-even at S ± 2 SE (S {L.u(o['S'], 2)} ± {L.u(2 * o['S_se'], 2)}): {L.u(o['pstar_lo'] * 100, 0)}…{L.u(o['pstar_hi'] * 100, 0)} of 100.\n")
                o_(f"Base rate (over all trades of the state, not over trades that reach −x): of 100 trades {L.u(o['b'] * 100, 1)} end as a stop. Measured: stop {L.f(o['pnl_st'])} %, win {L.f(o['pnl_w'])} %, small {L.f(o['pnl_sm'])} %.\n")
                o_("| exit x | cf on a stop / win / small | S per caught stop | C on a win | C on a small | C̄ | break-even: of 100 firings N stops | lift over base |")
                o_("|---|---|---|---|---|---|---|---|")
                for x in XS:
                    q = J[key][str(x)]
                    o_(f"| −{L.u(x, 1)} % | {L.f(q['cf_st'])} / {L.f(q['cf_w'])} / {L.f(q['cf_sm'])} | {L.u(q['S'], 2)} | {L.u(q['Cw'], 2)} | {L.f(q['Cs'])} | {L.u(q['C'], 2)} | "
                       f"{L.u(q['pstar'] * 100, 0)} | ×{L.u(q['pstar'] / q['b'], 1)} |")
                o_("\nTargets at x = 0,3 % — of 100 firings N must be future stops (recall r = share of stops caught):\n")
                o_("| recall r | month +4 % | month +5 % | R:R 2 | R:R 3 |")
                o_("|---|---|---|---|---|")
                for r in RS:
                    t = o["targets"][str(r)]
                    o_(f"| {L.u(r, 2)} | {fp(t['m4'])} | {fp(t['m5'])} | {fp(t['rr2'])} | {fp(t['rr3'])} |")
                o_(f"\nMDE (stops over the period n = {o['n_st']}; firings k = r · n ÷ p): smallest precision distinguishable from the base rate at 2 SE / shown to pay (lower bound: p* taken as exact; p − 2 SE > p* = "
                   f"{L.u(o['pstar'] * 100, 0)}): r 0,5 → {fp(o['mde']['0.5'][0])} / {fp(o['mde']['0.5'][1])}; r 1,0 → {fp(o['mde']['1.0'][0])} / {fp(o['mde']['1.0'][1])} (of 100).")
    o_("\n## Ladder В-271 (amendment 12, PS-1352) — the next rung per line × deposit, x = 0,3 %\n")
    o_("Level = TK-984 month % with the book depth cost at the deposit (position = deposit, L1; not recomputed). Target = the next rung (below 2 → 2, 2 → 3, 3 → 4, 4 → 5; nothing above 5). "
       "The event-spec model runs on engine rows; the depth cost is a constant shift d = level − engine month (labelled approximation: a rule's market exits pay the book again and are not added). "
       "Required p = of 100 firings N future stops at recall r; stops to remove = at p = 100 (no false alarm), the smallest share of stops caught → n a month; R:R at that point and at p(r 0,5). "
       "Beside: break-even p* and the smallest p the sample can show to pay (MDE, r 0,5 / 1,0).\n")
    o_("| line · period · pool | deposit | level → rung · target | d (depth) | engine month needed | p at r 0,25 / 0,5 / 0,75 / 1,0 | stops to remove (p 100): r · n a month (of) | R:R (p 100 · p at r 0,5) | p* · MDE pays r 0,5 / 1,0 |")
    o_("|---|---|---|---|---|---|---|---|---|")
    LJ = {}
    for ln in BASES:
        for per in PER:
            for state in ("overall", "P"):
                o = J[f"{ln} · {per} · {state}"]["0.3"]
                for dep, lev in LEVEL[(ln, per)].items():
                    q = ladder(o, lev)
                    LJ[f"{ln} · {per} · {state} · {dep}"] = q
                    rr = lambda v: "n/a" if v is None else ("∞" if math.isinf(v) else L.u(v, 2))  # noqa: E731
                    sr = f"{L.u(q['r_min'], 2)} · {L.u(q['st_mo'], 2)} ({L.u(o['n_st'] / o['nmo'], 2)})" if q["r_min"] is not None else "not reachable"
                    o_(f"| {ln} · {per} · {state} | {dep} $ | {L.f(lev)} → {q['reached'] if q['reached'] else 'below 2'} · **{q['T']}** | {L.f(q['d'])} | {L.f(q['need'])} (now {L.f(o['month'])}) | "
                       + " / ".join(fp(q["req"][str(r)]) for r in RS) + f" | {sr} | {rr(q['rr1'])} · {rr(q['rr5'])} | {L.u(o['pstar'] * 100, 0)} · {fp(o['mde']['0.5'][1])} / {fp(o['mde']['1.0'][1])} |")
    J["ladder"] = LJ
    json.dump(J, open(out_js, "w", encoding="utf-8"), indent=1, default=float)
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
