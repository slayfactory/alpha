#!/usr/bin/env python3
"""TK-860 (srv): tables from liq.json (prereg PS-1158).

  python3 rep.py [-maxn] -> /data/p42-tk860/tables[-maxn].md, rank[-maxn].json
"""
import json

OUT = "/data/p42-tk860"
MAIN = [("flat2", "flat 2 %"), ("flat2.5", "flat 2,5 %"), ("flat3", "flat 3 %"), ("base4", "base 4 %")]


def f(x, d=1):
    return "—" if x is None else f"{x:.{d}f}".replace(".", ",")


def kill(d):
    return f"{d['sym'][:-4]} {d['date'][8:10]}.{d['date'][5:7]}, +{f(d['move'], 2)} % (liq dist {f(d['dist'], 2)} %, lev {d['lev']})"


def main():
    import sys
    tag = sys.argv[1] if len(sys.argv) > 1 else ""
    D = json.load(open(f"{OUT}/liq{tag}.json"))
    idx = {(r["per"], r["line"], r["L"]): r for r in D["runs"]}
    md = ["# TK-860 — sequential account (500 $, full reinvest), isolated, L = 1 … 50 — " + ("PS-1158 max-notional sizing (sensitivity)" if tag else "PS-1159 full-margin sizing (reading run)"), ""]
    for per in ("ALL", "B"):
        md += [f"## {per}: main lines", ""]
        for v, lab in MAIN:
            md += [f"### {lab}", "",
                   "| L | alive | killing trade (move against at kill) | lost $ (of equity) | liq dist median / min % | final $ | max dd % | worst trade % | worst 3 % | n cap | per-trade liquidated n (500 $) |",
                   "|---|---|---|---|---|---|---|---|---|---|---|"]
            for L in range(1, 51):
                r = idx[(per, v, L)]
                d = r["dead"]
                md.append(f"| {L} | {'dead' if d else 'yes'} | {kill(d) if d else ''} | "
                          f"{f(-d['net'], 0) + ' (' + f(-d['net'] / d['E'] * 100, 0) + ' %)' if d else ''} | {f(r['dist_med'], 2)} / {f(r['dist_min'], 2)} | "
                          f"{f(r['final'], 0)} | {'—' if d else f(r['max_dd_pct'])} | {f(r['worst_pct'])} | {f(r['w3_pct'])} | {r['n_cap']} | {r['solo']['n']} |")
            md.append("")
    rank = {}
    for per in ("ALL", "B"):
        rows = []
        for v in D["variants"]:
            fd = next((L for L in range(1, 51) if idx[(per, v, L)]["dead"]), None)
            la = (fd - 1) if fd else 50
            ra = idx[(per, v, la)] if la >= 1 else None
            rows.append({"v": v, "fd": fd, "kill": idx[(per, v, fd)]["dead"] if fd else None,
                         "solo_fd": idx[(per, v, fd)]["solo"]["n"] if fd else 0,
                         "solo": {L: idx[(per, v, L)]["solo"]["n"] for L in (10, 15, 20, 25)},
                         "first_solo": next((L for L in range(1, 51) if idx[(per, v, L)]["solo"]["n"]), None),
                         "dd_la": ra["max_dd_pct"] if ra else None, "la": la,
                         "fin3": idx[(per, v, 3)]["final"], "dd3": idx[(per, v, 3)]["max_dd_pct"]})
        rows.sort(key=lambda r: (-(r["fd"] or 51), r["solo_fd"], r["dd_la"] if r["dd_la"] is not None else 1e9))
        rank[per] = rows
        md += [f"## {per}: ranking of all {len(rows)} variants (first death L desc; tie → fewer per-trade liquidations at that L → smaller max dd at last alive L)", "",
               "| # | variant | first death L | killing trade | per-trade liq n at that L | last alive L: max dd % | first per-trade liq L | per-trade liq n L 10 / 15 / 20 / 25 | L 3: final $ / max dd % |",
               "|---|---|---|---|---|---|---|---|---|"]
        for j, r in enumerate(rows, 1):
            s = r["solo"]
            md.append(f"| {j} | {r['v']} | {r['fd'] or '> 50'} | {kill(r['kill']) if r['kill'] else ''} | {r['solo_fd'] if r['fd'] else ''} | "
                      f"{f(r['dd_la'])} (L {r['la']}) | {r['first_solo'] or '> 50'} | {s[10]} / {s[15]} / {s[20]} / {s[25]} | {f(r['fin3'], 0)} / {f(r['dd3'])} |")
        md.append("")
    open(f"{OUT}/tables{tag}.md", "w").write("\n".join(md) + "\n")
    json.dump(rank, open(f"{OUT}/rank{tag}.json", "w"), default=float)


if __name__ == "__main__":
    main()
