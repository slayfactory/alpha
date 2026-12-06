#!/usr/bin/env python3
"""TK-914: short trade lists for the card — per idea (main cell), base, year: the 5 biggest saved stops and the 5 biggest cut winners
(far: the 5 biggest far-take hits and the 5 biggest new stops).   python3 lists.py <rows.csv>"""
import csv
import sys

MAIN = {"timer": "u10", "h3": "h3", "far": "h10"}


def tl(rs):
    return "; ".join(f"{r['sym'][:-4]} {r['day'][2:]} {float(r['pnl']):+.0f} → {float(r['cpnl']):+.0f} ({r['kind']} → {r['ckind']}, МПП {float(r['mpp']):.1f} / МПУ {float(r['mpu']):.1f} %, {r['grp']}, {r['hour']})" for r in rs)


def main(p):
    R = list(csv.DictReader(open(p)))
    for idea, cell in MAIN.items():
        for b in ("K0N", "K5N"):
            for y in ("2025", "2026"):
                rs = [r for r in R if r["idea"] == idea and r["cell"] == cell and r["base"] == b and r["year"] == y and abs(float(r["d"])) > 0.005]
                if idea == "far":
                    a = sorted((r for r in rs if r["ckind"] == "takes" and r["kind"] != "takes"), key=lambda r: -float(r["d"]))
                    z = sorted((r for r in rs if r["ckind"] == "stop" and r["kind"] != "stop"), key=lambda r: float(r["d"]))
                    la, lz = "far take hits top 5", "new stops worst 5"
                else:
                    a = sorted((r for r in rs if r["cls"] == "stop"), key=lambda r: -float(r["d"]))
                    z = sorted((r for r in rs if r["cls"] == "win"), key=lambda r: float(r["d"]))
                    la, lz = "saved stops top 5", "cut winners worst 5"
                print(f"- {idea} · {cell} · {b} {y} — {la}: {tl(a[:5])}\n- {idea} · {cell} · {b} {y} — {lz}: {tl(z[:5])}")


if __name__ == "__main__":
    main(sys.argv[1])
