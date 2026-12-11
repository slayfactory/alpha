"""TK-985 Part 3 + arm 2 read (PS-1332 §3, PS-1333 items 8–9, PS-1335 items 3–4, PS-1341, PS-1342, PS-1343 / PS-1344 (b)).

  PYTHONUTF8=1 python tools/p42/tk985/part3.py data/tk985/p3 tools/p42/tk985/cells3.txt kb/task/TK-985/data/part3.md data/tk985/part3.json

Rows: data/tk985/p3/rows-<cell>.csv (dump3.py on srv). Periods (amendment 6): Aug–Dec 2025, Jan–Nov 2026.
Owner lines: position = deposit, L1, first-come (as TK-983), simple month % (compounded beside); risk-unit month % = size × 2,5 ÷ s (cap 2×) beside.
Decision unit (PS-1333 item 8, PS-1335 item 4): gross expectancy per trade, all engine trades (no first-come), stop axis in R (R = the cell's average
gross stop, % of filled notional), take / time axes in bps of filled notional; «≥ 2 SE above base» = paired on matched setups (coin, entry ± 60 s).
"""
import csv
import json
import math
import sys

import numpy as np

sys.path.insert(0, "tools/p42/tk985")
import lib as L  # noqa: E402

PER = {"Aug–Dec 2025": ("2025-08-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-01")}
L.YEARS.update(PER)
BASES = {"cn": ("K0N + e", "x_e25_cn"), "k5": ("K5N + e", "k5n_e25")}
SS = ("1.0", "1.5", "2.0", "2.5", "3.0", "4.0", "10")
MS = ("0.5", "0.75", "1", "1.5", "2")
S1 = ("2.0", "1.5", "1.0", "0.75", "0.5")
TS = (3.0, 4.0, 5.0, 7.0)
# amendment 6 budgets (ex-stop loss allowed, % of deposit) — printed beside A2
BUD = {("cn", "Aug–Dec 2025"): {3: 1.49, 4: 1.24, 5: 0.99}, ("cn", "2026"): {3: 1.75, 4: 1.25, 5: 0.75},
       ("k5", "Aug–Dec 2025"): {3: 1.69, 4: 1.40, 5: 1.10}, ("k5", "2026"): {3: 2.27, 4: 1.54, 5: 0.80}}


def name(b, s, m):
    if s == "2.5" and m == "1":
        return BASES[b][1]
    if b == "k5" and s == "3.0" and m == "1":
        return "k5n_e25_s30"
    sp = s.replace(".", "p") if "." in s else s + "p0"
    return f"{b}_s{sp}_m{m.replace('.', '')}"


def load_all(root, cell):
    out = []
    for r in csv.DictReader(open(f"{root}/rows-{cell}.csv", encoding="utf-8")):
        out.append(dict(sym=r["sym"], ent=int(r["ent"]), ext=int(r["ext"]), day=r["day"], mo=r["mo"], pnl=float(r["pnl"]), cl=r["cl"],
                        kind=r["kind"], gross=float(r["gross"]), fees=float(r["fees"]), notional=float(r["notional"]), fc=r["fc"] == "1", lot2=r["lot2"]))
    return out


def per(rows, p):
    lo, hi = PER[p]
    return [r for r in rows if lo <= r["day"] < hi]


def owner(rows, p, scale=1.0):
    """owner metrics, first-come, position = deposit; scale = risk-unit factor."""
    kept = [dict(r, pnl=r["pnl"] * scale) for r in rows if r["fc"]]
    Y = L.Year(kept, p)
    m = L.metrics(Y)
    x = Y.x * 100
    nm = len(Y.mos)
    out = dict(N=len(x) / nm, month=x.sum() / nm, comp=m["mean_mo"], neg=m["neg"], nmo=nm, gap=m["gap"], dd=m["dd"], sharpe=m["sharpe"], ss=m["ss"], mm=m["mm"],
               wr=m["wr"], rr=m["rr"], worst=float(x.min()))
    for k, c in (("w", 0), ("s", 1), ("t", 2)):
        v = x[Y.c == c]
        out["n" + k] = len(v) / nm
        out["a" + k] = abs(v.mean()) if len(v) else 0.0
    nl = out["ns"] + out["nt"]
    out["L"] = (out["ns"] * out["as"] + out["nt"] * out["at"]) / nl if nl else 0.0
    out["req"] = {T: (T / (out["N"] * out["L"]) + 1) / (out["rr"] + 1) * 100 for T in TS} if out["L"] > 0 else {}
    out["months"] = [float(v) for v in m["months"]]
    out["mos"] = Y.mos
    return out


def gross_unit(rows):
    """all engine trades: gross % of filled notional per trade, R = average gross stop (abs)."""
    g = np.array([r["gross"] / r["notional"] * 100 for r in rows if r["notional"] > 0])
    st = np.array([r["gross"] / r["notional"] * 100 for r in rows if r["notional"] > 0 and r["cl"] == "stop"])
    fee = np.array([r["fees"] / r["notional"] * 100 for r in rows if r["notional"] > 0])
    R = abs(st.mean()) if len(st) >= 5 else float("nan")
    return dict(n=len(g), bps=g.mean() * 100, se_bps=g.std(ddof=1) / math.sqrt(len(g)) * 100, R=R, gR=g.mean() / R if R == R else float("nan"),
                fee_bps=fee.mean() * 100, nst=len(st))


def match(base, cell, tol=60_000):
    """pairs (base row, cell row) by coin and entry ± 60 s (each row used once, nearest first)."""
    by = {}
    for r in cell:
        by.setdefault(r["sym"], []).append(r)
    for v in by.values():
        v.sort(key=lambda r: r["ent"])
    used = set()
    pairs = []
    for b in base:
        best = None
        for r in by.get(b["sym"], []):
            d = abs(r["ent"] - b["ent"])
            if d <= tol and id(r) not in used and (best is None or d < best[0]):
                best = (d, r)
        if best:
            used.add(id(best[1]))
            pairs.append((b, best[1]))
    return pairs


def paired(pairs, Rb, Rc):
    """cell − base per matched setup: bps and R units; mean, SE, z."""
    if len(pairs) < 10:
        return None
    db = np.array([(c["gross"] / c["notional"] - b["gross"] / b["notional"]) * 1e4 for b, c in pairs if b["notional"] > 0 and c["notional"] > 0])
    dr = np.array([(c["gross"] / c["notional"] * 100 / Rc - b["gross"] / b["notional"] * 100 / Rb) for b, c in pairs if b["notional"] > 0 and c["notional"] > 0]) \
        if Rb == Rb and Rc == Rc else None
    out = dict(n=len(db), d_bps=db.mean(), se_bps=db.std(ddof=1) / math.sqrt(len(db)))
    out["z_bps"] = out["d_bps"] / out["se_bps"] if out["se_bps"] > 0 else 0.0
    if dr is not None:
        out["d_R"], out["se_R"] = dr.mean(), dr.std(ddof=1) / math.sqrt(len(dr))
        out["z_R"] = out["d_R"] / out["se_R"] if out["se_R"] > 0 else 0.0
    return out


def trans(pairs):
    """class transitions base → cell on matched setups: n and $ (cell − base)."""
    t = {}
    for b, c in pairs:
        k = (b["cl"], c["cl"])
        n, d = t.get(k, (0, 0.0))
        t[k] = (n + 1, d + c["pnl"] - b["pnl"])
    return t


def main():
    root, cells_f, out_md, out_js = sys.argv[1:5]
    cells = [ln.split()[0] for ln in open(cells_f, encoding="utf-8") if ln.strip()]
    rows = {c: load_all(root, c) for c in cells}
    J = {}
    W = []
    o = W.append
    o("### Part 3 + arm 2 (A2 «s1» stop of lot 1 while lot 2 is pending) — engine batch /data/tk985/p3, binary alpha-tk985 e65815ed, 16 windows, 82 cells (72 grid + 10 s1)\n")
    o("Gates: G3 (base cells byte-equal to TK-960 b2 / b3) and G3b (k5n_e25_s30 byte-equal to b3) PASS in all 16 windows. Cells tried: 72 grid + 10 s1 = 82 (stated in every table). "
      "Owner lines = position = deposit, L1, first-come, simple month % (compounded beside); decision unit = gross per trade on all engine trades.\n")
    for b, (bn, bcell) in BASES.items():
        for p in PER:
            key = f"{bn} {p}"
            base_all = per(rows[bcell], p)
            gb = gross_unit(base_all)
            ob = owner(rows[bcell], p)
            J[key] = dict(base=dict(o=ob, g=gb), cells={})
            # ---- surface: owner line and decision unit ----
            o(f"\n## {key} — stop × take surface (72 cells tried; base s 2,5 m 1: month {L.f(ob['month'])} %, WR {L.u(ob['wr'], 1)} %, R:R {L.u(ob['rr'], 2)}, "
              f"gross {L.u(gb['bps'], 1)} bps / trade, R = {L.u(gb['R'], 2)} %, {L.u(gb['gR'], 3)} R)\n")
            o("Owner line per cell: month % at position = deposit · [risk-unit month %] · WR % · R:R · stops n a month. Decision unit: Δ gross per matched setup vs base "
              "(stop axis in R, take axis in bps) with z = Δ ÷ paired SE.\n")
            o("| s \\ m | " + " | ".join(f"m {L.u(float(m), 2)}" for m in MS) + " |")
            o("|---|" + "---|" * len(MS))
            for s in SS:
                cellsrow = []
                for m in MS:
                    c = name(b, s, m)
                    ca = per(rows[c], p)
                    oc = owner(rows[c], p)
                    ru = owner(rows[c], p, min(2.5 / float(s), 2.0))
                    gc = gross_unit(ca)
                    pr = paired(match(base_all, ca), gb["R"], gc["R"]) if c != bcell else None
                    J[key]["cells"][c] = dict(o=oc, ru=ru["month"], ru_comp=ru["comp"], g=gc, paired=pr, s=s, m=m)
                    zt = "base" if c == bcell else (f"ΔR {L.f(pr['d_R'], 3)} (z {L.f(pr['z_R'], 1)}) · Δ {L.f(pr['d_bps'], 1)} bps (z {L.f(pr['z_bps'], 1)})"
                                                     if pr and "d_R" in pr and s != "10" else f"Δ {L.f(pr['d_bps'], 1)} bps (z {L.f(pr['z_bps'], 1)})" if pr else "—")
                    cellsrow.append(f"{L.f(oc['month'])} [{L.f(ru['month'])}] · {L.u(oc['wr'], 0)} · {L.u(oc['rr'], 2)} · {L.u(oc['nt'], 1)}<br>{zt}")
                o(f"| s {s} | " + " | ".join(cellsrow) + " |")
            # time exit
            c = f"{b}_tt15"
            ca = per(rows[c], p)
            oc = owner(rows[c], p)
            gc = gross_unit(ca)
            pr = paired(match(base_all, ca), gb["R"], gc["R"])
            J[key]["cells"][c] = dict(o=oc, g=gc, paired=pr)
            o(f"\nTime exit 15 min (s 2,5, m 1): month {L.f(oc['month'])} %, WR {L.u(oc['wr'], 1)}, R:R {L.u(oc['rr'], 2)}, stops {L.u(oc['nt'], 2)} a month; "
              f"Δ gross {L.f(pr['d_bps'], 1)} bps per matched setup (z {L.f(pr['z_bps'], 1)}, n {pr['n']}); fees {L.u(gc['fee_bps'], 1)} vs {L.u(gb['fee_bps'], 1)} bps.")
            # ---- A2 s1 ladder ----
            o(f"\n**A2 «s1» ladder, {key}** (5 values tried on 2 bases; best of 5 is not a setup). Per month: stops n · avg %, small n · avg %, wins n · avg %; Δ vs base a month; "
              f"class changes on matched setups (base → cell: n, Δ $); ex-stop loss vs the amendment 6 budget (T 3 / 4 / 5: "
              + " / ".join(L.u(v, 2) for v in BUD[(b, p)].values()) + " %).\n")
            o("| cell | month % (compounded) | stops n · % | small n · % | wins n · % | WR % | R:R | P(<0) months | days to a new high | max stops / minuses in a row | Sharpe | Δ month % from stops · small · wins (vs base) | stop → small / win | win → stop / small | cost per removed stop (small + wins), % of deposit |")
            o("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
            for s1 in ("base",) + S1:
                c = bcell if s1 == "base" else f"{b}_s1_{s1.replace('.', '')}"
                oc = owner(rows[c], p)
                ca = per(rows[c], p)
                fc_b = [r for r in base_all if r["fc"]]
                fc_c = [r for r in ca if r["fc"]]
                tr = trans(match(fc_b, fc_c)) if s1 != "base" else {}
                nm = oc["nmo"]
                d = {k: (oc["n" + k] * oc["a" + k] - ob["n" + k] * ob["a" + k]) * (1 if k == "w" else -1) for k in ("t", "s", "w")}
                rem = ob["nt"] - oc["nt"]
                lps = (-(d["s"] + d["w"]) / rem) if rem > 0 else float("nan")   # what the removed stops cost elsewhere, % of deposit per removed stop
                def t(a, z):
                    n, dd = tr.get((a, z), (0, 0.0))
                    return f"{n} · {L.f(dd / 25, 1)} %"
                J[key]["cells"][c] = dict(o=oc, tr={f"{a}>{z}": v for (a, z), v in tr.items()}, d=d, lps=lps)
                o(f"| {'base' if s1 == 'base' else 's1 ' + s1} | {L.f(oc['month'])} ({L.f(oc['comp'])}) | {L.u(oc['nt'], 2)} · −{L.u(oc['at'], 2)} | {L.u(oc['ns'], 1)} · −{L.u(oc['as'], 3)} | "
                  f"{L.u(oc['nw'], 1)} · +{L.u(oc['aw'], 3)} | {L.u(oc['wr'], 1)} | {L.u(oc['rr'], 2)} | {oc['neg']} / {nm} | {L.u(oc['gap'], 0)} | {oc['ss']} / {oc['mm']} | {L.u(oc['sharpe'], 2)} | "
                  + ("—" if s1 == "base" else f"{L.f(d['t'])} · {L.f(d['s'])} · {L.f(d['w'])}") + " | "
                  + ("—" if s1 == "base" else f"{t('stop', 'small')} / {t('stop', 'win')}") + " | "
                  + ("—" if s1 == "base" else f"{t('win', 'stop')} / {t('win', 'small')}") + " | "
                  + ("—" if s1 == "base" or lps != lps else L.u(lps, 2)) + " |")
            o("\nBy month (month % at position = deposit; base → s1 2,0 / 1,5 / 1,0 / 0,75 / 0,5):\n")
            o("| month | base | " + " | ".join(f"s1 {s}" for s in S1) + " |")
            o("|---|---|" + "---|" * len(S1))
            for i, mo in enumerate(ob["mos"]):
                vals = [J[key]["cells"][bcell]["o"]["months"][i]] + [J[key]["cells"][f"{b}_s1_{s.replace('.', '')}"]["o"]["months"][i] for s in S1]
                o(f"| {mo} | " + " | ".join(L.f(v) for v in vals) + " |")
            # ---- s 10 extra read: base stop trades without the hard stop ----
            c10 = name(b, "10", "1")
            pairs = match([r for r in base_all if r["cl"] == "stop"], per(rows[c10], p))
            kinds = {}
            for bb, cc in pairs:
                kinds.setdefault(cc["kind"], []).append(cc["pnl"] / 25)
            loss = sorted(cc["pnl"] / 25 for _, cc in pairs)
            nst = sum(1 for r in base_all if r["cl"] == "stop")
            o(f"\n**No hard stop (s 10 %, m 1), {key}:** {len(pairs)} of {nst} base stop trades matched; where they end without the stop (exit kind: n · avg % of deposit at L1): "
              + "; ".join(f"{k} {len(v)} · {L.f(np.mean(v))}" for k, v in sorted(kinds.items(), key=lambda kv: -len(kv[1])))
              + f". Worst 5: {', '.join(L.f(v) for v in loss[:5])} %; below −2,5 %: {sum(1 for v in loss if v < -2.5)}, below −5 %: {sum(1 for v in loss if v < -5)}; "
              f"base stops of the same trades: {L.f(np.mean([bb['pnl'] / 25 for bb, _ in pairs]) if pairs else 0)} % avg; "
              f"still stopped at 10 %: {sum(1 for _, cc in pairs if cc['cl'] == 'stop')}. Unmatched cell trades (knock-on): "
              f"{len(per(rows[c10], p)) - len(match(base_all, per(rows[c10], p)))}.")
            J[key]["s10"] = dict(matched=len(pairs), nst=nst, kinds={k: [len(v), float(np.mean(v))] for k, v in kinds.items()}, worst=loss[:5])
            print(key, "done", flush=True)
    # ---- reading rule (PS-1333 item 8): free exchange / real lever ----
    o("\n## Reading rule (PS-1333 item 8; both periods, both bases)\n")
    o("| cell | Δ gross per matched setup vs base, z (s ≠ 2,5 and ≠ 10: in R; else bps) — K0N Aug–Dec 2025 · K0N 2026 · K5N Aug–Dec 2025 · K5N 2026 | ≥ 2 SE above base everywhere | ≥ 2 SE below everywhere |")
    o("|---|---|---|---|")
    above, below = [], []
    for s in SS:
        for m in MS:
            if s == "2.5" and m == "1":
                continue
            zs = []
            for b in BASES:
                c = name(b, s, m)
                for p in PER:
                    pr = J[f"{BASES[b][0]} {p}"]["cells"][c]["paired"]
                    if pr is None:
                        zs.append(float("nan"))
                        continue
                    zs.append(pr["z_R"] if (s not in ("2.5", "10") and "z_R" in pr) else pr["z_bps"])
            up = all(z >= 2 for z in zs)
            dn = all(z <= -2 for z in zs)
            if up:
                above.append(f"s {s} m {m}")
            if dn:
                below.append(f"s {s} m {m}")
            o(f"| s {s} m {m} | " + " · ".join(L.f(z, 1) for z in zs) + f" | {'yes' if up else ''} | {'yes' if dn else ''} |")
    o(f"\nAbove the base by ≥ 2 SE in all 4 line-periods: {', '.join(above) or 'none'} (of 34 non-base cells per base). Below: {', '.join(below) or 'none'}.")
    json.dump(J, open(out_js, "w", encoding="utf-8"), indent=1, default=float)
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
