#!/usr/bin/env python3
"""TK-859 (srv): ranking tables from lev-all.json (prereg PS-1155 / PS-1156).

  python3 rep.py [all|feas] -> /data/p42-tk859/rank-<tag>.md, rank-<tag>.json
"""
import json
import sys

OUT = "/data/p42-tk859"
OWNER = {"flat2": "flat 2 % (owner)", "flat2.5": "flat 2,5 % (owner)", "flat3": "flat 3 %", "base4": "base 4 %"}


def fmt(x, d=1):
    return "—" if x is None else f"{x:+.{d}f}"


def main():
    tag = sys.argv[1] if len(sys.argv) > 1 else "all"
    D = json.load(open(f"{OUT}/lev-{tag}.json"))
    runs = D["runs"]
    idx = {}
    for r in runs:
        idx[(r["per"], r["line"], r["mm"], r["mode"], r["L"])] = r
    out, md = {}, []
    for per in ("ALL", "B"):
        rows = []
        for v in D["variants"]:
            def first(mode, mm, cond):
                ls = sorted(L for (p, ln, m, mo, L) in idx if p == per and ln == v and m == mm and mo == mode)
                for L in ls:
                    if cond(idx[(per, v, mm, mode, L)]):
                        return L
                return None
            fc = first("cross", "br", lambda r: r["dead"])
            fi = first("iso", "br", lambda r: r["iso_n"] > 0)
            fc1 = first("cross", "c1", lambda r: r["dead"])
            fc25 = first("cross", "c25", lambda r: r["dead"])
            kill = idx[(per, v, "br", "cross", fc)]["dead"] if fc else None
            r3 = idx.get((per, v, "br", "cross", 3))
            la = (fc - 1) if fc else 50
            rl = idx.get((per, v, "br", "cross", la)) if la >= 1 else None
            ri = idx[(per, v, "br", "iso", fi)] if fi else None
            rows.append(dict(v=v, fc=fc, fi=fi, fc1=fc1, fc25=fc25, kill=kill, la=la,
                             dd3=r3["max_dd_pct"] if r3 and not r3["dead"] else None, w3=r3["worst_pct"] if r3 and not r3["dead"] else None,
                             s3=r3["w3_pct"] if r3 and not r3["dead"] else None, fin3=r3["final"] if r3 else None,
                             ddl=rl["max_dd_pct"] if rl else None, wl=rl["worst_pct"] if rl else None, sl=rl["w3_pct"] if rl else None,
                             iso_kill=(ri["iso_n"], ri["iso_lost"], (f"{ri['iso_first']['sym']} {ri['iso_first']['date']} {ri['iso_first']['move']:+.1f} %" if ri.get("iso_first") else "")) if ri else None, n=r3["n"] if r3 else None,
                             over=rl["n_over_maxlev"] if rl else None))
        rows.sort(key=lambda r: (-(r["fc"] or 99), r["ddl"] if r["ddl"] is not None else 1e9))
        out[per] = rows
        md += [f"## {per} ({'01.01–02.12' if per == 'ALL' else '25.09–24.11'}), Binance brackets, CROSS rank", "",
               "| # | variant | first liq L cross | first liq L isolated (n / margin lost $ at that L) | killing trade (cross) | sens. MMR 1 % / 2,5 % | "
               "L = 3: max dd % / worst trade % / worst 3 losses % / final $ | last alive L: max dd % / worst trade % / worst 3 % | trades n | L above coin max lev at last alive L |",
               "|---|---|---|---|---|---|---|---|---|---|"]
        for k, r in enumerate(rows, 1):
            kl = (f"{r['kill']['sym']} {r['kill']['date']} (trade {r['kill']['i']}, {r['kill'].get('move', 0):+.2f} % against, "
                  f"lev {r['kill'].get('lev', '?')}, open {r['kill'].get('open', '?')})") if r["kill"] else "alive to 50"
            ik = (f"{r['fi']} ({r['iso_kill'][0]} / {r['iso_kill'][1]:.0f}; {r['iso_kill'][2]})") if r["fi"] else "none to 50"
            md.append(f"| {k} | {OWNER.get(r['v'], r['v'])} | {r['fc'] or '> 50'} | {ik} | {kl} | {r['fc1'] or '> 50'} / {r['fc25'] or '> 50'} | "
                      f"{fmt(r['dd3'] and -r['dd3'])} / {fmt(r['w3'])} / {fmt(r['s3'])} / {r['fin3'] and round(r['fin3'])} | L {r['la']}: "
                      f"{fmt(r['ddl'] and -r['ddl'])} / {fmt(r['wl'])} / {fmt(r['sl'])} | {r['n']} | {r['over']} |")
        md.append("")
    json.dump(out, open(f"{OUT}/rank-{tag}.json", "w"), indent=1, default=float)
    open(f"{OUT}/rank-{tag}.md", "w").write("\n".join(md) + "\n")
    print("\n".join(md))


if __name__ == "__main__":
    main()
