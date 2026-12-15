#!/usr/bin/env python3
"""TK-1107 Wave 1A reader of the far part: W-05 (cap k, MFE before the far stop), W-04 (split exit), W-06 (far part only after a trail win, k4 table), W-17 (BTC bounce on the held far part).
Inputs (stored, read only): the engine cells p10k4 / p10h0 / p10k6 / p10k8 / p10k10 / p05k6 / p20k6 of TK-1055 (paired Δ per base first-come key, `lib55.pair_d`) and the one tick pass `w1a_farpass.py`
(model ends of the far part, pass55's first-of rule). Δ of a variant that has no engine cell (cap 5 / 7.5 / 12.5 %, BTC cells) = the engine Δ of p10h0 + far share x (model return of the variant - model return
of the A-pre no-take end; far share = 0.05 of the deposit with one lot, 0.10 with two, measured) in pp of the deposit; the model is gated against the four engine take cells first (section 0). Money = % of the deposit; pp a month = Σ / 16 (2025: Σ / 5, 2026: Σ / 11).
27 unseen days (14.11–10.12, seen, used up) = the 17th bucket: no engine cell exists for the far part there, so it is the absolute model only (section 0 shows its anchor error on the seen keys).
  srv: PYTHONPATH=$PP /data/tk592/venv/bin/python w1a_far.py <farpass.json> <out dir>
"""
import collections
import json
import sys

import numpy as np

import lib as L
import lib55 as Q
import w1a_common as C

FP = 0.10
ROOT = C.ROOT55
CELLS = ("p10k4", "p10h0", "p10k6", "p10k8", "p10k10", "p05k6", "p20k6")
KOF = {"p10k4": 4, "p10k6": 6, "p10k8": 8, "p10k10": 10}


def pm(x):
    return f"{x:+.2f}"


def trip(a):
    return f"{a['pooled']:+.2f} / {a['y25']:+.2f} / {a['y26']:+.2f}"


def main(farjson, outd):
    base_all, base = C.base_keys(ROOT)
    bkey = {L.skey(r): r for r in base}
    MO = {k: r["mo"] for k, r in bkey.items()}
    MONTHS = sorted(set(MO.values()))
    assert len(MONTHS) == 16, MONTHS
    CB = {k: C.cl_of(r["kind"], r["pnl"]) for k, r in bkey.items()}
    PPB = {k: r["pnl"] / 25.0 for k, r in bkey.items()}
    takes = {L.skey(r): r["takes"] for r in Q.raw_rows(ROOT, C.BASE)}
    D = {}
    ROWS = {}
    for c in CELLS:
        D[c], ROWS[c] = C.cell_delta(ROOT, c, base_all, base)
    far = json.load(open(farjson))
    lots = C.lot2_flags(ROOT, "p10k4")
    lots_u = C.lot2_flags("/data/tk1036/unseen/mix", C.BASE, windows=("n1", "fwd"))
    FR = {(x["w"], x["sym"], x["level"], x["sig"]): x for x in far if not x["u"] and not x.get("none")}
    UN = [x for x in far if x["u"] and not x.get("none")]
    keys = [k for k in bkey if k in FR]
    assert len(keys) == 615, len(keys)
    V = {k: FR[k]["V"] for k in keys}
    FPK = {k: 0.05 + 0.05 * lots.get(k, 1) for k in keys}     # far share of the deposit: 0.05 with one lot, 0.10 with two (measured on the engine cells, section 0)
    FPU = [0.05 + 0.05 * lots_u.get((u["w"], u["sym"], u["level"], u["sig"]), 1) for u in UN]

    def agg(d, ks=None):
        tot = {"2025": 0.0, "2026": 0.0}
        pmo = collections.defaultdict(float)
        for k in (ks if ks is not None else d):
            v = d[k]
            m = MO[k]
            pmo[m] += v
            tot["2025" if m < "2026" else "2026"] += v
        worst = min(MONTHS, key=lambda m: pmo[m])
        return dict(pooled=(tot["2025"] + tot["2026"]) / 16.0, y25=tot["2025"] / 5.0, y26=tot["2026"] / 11.0, neg=sum(1 for m in MONTHS if pmo[m] < 0), worst=(worst, pmo[worst]), pmo=pmo,
                    tot=tot["2025"] + tot["2026"])

    out = []
    P = out.append
    # ---------- anchors: the model against the engine -------------
    h0 = D["p10h0"]

    def anchored(var):
        return {k: h0[k] + FPK[k] * (V[k][var][1] - V[k]["aph0"][1]) for k in keys}
    P("# TK-1107 Wave 1A — the far part on stored rows (W-05, W-04, W-06, W-17)\n")
    P("Seen data: 16 monthly buckets 01.08.2025–13.11.2026 (615 first-come K0N keys), one place, whole deposit $500, no leverage, VIP 3, engine fills of the TK-1055 cells; pp a month = Σ / 16 "
      "(2025 Σ / 5, 2026 Σ / 11); each row prints pooled / 2025 / 2026. Seen, not pre-registered: a direction, never a verdict. Labels: **m** measured on stored rows, **mod** model on counted inputs.\n")
    P("## 0. Gates: the model extension against the stored engine cells (m)\n")
    rows = []
    for c, kk in KOF.items():
        mdl = anchored(f"ap{kk}")
        dev = np.array([mdl[k] - D[c][k] for k in keys])
        a_m, a_e = agg(mdl), agg({k: D[c][k] for k in keys})
        ad = np.abs(dev)
        rows.append([c, pm(a_e["pooled"]), pm(a_m["pooled"]), f"{int(np.sum(ad <= 0.01))} of {len(ad)}", f"{int(np.sum(ad <= 0.05))} of {len(ad)}", f"{int(np.sum(ad > 0.05))} of {len(ad)}",
                     f"{int(np.sum(ad > 0.5))} of {len(ad)}", f"{np.max(ad):.2f}", pm(a_e["y25"]) + " / " + pm(a_e["y26"]),
                     pm(a_m["y25"]) + " / " + pm(a_m["y26"])])
    P(C.md_table(["engine cell", "engine Δ pooled", "model Δ pooled", "keys within 0.01 pp of the engine", "within 0.05 pp", "over 0.05 pp", "over 0.5 pp", "largest dev pp", "engine 2025 / 2026", "model 2025 / 2026"], rows))
    # absolute anchor of the model (for the unseen bucket): Δ_h0 engine against 0.10 x (aph0 ret - rext)
    anc = np.array([h0[k] - FPK[k] * (V[k]["aph0"][1] - FR[k]["rext"]) for k in keys])
    off = 0.0                                                      # no offset: the unseen model is the far share x (return at the end - return at the base exit), nothing fitted
    yk = lambda ks_: ([a for a, k in zip(anc, keys) if MO[k] < "2026"], [a for a, k in zip(anc, keys) if MO[k] >= "2026"])
    a25, a26 = yk(keys)
    P(f"\nAbsolute anchor (for the 27 unseen days only): the deviation of the engine Δ(p10h0) from far share × (aph0 return − return at the base exit), per key, {len(anc)} keys: "
      f"within ±0.01 pp {int(np.sum(np.abs(anc) <= 0.01))}, ±0.01 … 0.05 pp {int(np.sum((np.abs(anc) > 0.01) & (np.abs(anc) <= 0.05)))}, above +0.05 pp {int(np.sum(anc > 0.05))}, below −0.05 pp {int(np.sum(anc < -0.05))}; "
      f"above zero {int(np.sum(anc > 0))} keys, below zero {int(np.sum(anc < 0))}, at zero {int(np.sum(anc == 0))}; Σ over the keys {float(np.sum(anc)):+.2f} pp (2025 {len(a25)} keys {float(np.sum(a25)):+.2f}, 2026 {len(a26)} keys {float(np.sum(a26)):+.2f}) (m). "
      "The unseen numbers below are this absolute model without any offset: they are **mod**, not engine rows.\n")

    def unseen_d(var):
        return {i: FPU[i] * (u["V"][var][1] - u["rext"]) + off for i, u in enumerate(UN)}

    def unseen_line(name, dd, extra=""):
        n = len(dd)
        s = sum(dd.values())
        pos = sum(1 for v in dd.values() if v > 0)
        return f"| {name} | {n} | {s:+.2f} | {pos} / {n - pos} | {extra} |"

    # ---------------- W-05 -------------------
    P("## 1. W-05 — the far part's MFE before the far stop; the cap k; p05k4\n")
    pool_s = [k for k in keys if V[k]["aph0"][0] == "stop"]
    pool4 = [k for k in keys if V[k]["ap4"][0] == "stop"]
    P(f"Far-stop pools (model labels, S 6 %): A-pre without a take {len(pool_s)} keys (engine p10h0: 264 stop rows, p10k6 259), with the +4R take {len(pool4)} keys (engine p10k4: 240). "
      "MFE = the deepest fall (% of the fill) before the far part ends.\n")
    for nm, pool, var in (("A-pre no take (p10h0 pool)", pool_s, "aph0"), ("+4R take (p10k4 pool)", pool4, "ap4")):
        P(f"### 1.1 MFE before the far stop, {nm}: count that touched a fall of X % before the stop (m)\n")
        rows = []
        for per, flt in (("2025", lambda m: m < "2026"), ("2026", lambda m: m >= "2026"), ("pooled", lambda m: True)):
            ks = [k for k in pool if flt(MO[k])]
            mf = np.array([V[k][var][3] for k in ks]) if ks else np.array([0.0])
            cells = [per, len(ks)]
            for th in ("5.0", "7.5", "10.0", "12.5", "15.0"):
                n_t = sum(1 for k in ks if FR[k]["ft"][th] is not None and V[k][var][2] is not None and FR[k]["ft"][th] < V[k][var][2])
                cells.append(f"{n_t} ({100 * n_t / max(len(ks), 1):.0f} %)")
            cells.append(" / ".join(f"{int(np.sum(mf >= q))}" for q in (1.0, 2.5, 5.0, 10.0)) + f" of {len(ks)}")
            rows.append(cells)
        P(C.md_table(["period", "far stops n", "touched 5 % first", "7.5 %", "10 %", "12.5 %", "15 %", "stops with MFE before the stop ≥ 1 % / 2.5 % / 5 % / 10 % (n)"], rows))
        P("")
    P("### 1.2 Transition table: what each cap does to the keys of the no-take A-pre line (model labels; pp a month = Σ / 16; Δ vs the base, anchored on the engine p10h0) (m / mod)\n")
    rows = []
    CAPV = (("cap 5 % (2R)", "ap2"), ("cap 7.5 % (3R)", "ap3"), ("cap 10 % (4R) = p10k4", "ap4"), ("cap 12.5 % (5R)", "ap5"), ("cap 15 % (6R) = p10k6", "ap6"), ("cap 20 % (8R)", "ap8"), ("cap 25 % (10R)", "ap10"), ("no take = p10h0", "aph0"))
    DV = {}
    for nm, var in CAPV:
        dd = anchored(var)
        DV[var] = dd
        a = agg(dd)
        inc = {k: dd[k] - h0[k] for k in keys}
        ai = agg(inc)
        tr = collections.defaultdict(lambda: [0, 0.0])
        for k in keys:
            if V[k][var][0] == "take":
                t = tr[("take from " + V[k]["aph0"][0])]
                t[0] += 1
                t[1] += inc[k]
        trs = "; ".join(f"{a_} {n_} · {s_ / 16:+.2f}" for a_, (n_, s_) in sorted(tr.items())) or "—"
        lab = collections.Counter(V[k][var][0] for k in keys)
        rows.append([nm, f"{lab['stop']} / {lab['take']} / {lab['pre']} / {lab['cap']}", trip(a), pm(ai["pooled"]), f"{a['neg']} · {a['worst'][1]:+.2f} ({a['worst'][0]})", trs])
    P(C.md_table(["cap", "far stop / take / pre-empted / cap n", "Δ vs base pooled / 2025 / 2026", "increment over no-take pooled", "months < 0 · worst month", "keys that become a take: from which end, n · pp a month"], rows))
    P("\nEngine rows beside (m): " + "; ".join(f"{c} {trip(agg({k: D[c][k] for k in keys}))}" for c in ("p10k4", "p10k6", "p10k8", "p10k10", "p10h0")) + ".\n")
    P("### 1.3 p05k4 (fp 5 % with the +4R cap; no stored cell, the share dial is linear: engine p05k6 / p10k6 and p05h0 / p10h0 below) (mod)\n")
    a05, a10 = agg({k: D["p05k6"][k] for k in keys}), agg({k: D["p10k6"][k] for k in keys})
    a20 = agg({k: D["p20k6"][k] for k in keys})
    P(f"Dial check (m): p05k6 {trip(a05)} against 0.5 × p10k6 {a10['pooled'] / 2:+.2f}; p20k6 {trip(a20)} against 2 × p10k6 {2 * a10['pooled']:+.2f}. "
      f"p05k4 = 0.5 × p10k4 (engine cell {trip(agg({k: D['p10k4'][k] for k in keys}))}): **{agg({k: 0.5 * D['p10k4'][k] for k in keys})['pooled']:+.2f}** pooled, "
      f"worst month {0.5 * agg({k: D['p10k4'][k] for k in keys})['worst'][1]:+.2f} (mod: arithmetic on the dial).\n")
    P("### 1.4 By month: the cap lines (Δ vs the base, pp of the deposit in the month) (m / mod); the last row = the 27 unseen days (mod, absolute model)\n")
    heads = ["month", "keys", "p10k4 engine", "cap 5 %", "cap 7.5 %", "cap 12.5 %", "p10h0 engine", "p05k4 = ½ p10k4"]
    rows = []
    for m in MONTHS:
        ks = [k for k in keys if MO[k] == m]
        rows.append([m, len(ks)] + [pm(sum(x[k] for k in ks)) for x in (D["p10k4"], DV["ap2"], DV["ap3"], DV["ap5"], D["p10h0"])] + [pm(0.5 * sum(D["p10k4"][k] for k in ks))])
    P(C.md_table(heads, rows))
    P("")
    uu = {v: sum(unseen_d(v).values()) for v in ("ap4", "ap2", "ap3", "ap5", "aph0")}
    P(f"27 unseen days (24 keys, mod): p10k4 {uu['ap4']:+.2f}, cap 5 % {uu['ap2']:+.2f}, cap 7.5 % {uu['ap3']:+.2f}, cap 12.5 % {uu['ap5']:+.2f}, no take {uu['aph0']:+.2f} pp over the 27 days "
      f"(far labels p10k4: {dict(collections.Counter(u['V']['ap4'][0] for u in UN))}); no cut may be chosen on these days.\n")

    # ---------------- W-04 -------------------
    P("## 2. W-04 — the split exit of the far part (stored-row model on the engine cells)\n")
    d4, d6, d8, d10 = (D[c] for c in ("p10k4", "p10k6", "p10k8", "p10k10"))
    SPL = {"p10k4 (take all at +4R)": d4, "p10h0 (hold all)": h0, "S1 ½ at +4R, ½ hold": {k: 0.5 * (d4[k] + h0[k]) for k in keys},
           "S2 ½ at +4R, ½ at +6R": {k: 0.5 * (d4[k] + d6[k]) for k in keys}, "S3 ½ at +4R, ½ at +8R": {k: 0.5 * (d4[k] + d8[k]) for k in keys},
           "S4 ½ at +4R, ½ at +10R": {k: 0.5 * (d4[k] + d10[k]) for k in keys}, "S5 ¼ at +4R, ¾ hold": {k: 0.25 * d4[k] + 0.75 * h0[k] for k in keys},
           "S6 ¾ at +4R, ¼ hold": {k: 0.75 * d4[k] + 0.25 * h0[k] for k in keys},
           "oracle: per key the better of take / hold (never errs)": {k: max(d4[k], h0[k]) for k in keys}}
    inc = {k: d4[k] - h0[k] for k in keys}
    top10 = sorted(keys, key=lambda k: -inc[k])[:10]
    ai = agg(inc)
    share10 = sum(inc[k] for k in top10) / sum(inc.values()) if sum(inc.values()) else float("nan")
    P(f"The take's own increment (p10k4 − p10h0): {trip(ai)} pp a month; its 10 largest keys hold {100 * share10:.0f} % of it (m; the TK-1055 record says 91 %). The rows below are "
      "**fixed rules** (halves at fixed rungs) except the last, which is a hindsight pick.\n")
    rows = []
    for nm, dd in SPL.items():
        a = agg(dd)
        a_no = agg(dd, [k for k in keys if k not in top10])
        own10 = sorted(keys, key=lambda k: -dd[k])[:10]
        a_own = agg(dd, [k for k in keys if k not in own10])
        rows.append([nm, trip(a), f"{a['neg']} · {a['worst'][1]:+.2f} ({a['worst'][0]})", pm(a_no["pooled"]), pm(a_own["pooled"])])
    P(C.md_table(["rule", "Δ vs base pooled / 2025 / 2026", "months < 0 · worst", "without the 10 keys of the take's increment (pooled)", "without its own 10 largest keys (pooled)"], rows))
    orc = SPL["oracle: per key the better of take / hold (never errs)"]
    P(f"\nHindsight bound above p10k4: oracle − p10k4 = **{agg(orc)['pooled'] - agg(d4)['pooled']:+.2f}** pp a month (the plan's +1.39 is this pick, counted on the card); the plain fixed split S1 gives "
      f"{agg(SPL['S1 ½ at +4R, ½ hold'])['pooled'] - agg(d4)['pooled']:+.2f} above p10k4 and {agg(SPL['S1 ½ at +4R, ½ hold'])['pooled'] - agg(h0)['pooled']:+.2f} above p10h0 (m: linear in the two engine cells).\n")
    tk = [k for k in keys if V[k]["ap4"][0] == "take"]
    ot = [k for k in keys if V[k]["ap4"][0] != "take"]
    up = [k for k in tk if inc[k] > 1e-9]
    dn = [k for k in tk if inc[k] < -1e-9]
    nz = [k for k in ot if abs(inc[k]) > 1e-9]
    P("### 2.0 Where the oracle comes from: keys whose +4R end is a take (model) against the others, increment = engine p10k4 − p10h0 per key (m)\n")
    P(C.md_table(["group", "keys", "of them Δ > 0", "Σ Δ > 0 pp a month", "of them Δ < 0", "Σ Δ < 0 pp a month", "net pp a month"],
                 [["take keys (the +4R touch happens after the base exit)", len(tk), len(up), pm(sum(inc[k] for k in up) / 16), len(dn), pm(sum(inc[k] for k in dn) / 16), pm(sum(inc[k] for k in tk) / 16)],
                  ["other keys with a non-zero difference (engine path differences, no take)", len(nz), sum(1 for k in nz if inc[k] > 0), pm(sum(inc[k] for k in nz if inc[k] > 0) / 16), sum(1 for k in nz if inc[k] < 0),
                   pm(sum(inc[k] for k in nz if inc[k] < 0) / 16), pm(sum(inc[k] for k in nz) / 16)]]))
    P(f"\nThe continuations the take gives up (take keys with the hold better): {len(dn)} keys, {sum(inc[k] for k in dn) / 16:+.2f} pp a month (the card's 76 · −1.39 is this count on the 610 keys of its own pass; here "
      f"the engine rows give {len(dn)} · {sum(inc[k] for k in dn) / 16:+.2f}). The full oracle above also takes the {sum(1 for k in nz if inc[k] < 0)} non-take keys where the hold cell happens to be higher "
      f"({sum(-inc[k] for k in nz if inc[k] < 0) / 16:+.2f} pp): an artefact of the two engine cells, not a continuation. **Oracle on the take keys only: {sum(-inc[k] for k in dn) / 16:+.2f} above p10k4.**\n")
    P("### 2.1 Far-part mechanism of S1 (the vessel each key's far part sits in; model labels of the +4R and no-take ends; Σ in pp a month = Σ / 16 of the S1 Δ) (mod)\n")
    mech = collections.defaultdict(lambda: [0, 0.0])
    s1 = SPL["S1 ½ at +4R, ½ hold"]
    for k in keys:
        mech[(V[k]["ap4"][0], V[k]["aph0"][0])][0] += 1
        mech[(V[k]["ap4"][0], V[k]["aph0"][0])][1] += s1[k]
    P(C.md_table(["+4R end → no-take end", "n keys", "S1 Σ pp a month"], [[f"{a_} → {b_}", n_, pm(s_ / 16)] for (a_, b_), (n_, s_) in sorted(mech.items())]))
    P("\n### 2.2 By month (Δ vs the base, pp of the deposit in the month) (m)\n")
    rows = []
    for m in MONTHS:
        ks = [k for k in keys if MO[k] == m]
        rows.append([m, len(ks)] + [pm(sum(SPL[n][k] for k in ks)) for n in ("p10k4 (take all at +4R)", "p10h0 (hold all)", "S1 ½ at +4R, ½ hold", "S2 ½ at +4R, ½ at +6R", "oracle: per key the better of take / hold (never errs)")])
    P(C.md_table(["month", "keys", "p10k4", "p10h0", "S1", "S2", "oracle"], rows))
    s_u = {v: unseen_d(v) for v in ("ap4", "aph0", "ap6")}
    n_u = len(UN)
    sk4, sh0, sk6 = (sum(s_u[v].values()) for v in ("ap4", "aph0", "ap6"))
    orc_u = sum(max(s_u["ap4"][i], s_u["aph0"][i]) for i in s_u["ap4"])
    P(f"\n27 unseen days ({n_u} keys, mod): p10k4 {sk4:+.2f}, p10h0 {sh0:+.2f}, S1 {0.5 * (sk4 + sh0):+.2f}, S2 {0.5 * (sk4 + sk6):+.2f}, oracle {orc_u:+.2f} pp over the 27 days.\n")

    # ---------------- W-06 -------------------
    P("## 3. W-06 — hold the far part only after a trail win (the k4 table; k6 and no-take beside)\n")
    part = {}
    for k in keys:
        b = bkey[k]
        if b["kind"] == "stop":
            part[k] = "base stop"
        elif b["kind"] == "trail":
            part[k] = "trail win"
        elif takes.get(k, 0) >= 1:
            part[k] = "rt exit with >= 1 take"
        else:
            part[k] = "rt exit with no take"
    PN = ("trail win", "rt exit with >= 1 take", "rt exit with no take", "base stop")
    P(f"Base exit kinds: {dict(collections.Counter(bkey[k]['kind'] for k in keys))}.\n")
    rows = []
    for pn in PN:
        ks = [k for k in keys if part[k] == pn]
        cells = [pn, len(ks), sum(1 for k in ks if V[k]["ap4"][0] == "stop")]
        for c in ("p10k4", "p10k6", "p10h0"):
            a = agg(D[c], ks)
            cells.append(trip(a))
        rows.append(cells)
    P(C.md_table(["base exit kind", "keys", "far stops n (+4R model)", "Δ p10k4 pooled / 2025 / 2026", "Δ p10k6", "Δ p10h0"], rows))
    P("")
    rules = {"always (plain p10k4)": lambda k: True, "R-trail: only after a trail win": lambda k: part[k] == "trail win", "R-take: after >= 1 take leg (trail win or rt with take)": lambda k: part[k] in ("trail win", "rt exit with >= 1 take"),
             "price twin: base trade net >= +1.0 % of the deposit": lambda k: PPB[k] >= 1.0, "price twin: base trade net >= +0.5 %": lambda k: PPB[k] >= 0.5,
             "opposite: only after non-wins (rt no take + base stop)": lambda k: part[k] in ("rt exit with no take", "base stop")}
    rows = []
    for nm, f in rules.items():
        ks = [k for k in keys if f(k)]
        a = agg(d4, ks)
        a6 = agg(d6, ks)
        rows.append([nm, len(ks), sum(1 for k in ks if V[k]["ap4"][0] == "stop"), trip(a), f"{a['neg']} · {a['worst'][1]:+.2f} ({a['worst'][0]})", trip(a6)])
    hind = {k: max(d4[k], 0.0) for k in keys}
    ah = agg(hind)
    rows.append(["hindsight bound: hold only the keys with Δ > 0 (never errs)", sum(1 for k in keys if d4[k] > 0), "—", trip(ah), f"{ah['neg']} · {ah['worst'][1]:+.2f} ({ah['worst'][0]})", "—"])
    P(C.md_table(["rule (in the moment: known at the base exit)", "keys held", "far stops n", "Δ p10k4 pooled / 2025 / 2026", "months < 0 · worst", "same rule on p10k6 (the plan's +0.80)"], rows))
    P("\n### 3.1 By month, trail-win keys and the price twin (k4 engine Δ, pp of the deposit in the month; n = keys held) (m)\n")
    rows = []
    tw = rules["R-trail: only after a trail win"]
    tp = rules["price twin: base trade net >= +1.0 % of the deposit"]
    for m in MONTHS:
        a_ = [k for k in keys if MO[k] == m and tw(k)]
        b_ = [k for k in keys if MO[k] == m and tp(k)]
        rows.append([m, len(a_), sum(1 for k in a_ if V[k]["ap4"][0] == "stop"), pm(sum(d4[k] for k in a_)), len(b_), sum(1 for k in b_ if V[k]["ap4"][0] == "stop"), pm(sum(d4[k] for k in b_)),
                     pm(sum(d4[k] for k in keys if MO[k] == m))])
    P(C.md_table(["month", "trail-win keys", "far stops", "R-trail Δ", "net ≥ 1 % keys", "far stops", "twin Δ", "all keys (plain p10k4) Δ"], rows))
    ku = collections.Counter()
    sdu = unseen_d("ap4")
    sk = {"trail win": 0.0, "other": 0.0}
    for i, u in enumerate(UN):
        kk = "trail win" if u["kind"] == "trail" else "other"
        ku[kk] += 1
        sk[kk] += sdu[i]
    P(f"\n27 unseen days (mod): trail-win keys {ku['trail win']} · {sk['trail win']:+.2f}; other keys {ku['other']} · {sk['other']:+.2f}; all {len(UN)} · {sum(sdu.values()):+.2f} pp over the 27 days.\n")

    # ---------------- W-17 -------------------
    P("## 4. W-17 — BTC bounce (and the alt's own bounce) as an extra exit of the held far part\n")
    P("Fire = the first minute close at or after the base exit with BTC ≥ its low since our entry × (1 + X bps) after a drop of D bps from the running max (`ceiling.bounce_fire` machine, decision at the minute "
      "close, market exit 4 ms later). Δ = the engine p10k4 Δ + far share × (return with the fire − return of the +4R end), anchored model (mod). The twin by price alone = the alt coin's own minute closes, Y bps "
      "off its own low. «Always fires» = the far part is closed at the base exit (no far part): Δ vs the base = 0, i.e. −p10k4 against p10k4.\n")
    base4 = agg(d4)
    P(f"Reference: p10k4 {trip(base4)}; no-take p10h0 {trip(agg(h0))}.\n")
    rows = []

    def cellrow(nm, var, ref_var, ref_d):
        dd = {k: ref_d[k] + FPK[k] * (V[k][var][1] - V[k][ref_var][1]) for k in keys if var in V[k]}
        if len(dd) < len(keys):
            return None
        a = agg(dd)
        rep = collections.defaultdict(lambda: [0, 0.0])
        for k in keys:
            if V[k][var][0] in ("btc", "own"):
                t = rep[V[k][ref_var][0]]
                t[0] += 1
                t[1] += FPK[k] * (V[k][var][1] - V[k][ref_var][1])
        nf = sum(1 for k in keys if V[k][var][0] in ("btc", "own"))
        bound = sum(max(0.0, FPK[k] * (V[k][var][1] - V[k][ref_var][1])) for k in keys) / 16.0
        parts = "; ".join(f"{a_}→cut {n_} · {s_ / 16:+.2f}" for a_, (n_, s_) in sorted(rep.items()))
        return [nm, nf, trip(a), pm(a["pooled"] - agg(ref_d)["pooled"]), f"{a['neg']} · {a['worst'][1]:+.2f} ({a['worst'][0]})", parts, pm(bound)]
    for Dd in (0, 100, 200):
        for X in (10, 30, 50, 100, 200):
            r = cellrow(f"BTC D {Dd} X {X} on p10k4", f"apb4_{Dd}_{X}", "ap4", d4)
            if r:
                rows.append(r)
    for Y in (100, 300, 1000):
        r = cellrow(f"own price Y {Y} bps on p10k4 (twin)", f"apo4_{Y}", "ap4", d4)
        if r:
            rows.append(r)
    P(C.md_table(["cell", "fires that cut the far part n", "Δ vs base pooled / 2025 / 2026", "Δ vs p10k4", "months < 0 · worst", "what the cut replaced: n · pp a month", "hindsight bound (cut only where it helps) pp"], rows))
    P("\nSame rule on the no-take far part (the take replaced by the fire):\n")
    rows = []
    for Dd in (0, 100, 200):
        for X in (30, 100, 200):
            r = cellrow(f"BTC D {Dd} X {X} on p10h0", f"ah0b_{Dd}_{X}", "aph0", h0)
            if r:
                rows.append(r)
    for Y in (300, 1000):
        r = cellrow(f"own price Y {Y} bps on p10h0 (twin)", f"aho_{Y}", "aph0", h0)
        if r:
            rows.append(r)
    P(C.md_table(["cell", "fires that cut n", "Δ vs base pooled / 2025 / 2026", "Δ vs p10h0", "months < 0 · worst", "what the cut replaced: n · pp a month", "hindsight bound pp"], rows))
    P("\n### 4.1 By month for the cells with the most fires (Δ vs p10k4, pp in the month) (mod)\n")
    cand = [(f"apb4_{Dd}_{X}", f"D{Dd} X{X}") for Dd in (0, 100, 200) for X in (100, 200)]
    rows = []
    for m in MONTHS:
        ks = [k for k in keys if MO[k] == m]
        rows.append([m, len(ks)] + [pm(sum(FPK[k] * (V[k][v][1] - V[k]["ap4"][1]) for k in ks if v in V[k])) for v, _ in cand])
    P(C.md_table(["month", "keys"] + [nm for _, nm in cand], rows))
    cnt = {v: sum(1 for u in UN if v in u["V"] and u["V"][v][0] == "btc") for v, _ in cand}
    P(f"\n27 unseen days (mod): BTC fires that cut the far part (of {len(UN)} keys): {cnt}.\n")
    open(f"{outd}/far.md", "w", encoding="utf-8").write("\n".join(out) + "\n")
    print("written", f"{outd}/far.md")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
