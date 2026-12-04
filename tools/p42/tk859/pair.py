#!/usr/bin/env python3
"""TK-859 (srv): per-L table of base 4 % vs flat 3 % (+ flat 2 / 2,5 %), CROSS and ISOLATED, Binance brackets.

  python3 pair.py [feas|all] -> /data/p42-tk859/pair-<tag>.md
"""
import json
import sys

OUT = "/data/p42-tk859"
LINES = ["base4", "flat3", "flat2.5", "flat2"]


def main():
    tag = sys.argv[1] if len(sys.argv) > 1 else "feas"
    D = json.load(open(f"{OUT}/lev-{tag}.json"))
    idx = {(r["per"], r["line"], r["mm"], r["mode"], r["L"]): r for r in D["runs"]}
    md = []
    for per in ("ALL", "B"):
        md += [f"## {per} — sizing {tag}, Binance brackets", "",
               "| L | " + " | ".join(f"{v} cross: min eq % / max dd % / worst trade % / worst 3 % / final $" for v in LINES[:2]) +
               " | " + " | ".join(f"{v} iso: n liq / margin lost $ / final $" for v in LINES[:2]) + " | flat 2,5 % / flat 2 % cross final $ |",
               "|---|---|---|---|---|---|"]
        for L in range(1, 51):
            cells = []
            for v in LINES[:2]:
                r = idx.get((per, v, "br", "cross", L))
                if r is None:
                    cells.append("—")
                elif r["dead"]:
                    d = r["dead"]
                    cells.append(f"**DEAD** {d['sym']} {d['date']} ({d.get('move', 0):+.2f} % against)")
                else:
                    cells.append(f"{r['min_eq_pct']:.0f} / {-r['max_dd_pct']:.1f} / {r['worst_pct']:+.1f} / {r['w3_pct']:+.1f} / {r['final']:.0f}")
            for v in LINES[:2]:
                r = idx.get((per, v, "br", "iso", L))
                cells.append("—" if r is None else f"{r['iso_n']} / {r['iso_lost']:.0f} / " + ("dead" if r["dead"] else f"{r['final']:.0f}"))
            f2 = []
            for v in LINES[2:]:
                r = idx.get((per, v, "br", "cross", L))
                f2.append("—" if r is None else ("dead" if r["dead"] else f"{r['final']:.0f}"))
            md.append(f"| {L} | " + " | ".join(cells) + " | " + " / ".join(f2) + " |")
        md.append("")
    open(f"{OUT}/pair-{tag}.md", "w").write("\n".join(md) + "\n")
    print("\n".join(md))


if __name__ == "__main__":
    main()
