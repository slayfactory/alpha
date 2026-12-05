#!/usr/bin/env python3
"""TK-894 step 0: the K5N (engine c5n) trade list with absolute ms, money = engine net x 5, window, half.
  python3 tk894_trades.py /data/tk886/gate > /data/tk894/out/c5n-trades.csv      (stdlib only, srv)
Loader rule = tk886 gate.py / tk863 cells_report.py: entry day <= 2026-12-04; hist windows own entry days lo..hi (T.WIN); fwd owns 25.11.. (drop 'forced' after 03.12).
Halves: A1 = entry days 01.01-30.06, A2 = 01.07-24.11, F = 25.11-04.12.
"""
import csv, datetime as dt, sys

WIN = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24")]
FWD = ("fwd", "2026-11-05", "2026-11-25", "2026-12-04")
DROP_AFTER = "2026-12-03"
SCALE = 5.0


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def main(root, cell="c5n"):
    w = csv.writer(sys.stdout)
    w.writerow("win half sym day sig_ms entry_ms exit_ms kind takes pnl".split())
    n = 0
    for name, t0, lo, hi in WIN + [FWD]:
        path = f"{root}/{'fwd' if name == 'fwd' else 'hist/' + name}/{cell}/short-trades.csv"
        for r in csv.DictReader(open(path, newline="")):
            ent = ms(t0) + int(r["entry_ms"])
            d = day(ent)
            if not (lo <= d <= hi):
                continue
            if name == "fwd" and d > DROP_AFTER and r["kind"] == "forced":
                continue
            half = "A1" if d <= "2026-06-30" else "A2" if d <= "2026-11-24" else "F"
            w.writerow([name, half, r["sym"], d, ms(t0) + int(r["sig_ms"]), ent, ms(t0) + int(r["exit_ms"]), r["kind"], r["takes"], f"{float(r['net']) * SCALE:.6f}"])
            n += 1
    print(f"# n={n}", file=sys.stderr)


if __name__ == "__main__":
    main(sys.argv[1], *(sys.argv[2:3]))
