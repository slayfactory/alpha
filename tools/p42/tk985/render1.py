"""TK-985 Part 1 markdown (PS-1332 §1 as amended by PS-1333 / PS-1335; critic round 6 items 1–3).

  PYTHONUTF8=1 python tools/p42/tk985/render1.py data/tk985/part1.json data/tk985/part2.json data/tk985/part1.md      (re-render, no re-draw)
"""
import collections
import csv
import json
import sys

sys.path.insert(0, "tools/p42/tk985")
import lib as L  # noqa: E402

DEP = 2500.0

METR = [("neg", "months < 0"), ("ge3", "months ≥ 3 %"), ("ss", "max stops in a row"), ("mm", "max minuses in a row"), ("gap", "max days to a new high"),
        ("dd", "max DD %"), ("sd_mo", "sd of month %")]


def lvl(v, e, a):
    now = e["base"]
    if a is None:
        return "not reachable in grid"
    if v in ("wins n", "stops n", "small n"):
        return f"{L.u(a * 100, 0)} % of that class ({L.u(a * now, 1)} a month)"
    if v == "win rate":
        return f"{L.u(a * 100, 0)} % of losses → wins"
    if v == "lot-2 fill share":
        return f"{L.u(a * 100, 0)} % of half-size trades → full"
    if v in ("size", "N same mix"):
        i = min(range(len(e["grid"])), key=lambda j: abs(e["grid"][j] - a))
        m_ = e["ms"][i]
        lev = f" (leverage {L.u(1 + a, 2)}×; worst month {L.f(m_['worst_mo'])} %, max DD {L.u(m_['dd'], 1)} %)" if v == "size" else ""
        return f"{L.f(a * 100, 0)} %{lev}"
    return f"{L.f(a * 100, 0)} %"


def lever_shift(v, s):
    """measured shift of one vessel by a stored lever-year (part2 row), in the unit of the 1c price; None = not applicable."""
    nm = len(s["mo_b"]) if s.get("mo_b") else None
    if not nm:
        return None
    n0 = s["n0"]
    cnt = {c: s["p"][c] * n0 for c in ("w", "st", "sm")}
    tot = {c: cnt[c] * s["avg"][c] for c in cnt}
    if v == "wins n":
        return s["d"]["w"] / nm
    if v == "stops n":
        return -s["d"]["st"] / nm
    if v == "small n":
        return -s["d"]["sm"] / nm
    if v in ("avg win", "avg stop", "avg small"):
        c = {"avg win": "w", "avg stop": "st", "avg small": "sm"}[v]
        n1 = cnt[c] + s["d"][c]
        if n1 <= 0 or not cnt[c] or not tot[c]:
            return None
        new = (tot[c] + s["du"][c] + (s["sz"] if c == "w" else 0.0)) / n1
        old = tot[c] / cnt[c]
        return 100 * (new / old - 1) if c == "w" else 100 * (1 - new / old)
    if v == "N same mix":
        return 100 * s["dn"] / n0
    if v == "win rate":
        return 100 * ((cnt["w"] + s["d"]["w"]) / s["n1"] - s["p"]["w"]) if s["n1"] else None
    if v == "size":
        return 100 * s["sz"] / abs(tot["w"]) if s.get("sz") and tot["w"] else None
    return None


def map_cells(path="kb/task/TK-974/map.md"):
    """TK-974 feature-map cell (ИП / ЛП / ИО / ЛО / не проверено) of each hypothesis row (its decisive line)."""
    out = {}
    for ln in open(path, encoding="utf-8"):
        c = [x.strip() for x in ln.split("|")]
        if len(c) > 4 and c[1].startswith("H-") and " " not in c[1]:
            out.setdefault(c[1], c[3])
    return out


def paid_map(R, rows):
    """critic round 6 item 2: per line-year and vessel, the stored lever-years (same year, any base) whose measured shift of that vessel reaches the +1 pp price;
    beside each, its own measured month change (pp at L1 = Δ $ ÷ 2 500 ÷ months)."""
    out = {}
    mc = map_cells()
    for k, r in R.items():
        y = k[-4:]
        for v, e in r["ex"].items():
            if e["i"] is None or v == "lot-2 fill share":
                out[(k, v)] = "none (no stored lever changes the lot-2 fill)" if v == "lot-2 fill share" else "—"
                continue
            hits, best = [], None
            for it in rows:
                s = it["y"].get(y)
                if not s or s.get("old") or abs(s["dn"]) > 0.5 * s["n0"]:
                    continue  # |ΔN| > 50 % of the base = a different line, not a lever on it (H-222 one bounce ×24 trades, H-256 hourly pivots −83 %)
                sh = lever_shift(v, s)
                if sh is None:
                    continue
                pp = s["usd"] / DEP / len(s["mo_b"]) * 100
                tag = f"{it['id']} [{mc.get(it['id'], '—')} · sel {it['sel']}]{'' if it['sel'] in ('in-sample', y) else ' (oos)'}"
                if best is None or sh > best[0]:
                    best = (sh, tag, pp)
                if sh >= e["i"]:
                    hits.append((pp, tag, sh))
            if hits:
                hits.sort(reverse=True)
                ids = collections.OrderedDict()
                for pp, tag, sh in hits:
                    ids.setdefault(tag, (pp, sh))
                top = list(ids.items())[:3]
                out[(k, v)] = (f"{len(hits)} lever-years reach it; best month: " + "; ".join(f"{t} {L.f(sh, 1)} → month {L.f(pp, 2)} pp" for t, (pp, sh) in top)
                               + f"; at month ≥ +1 pp: {sum(1 for pp, _, _ in hits if pp >= 1)}")
            else:
                out[(k, v)] = f"none (best {best[1]} {L.f(best[0], 1)} vs price {L.u(e['i'], 2)})" if best else "none"
    return out


def lot2_notes(root="data/tk985"):
    """critic round 6 item 3: the lot-2 order-log outcome of every kept trade by class (dump2.py)."""
    res = {}
    for name, cell in L.LINES:
        rows = list(csv.DictReader(open(f"{root}/rows-{cell}.csv", encoding="utf-8")))
        l2 = {(r["sym"], r["ent"]): r for r in csv.DictReader(open(f"{root}/lot2-{cell}.csv", encoding="utf-8"))}
        for y in L.YEARS:
            c = collections.Counter()
            usd = collections.defaultdict(float)
            for r in rows:
                if r["fc"] != "1" or not r["day"].startswith(y):
                    continue
                q = l2[(r["sym"], r["ent"])]
                key = f"{q['l2ev']}: {q['l2note']}"
                c[(key, r["cl"])] += 1
                usd[(key, r["cl"])] += float(r["pnl"])
            res[f"{name} {y}"] = (c, usd)
    return res


def render(R, out_md, draws=2000, rows2=None):
    W = []
    o = W.append
    pm = paid_map(R, rows2) if rows2 else None
    try:
        lot2 = lot2_notes()
    except FileNotFoundError:
        lot2 = None
    o("### 1a. Primitives and identities (one position = deposit, first-come, L1; % of deposit)\n")
    o("| line · year | N / month | wins share · avg % | small share · avg % | stops share · avg % | per-trade μ % · σ % | month % simple = N·μ · compounded (obs) | R:R | WR · break-even WR · edge pp | expectancy R | Sharpe model / measured | identity max err |")
    o("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for k, r in R.items():
        P = r["prim"]
        o(f"| {k} | {L.u(P['N'])} | {L.u(100 * P['p_w'])} · +{L.u(P['m_w'], 2)} | {L.u(100 * P['p_sm'])} · −{L.u(P['m_sm'], 2)} | {L.u(100 * P['p_st'])} · −{L.u(P['m_st'], 2)} | "
          f"{L.f(P['mu'], 3)} · {L.u(P['sigma'], 2)} | {L.f(P['simple_mo'])} · {L.f(P['comp_mo'])} | {L.u(P['rr'], 2)} | {L.u(100 * P['wr'])} · {L.u(100 * P['wr_be'])} · {L.f(100 * P['edge'], 1)} | "
          f"{L.f(P['exp_R'], 3)} | {L.u(P['sharpe_model'], 2)} / {L.u(P['sharpe_obs'], 2)} | {max(P['id_mu'], P['id_sigma'], P['id_month']):.0e} |")
    o("\n### 1a′. Closed-form predictions vs observed\n")
    o("| line · year | months < 0 model / obs | months ≥ 3 % model / obs | sd month % model / obs | max stops in a row model / obs | max minuses in a row model / obs |")
    o("|---|---|---|---|---|---|")
    for k, r in R.items():
        P, B = r["prim"], r["band"]
        o(f"| {k} | {L.u(P['p_neg_model'] * P['nmo'])} / {P['neg_obs']} | {L.u(P['p_ge3_model'] * P['nmo'])} / {P['ge3_obs']} | {L.u(P['sd_mo_model'], 2)} / {L.u(B['sd_mo']['obs'], 2)} | "
          f"{L.u(P['ss_model'])} / {int(B['ss']['obs'])} | {L.u(P['mm_model'])} / {int(B['mm']['obs'])} |")
    o(f"\n### 1b. Observed vs the independent-trades model M1 ({draws} permutations of returns over the observed trade times; [5 %; 95 %])\n")
    o("| line · year | " + " | ".join(n for _, n in METR) + " |")
    o("|---|" + "---|" * len(METR))
    for k, r in R.items():
        B = r["band"]
        cells = []
        for m, _ in METR:
            b = B[m]
            d = 0 if m in ("neg", "ge3", "ss", "mm", "gap") else 1
            mark = "" if b["side"] == "in" else (" **↑**" if b["side"] == "above" else " **↓**")
            cells.append(f"{L.u(b['obs'], d)} [{L.u(b['lo'], d)}; {L.u(b['hi'], d)}]{mark}")
        o(f"| {k} | " + " | ".join(cells) + " |")
    o("\nRule (PS-1333 item 1): dependence = outside the band on the same side in both years of a line.\n")
    for line in ("K0N + e", "K5N + e"):
        a, b = R[f"{line} 2025"]["band"], R[f"{line} 2026"]["band"]
        hits = [nm for m, nm in METR if a[m]["side"] != "in" and a[m]["side"] == b[m]["side"]]
        o(f"- {line}: " + (", ".join(hits) if hits else "none — consistent with independent trades"))
    o("\nDiagnostics: stops per day var ÷ mean (1 = no clustering), lag-1 autocorrelation of trade returns, between-month variance ÷ independent (1 = no regime).\n")
    o("| line · year | stops / day var ÷ mean | lag-1 autocorr | month regime F |")
    o("|---|---|---|---|")
    for k, r in R.items():
        D = r["diag"]
        o(f"| {k} | {L.u(D['stop_vm'], 2)} | {L.f(D['ac1'], 3)} | {L.u(D['regimeF'], 2)} |")
    fs = [R[k]["diag"]["regimeF"] for k in R]
    nsm = sum(1 for k in R if R[k]["band"]["sd_mo"]["obs"] < R[k]["prim"]["sd_mo_model"])
    o(f"\nMonths are smoother than independent trades in {nsm} / {len(R)} line-years (month regime F {L.u(min(fs), 2)}–{L.u(max(fs), 2)} < 1; observed sd of month % below the model, "
      "at the band's low edge in 2026). Not a «dependence» by the pre-set two-sided rule, but one-sided; the two lines share most trades, so this is ≈ 2 independent reads. "
      "Consequence: the model's P(month < 0) and days to a new high are conservative (real months were calmer).")
    o("\n### 1c′. Lot-2 fill (size on good trades now)\n")
    o("| line · year | full-size share % | WR full / half % | stops share full / half % | mean x full / half % of deposit | mean per deposit unit full / half % |")
    o("|---|---|---|---|---|---|")
    for k, r in R.items():
        P = r["prim"]
        o(f"| {k} | {L.u(100 * P['full_share'])} | {L.u(100 * P['wr_full'])} / {L.u(100 * P['wr_half'])} | {L.u(100 * P['st_full'], 1)} / {L.u(100 * P['st_half'], 1)} | "
          f"{L.f(P['full_mu'], 3)} / {L.f(P['half_mu'], 3)} | {L.f(P['full_mu_unit'], 3)} / {L.f(P['half_mu_unit'], 3)} |")
    o("\n**Lot-2 fill is path information — mechanical, not a lever.** Lot 1 enters e before the level; lot 2 (`lot2_decision`, src/breakout/tick/entry.rs:253) enters only when "
      "the price moves on toward the level to within d (in our favour), and its order is cancelled when lot 1 exits first. A trade that turns against us before reaching d "
      "never gets lot 2 — so «half-size trades carry the stops» holds by construction. The order-log outcome of lot 2 per class (counts · $):\n")
    if lot2:
        o("| line · year | lot-2 outcome (order-log note) | stops n · $ | small n · $ | wins n · $ |")
        o("|---|---|---|---|---|")
        for k in R:
            c, usd = lot2[k]
            for key in sorted({kk for kk, _ in c}):
                o(f"| {k} | {key} | " + " | ".join(f"{c[(key, cl)]} · {L.f(usd[(key, cl)], 0)}" for cl in ("stop", "small", "win")) + " |")
        o("\nEvery stop of a half-size trade is «lot 1 closed first» (the stop itself cancels the lot-2 order); the cancels «price reached the level before the e2 distance» "
          "and «rejected: no tape or beyond the level» (the price ran through the level within the latency) carry **0 stops** and are mostly wins. "
          "So the lot-2 cancel is not an early warning of a stop — the warning, if any, sits in the state «lot 1 open, lot 2 still pending» before the stop. "
          "The only real knob here is the lot-2 rule (d) or a stop that depends on that state; both need engine cells.")
    o("\n### 1c. Exchange rates — the price the arithmetic asks, not a lever (one vessel alone; model = M1 on the altered pool, 1 000 draws a point)\n")
    o("«Paid by a measured lever?» = stored lever-years of Part 2 (same year, any base line; `(oos)` = read on the year it was not chosen on) whose measured shift "
      "of that vessel reaches the +1 pp price, with each one's own measured month change at L1 (all in-sample unless `(oos)`); [TK-974 map cell · selection year]; «none (best …)» = the largest measured shift; "
      "item-years with |ΔN| > 50 % of their base are excluded (a different line, not a lever). Conversion levers (far take H-232) change the class mix, so their «avg win» / «avg stop» shifts "
      "are mix effects (H-232: wins −30 %, stops ×6–7, each win bigger). "
      "The levers sit on their own bases (K0, K0N, K5N …), so the shift is a rate, not a count on this line.\n")
    for k, r in R.items():
        bm = r["base_m"]
        o(f"\n**{k}** — model base: P(month < 0) {L.u(100 * r['neg0'])} %, mean max days to a new high {L.u(r['gap0'], 0)}, compounded mean month {L.f(bm['mean_mo'])} %, "
          f"worst month {L.f(bm['worst_mo'])} %, max DD {L.u(bm['dd'], 1)} %\n")
        o("| vessel | now | +1 pp / month: simple price (compounded mean month at it) | every month ≥ 0 (P < 4 %) | days to a new high ÷ 2 | paid by a measured lever? |")
        o("|---|---|---|---|---|---|")
        for v, e in r["ex"].items():
            pi = "—" if e["i"] is None else f"{L.u(e['i'], 2)} {e['unit']}"
            if v == "size" and e["i"] is not None:
                pi += f" (leverage {L.u(1 + e['i'] / 100, 2)}×)"
            if e.get("at_i"):
                pi += f" ({L.f(e['at_i']['mean_mo'])} %)"
            if v == "lot-2 fill share":
                P = r["prim"]
                nhalf = P["N"] * (1 - P["full_share"])
                if e["i"] is None:
                    pi = f"— not reachable: half-size trades lose on average ({L.f(P['half_mu'], 3)} % each), full size lowers the month"
                elif e["i"] > nhalf:
                    pi = f"not reachable: needs {L.u(e['i'], 1)} half-size trades a month → full, only {L.u(nhalf, 1)} a month exist"
            paid = pm.get((k, v), "") if pm else ""
            o(f"| {v} | {L.u(e['base'], 2)} | {pi} | {lvl(v, e, e['ii'])} | {lvl(v, e, e['iii'])} | {paid} |")
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    R_ = json.load(open(sys.argv[1], encoding="utf-8"))
    rows_ = json.load(open(sys.argv[2], encoding="utf-8"))
    render(R_, sys.argv[3], rows2=rows_)
