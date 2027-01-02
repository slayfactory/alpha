"""Glue: TK-1125 new-day chain, the owner's table of one new day out of `versions.sh`'s files: versions 1 - 4 under the launch
brake, four grids / 4; it prints what those rows hold, nothing is computed.
usage: python3 -I table_day.py <rows/out> <last new day, D.MM>"""
import sys


def cell(x):
    rr = float(x[8])
    rr = "—" if rr > 1000 or (float(x[7]) == 0 and rr == 0) else f"{rr:.2f}"
    usd = f"{float(x[5]):,.0f}".replace(",", " ")
    return f"{float(x[7]):.2f} / {rr} / {usd} / {float(x[9]):.0f}"


def main(out, last):
    got = {}
    for b in (1, 2, 3, 4):
        with open(f"{out}/v{b}-year.tsv", encoding="utf-8") as f:
            for x in (ln.rstrip("\n").split("\t") for ln in f):
                if x[2] == "brake" and x[4] == "4g":
                    got[(b, x[1], x[3])] = cell(x)
    periods = [(f"1.02 - {last}", f"1.02-{last}"), (f"{last} alone", last)]
    print("Cells: largest fall % of 500 $ / risk-reward / $ / lots.\n")
    print("| period, side | v1 | v2 | v3 | v4 |\n|---|---|---|---|---|")
    for label, key in periods:
        for side in ("all", "long", "short"):
            print(f"| {label}, {side} | " + " | ".join(got[(b, key, side)] for b in (1, 2, 3, 4)) + " |")


if __name__ == "__main__":
    main(*sys.argv[1:])
