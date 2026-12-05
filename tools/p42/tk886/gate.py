#!/usr/bin/env python3
"""TK-886 step 1 gate (В-256): the engine night key vs the TK-884 derived trade set.
  python3 gate.py /data/tk886/gate                      (stdlib only)
Per window (10 hist + fwd): cn (engine, `fa=s0004 fo=hi fv=0.5 fu=1`) must equal c0 (base) minus the trades whose SIGNAL hour GMT+4 is 00..03 (TK-884 `night()`: (abs signal ms + 4 h) // 1 h mod 24 < 4);
c5n (engine `fa=h3n`) must equal c5 (engine live h3) minus the same night trades. Rows compared as full CSV lines (every column), then n and Σ net.
Prints n and Σ$ (net × 5) of the derived and the engine sets, per window and ALL; exit 1 on any difference. Forward: only trades with entry day <= 2026-12-04 (05.12 is an incomplete UTC day).
"""
import csv
import datetime as dt
import sys

HOUR = 3_600_000
DAY = 86_400_000
T0 = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01",
      "n1": "2026-10-25", "fwd": "2026-11-05"}
WIN = list(T0)
LAST = "2026-12-04"


def ms(day):
    return int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def load(path, w):
    rows = list(csv.DictReader(open(path, newline="")))
    out = []
    for r in rows:
        ent = ms(T0[w]) + int(r["entry_ms"])
        if dt.datetime.fromtimestamp(ent / 1000, dt.timezone.utc).strftime("%Y-%m-%d") > LAST:
            continue
        sig = ms(T0[w]) + int(r["sig_ms"])
        out.append((tuple(r.values()), float(r["net"]), int(((sig + 4 * HOUR) // HOUR) % 24 < 4)))
    return out


def main(root):
    bad = 0
    tot = {k: [0, 0.0] for k in ("c0", "cn_der", "cn", "c5", "c5n_der", "c5n")}
    for w in WIN:
        d = f"{root}/{'fwd' if w == 'fwd' else 'hist/' + w}"
        c0, cn, c5, c5n = (load(f"{d}/{c}/short-trades.csv", w) for c in ("c0", "cn", "c5", "c5n"))
        for ref, eng, nm in ((c0, cn, "cn"), (c5, c5n, "c5n")):
            der = [r for r in ref if not r[2]]
            a, b = sorted(r[0] for r in der), sorted(r[0] for r in eng)
            same = a == b
            sd, se = sum(r[1] for r in der) * 5, sum(r[1] for r in eng) * 5
            if not same or abs(sd - se) > 1e-6:
                bad += 1
                print(f"DIFF {w} {nm}: derived {len(der)} Σ {sd:.6f} vs engine {len(eng)} Σ {se:.6f}; only derived {len(set(a) - set(b))}, only engine {len(set(b) - set(a))}")
            tot[nm + "_der" if nm == "cn" or nm == "c5n" else nm][0] += len(der)
            tot[nm + "_der" if nm == "cn" or nm == "c5n" else nm][1] += sd
            tot[nm][0] += len(eng)
            tot[nm][1] += se
        tot["c0"][0] += len(c0)
        tot["c0"][1] += sum(r[1] for r in c0) * 5
        tot["c5"][0] += len(c5)
        tot["c5"][1] += sum(r[1] for r in c5) * 5
        print(f"{w}: c0 {len(c0)} night {sum(r[2] for r in c0)} | cn {len(cn)} | c5 {len(c5)} night {sum(r[2] for r in c5)} | c5n {len(c5n)}")
    for k, (n, s) in tot.items():
        print(f"{k}: n {n} Σ {s:.6f} $")
    print("GATE", "FAIL" if bad else "PASS")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
