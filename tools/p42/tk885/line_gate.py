#!/usr/bin/env python3
"""TK-885 gate C: the engine line (cell c5n = K5 on the night base, `fa=h3n`, sized by `zm` of the engine's own `ftab-live.csv`) against the TK-884 derived line K5 + N + S1
(TK-878 K5 trades, the signal-hour GMT+4 00..03 trades removed, S1 trades net x 1.5; S1 from the TK-881 ctx tables), trade for trade, entry days 01.01-04.12 (the TK-884 cells).
  python3 line_gate.py <engine gate root: hist/<w>/{c5n}, fwd/{c5n}, each with ftab-live.csv> [<TK-878 batch root> <TK-881 ctx>]      (srv, venv python with numpy)
Prints n and Σ $ (net x 5, the TK-884 money) of the engine line and of the derived line, the differing trades, and the TK-884 card numbers (327 trades, Σ +1 363,4 $); exit 1 on any difference.
"""
import csv
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
for d in ("../tk863", "../tk882"):
    sys.path.insert(0, os.path.join(HERE, d))
ENG = sys.argv[1]
REF = sys.argv[2] if len(sys.argv) > 2 else "/data/tk878/batch"
CTX = sys.argv[3] if len(sys.argv) > 3 else "/data/tk881/ctx"
sys.argv = [sys.argv[0], ENG]
import cells_report as C  # noqa: E402

HOUR = 3_600_000
SIZE = 1.5
W = [w for w, *_ in C.T.WIN] + ["fwd"]


def night(r):
    return int(((C.BASE[r["w"]] + r["sig"] + 4 * HOUR) // HOUR) % 24 < 4)


def table(path):
    return {(r["sym"], int(r["sig_ms"])): r for r in csv.DictReader(open(path))}


def main():
    C.ROOT = ENG
    eng = C.load_cell("c5n")
    zm = {}
    for w in W:
        p = f"{ENG}/{'fwd' if w == 'fwd' else 'hist/' + w}/ftab-live.csv"
        for k, r in table(p).items():
            zm[(w,) + k] = float(r["zm"])
    for r in eng:
        r["pnl"] = r["pnl"] * zm.get(r["key"], float("nan"))
    C.ROOT = REF
    k5 = C.load_cell("c5")
    s1 = {}
    for w in W:
        for k, r in table(f"{CTX}/ctx_{w}.csv").items():
            s1[(w,) + k] = r["s1"] == "1"
    der = [dict(r, pnl=r["pnl"] * (SIZE if s1.get(r["key"], False) else 1.0)) for r in k5 if not night(r)]
    e, d = {r["key"]: r for r in eng}, {r["key"]: r for r in der}
    only_e, only_d = sorted(k for k in e if k not in d), sorted(k for k in d if k not in e)
    diff = sorted(k for k in e if k in d and (abs(e[k]["pnl"] - d[k]["pnl"]) > 1e-9 or e[k]["ent"] != d[k]["ent"] or e[k]["ext"] != d[k]["ext"] or e[k]["kind"] != d[k]["kind"]))
    se, sd = sum(r["pnl"] for r in eng), sum(r["pnl"] for r in der)
    nsz = sum(1 for r in eng if zm.get(r["key"]) == SIZE)
    print(f"LINE GATE: engine c5n x zm {len(eng)} trades ({nsz} sized x{SIZE}) Σ {se:+.4f} $ | derived K5+N+S1 {len(der)} trades Σ {sd:+.4f} $ | TK-884 card: 327 trades, Σ +1363.4 $ (net x 5)")
    print(f"LINE GATE: only in engine {len(only_e)}, only in derived {len(only_d)}, differing trades {len(diff)}")
    for k in (only_e + only_d + diff)[:20]:
        print("DIFF", k, e.get(k, {}).get("pnl"), d.get(k, {}).get("pnl"))
    ok = not (only_e or only_d or diff) and abs(se - sd) < 1e-6 and len(eng) == 327 and abs(se - 1363.4) < 0.06
    print("LINE GATE PASS" if ok else "LINE GATE FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
