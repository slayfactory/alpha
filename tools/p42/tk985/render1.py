"""TK-985 Part 1 markdown (PS-1332 §1 as amended by PS-1333 / PS-1335)."""
import lib as L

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


def render(R, out_md, draws=2000):
    W = []
    o = W.append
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
    o("\n### 1c′. Lot-2 fill (size on good trades now)\n")
    o("| line · year | full-size share % | WR full / half % | stops share full / half % | mean x full / half % of deposit | mean per deposit unit full / half % |")
    o("|---|---|---|---|---|---|")
    for k, r in R.items():
        P = r["prim"]
        o(f"| {k} | {L.u(100 * P['full_share'])} | {L.u(100 * P['wr_full'])} / {L.u(100 * P['wr_half'])} | {L.u(100 * P['st_full'], 1)} / {L.u(100 * P['st_half'], 1)} | "
          f"{L.f(P['full_mu'], 3)} / {L.f(P['half_mu'], 3)} | {L.f(P['full_mu_unit'], 3)} / {L.f(P['half_mu_unit'], 3)} |")
    o("\n### 1c. Exchange rates — the price the arithmetic asks, not a lever (one vessel alone; model = M1 on the altered pool, 1 000 draws a point)\n")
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
            o(f"| {v} | {L.u(e['base'], 2)} | {pi} | {lvl(v, e, e['ii'])} | {lvl(v, e, e['iii'])} | |")
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")
