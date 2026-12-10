"""TK-985 amendment 7 (b) — feasibility map, stored-lever points (PS-1343 + critic item 9 / 10 of PS-1344).

  PYTHONUTF8=1 python tools/p42/tk985/feas.py data/tk985/part2.json data/tk985/maplist.json kb/task/TK-985/data/feas-stored.md [part3.json]

Each point = a lever-year of part2.json (stored engine pair, own base, position = deposit = 2 500 $, L1): own N a month, WR, avg loss L, R:R;
required WR for month T = (T ÷ (N · L) + 1) ÷ (R + 1) with the point's own N, L, R (critic item 9); gap = WR − required WR.
Month % simple = Σ $ ÷ 2 500 ÷ months; compounded beside = geometric mean of the monthly (1 + $ ÷ 2 500).
Optional part3.json (same fields per cell-period) adds the Part 3 / arm-2 cells.
"""
import json
import math
import sys

sys.path.insert(0, "tools/p42/tk985")
import lib as L  # noqa: E402

DEP = 2500.0
TS = (3.0, 5.0, 7.0)


def point(n, usd, months, mo_usd):
    """n / usd: dicts per class w / st / sm (counts, $). Returns the point fields or None."""
    N = sum(n.values()) / months
    nl = n["st"] + n["sm"]
    if nl <= 0 or n["w"] <= 0:
        return None
    aw = usd["w"] / n["w"] / DEP * 100
    Ll = -(usd["st"] + usd["sm"]) / nl / DEP * 100
    if Ll <= 0:
        return None
    R = aw / Ll
    WR = n["w"] / sum(n.values())
    mo = sum(usd.values()) / DEP * 100 / months
    comp = (math.prod(1 + m / DEP for m in mo_usd) ** (1 / len(mo_usd)) - 1) * 100 if mo_usd else float("nan")
    req = {T: (T / (N * Ll) + 1) / (R + 1) for T in TS}
    return dict(N=N, WR=WR, L=Ll, aw=aw, R=R, month=mo, comp=comp, req=req, gap={T: WR - req[T] for T in TS}, stops=n["st"] / months, small=n["sm"] / months)


def lever_points(p2, cells):
    out = []
    for it in p2:
        if it.get("old"):
            continue
        for y, s in it["y"].items():
            if "mo_v" not in s:
                continue
            months = len(s["mo_v"])
            n0 = s["n0"]
            nb = {c: s["p"][c] * n0 for c in ("w", "st", "sm")}
            ub = {c: s["avg"][c] * nb[c] for c in nb}
            n1 = {c: round(nb[c] + s["d"][c]) for c in nb}
            u1 = {c: ub[c] + s["du"][c] for c in nb}
            pt = point(n1, u1, months, s["mo_v"])
            pb = point({c: round(nb[c]) for c in nb}, ub, months, s["mo_b"])
            if pt is None or pb is None:
                continue
            out.append(dict(id=it["id"], label=it["label"], y=y, months=months, sel=it["sel"], cell=cells.get(it["id"], "—"), decisive=it["decisive"], pt=pt, base=pb))
    return out


def part3_points(J, o):
    """Part 3 grid + s1 cells (amendment 6 periods, first-come L1, position = deposit): own N, L, R → required WR (item 9); risk-unit month beside (item 10)."""
    keys = list(J)
    o("\n### Feasibility — Part 3 surface and A2 s1 cells (82 tried; amendment 6 periods; first-come, L1, position = deposit)\n")
    o("Per line-period: WR % · R:R · month % simple (compounded) · gap to the 5 % curve in pp at the cell's own N, avg loss, R:R; risk-unit month % (size × 2,5 ÷ s, cap 2×) in [ ] — not on the same axes. "
      "Gap to 3 % / 7 % in part3.json. Best of 82 is not a setup.\n")
    o("| cell | " + " | ".join(keys) + " |")
    o("|---|" + "---|" * len(keys))
    def gen(c):
        return c[3:] if c.startswith(("cn_", "k5_")) else "s3p0_m1" if c == "k5n_e25_s30" else None
    G = {k: {gen(c): v for c, v in J[k]["cells"].items() if gen(c)} for k in keys}
    cells = sorted(set.intersection(*[set(G[k]) for k in keys]), key=lambda g: (not g.startswith("s1_"), g))
    base = {k: J[k]["base"]["o"] for k in keys}
    for c in [None] + cells:
        row = []
        for k in keys:
            x = base[k] if c is None else G[k][c]["o"]
            req5 = x["req"].get("5.0", x["req"].get(5.0)) if x.get("req") else None
            ru = "" if c is None or "ru" not in G[k][c] else f" [{L.f(G[k][c]['ru'])}]"
            g = L.f(x["wr"] - req5, 1) if req5 is not None else "—"
            row.append(f"{L.u(x['wr'], 1)} · {L.u(x['rr'], 2)} · {L.f(x['month'])} ({L.f(x['comp'])}){ru} · {g}")
        o(f"| {'base' if c is None else c} | " + " | ".join(row) + " |")
    n = {k: sum(1 for c in cells if (G[k][c]["o"]["wr"] - G[k][c]["o"]["req"]["5.0"]) >= 0) for k in keys}
    o("\nCells above the 5 % curve (own N, L, R): " + "; ".join(f"{k} {v} of {len(cells)}" for k, v in n.items())
      + f"; in all 4: {', '.join(c for c in cells if all(G[k][c]['o']['wr'] - G[k][c]['o']['req']['5.0'] >= 0 for k in keys)) or 'none'}.")


def main():
    p2 = json.load(open(sys.argv[1], encoding="utf-8"))
    mp = json.load(open(sys.argv[2], encoding="utf-8"))
    cells = {r["hyp"]: r["cell"] for r in mp["rows"] if r.get("main")}
    pts, seen = [], set()
    for r in lever_points(p2, cells):
        k = (r["id"], r["label"], r["y"], round(r["pt"]["month"], 6))
        if k not in seen:
            seen.add(k)
            pts.append(r)
    W = []
    o = W.append
    o("### Feasibility — stored lever points (amendment 7 (b); position = deposit, L1; own base, own N / L / R; periods as stored)\n")
    o("Required WR for month T at the point's own N, avg loss and R:R (critic item 9); gap = measured WR − required (pp; + = above the curve). "
      "Month % simple, compounded beside. Today's curves are orientation only. Stored pairs book every trade at 2 500 $ (overlapping positions not removed — not first-come L1); a point with N > 1,5 × its base N is overlap leverage, flagged «×N» and left out of the counts. Selection: «in-sample» = chosen on the same data; «2025» / «2026» = picked on that year.\n")
    o("| item · year (months) | map cell · selection | N a month (× base) | stops / small a month | WR % | R:R | month % (base) | compounded | gap to 3 % | gap to 5 % | gap to 7 % |")
    o("|---|---|---|---|---|---|---|---|---|---|---|")
    pts.sort(key=lambda r: (r["y"], -r["pt"]["gap"][5.0]))
    for r in pts:
        p, b = r["pt"], r["base"]
        o(f"| {r['id']} {r['label'][:60]} · {r['y']} ({r['months']}) | {r['cell']} · {r['sel']} | {L.u(p['N'], 1)} ({'«×' + L.u(p['N'] / b['N'], 1) + '»' if p['N'] > 1.5 * b['N'] else '×' + L.u(p['N'] / b['N'], 2)}) | {L.u(p['stops'], 2)} / {L.u(p['small'], 1)} | "
          f"{L.u(100 * p['WR'], 1)} | {L.u(p['R'], 2)} | {L.f(p['month'])} ({L.f(b['month'])}) | {L.f(p['comp'])} | "
          + " | ".join(L.f(100 * p["gap"][T], 1) for T in TS) + " |")
    ok = [r for r in pts if r["pt"]["N"] <= 1.5 * r["base"]["N"]]
    n5 = {y: sum(1 for r in ok if r["y"] == y and r["pt"]["gap"][5.0] >= 0) for y in ("2025", "2026")}
    nn = {y: sum(1 for r in ok if r["y"] == y) for y in ("2025", "2026")}
    o(f"\nAbove the 5 % curve: 2025 {n5['2025']} of {nn['2025']} lever-years, 2026 {n5['2026']} of {nn['2026']} (each on its own base; none chosen on this read).")
    if len(sys.argv) > 4:
        part3_points(json.load(open(sys.argv[4], encoding="utf-8")), o)
    json.dump(pts, open(sys.argv[3].replace(".md", ".json"), "w", encoding="utf-8"), indent=1, default=float)
    open(sys.argv[3], "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
