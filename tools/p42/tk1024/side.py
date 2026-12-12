#!/usr/bin/env python3
"""TK-1024 side column (PS-1373 §9): the K0N key cells on the 27 days 14.11–10.12.2026 that TK-1000 used up (in-sample from now on; DESCRIPTIVE, never a basis of any label).
Rows = `ev_tape.load_cell` on windows n1 (14–24.11, main batch) + the extended `fwd` (25.11–10.12, TK-1000 windows, same binary); first-come; % of the deposit at position = deposit.

  python3 side.py /data/tk1024/side      (srv, /data/tk985/code-s1b-a3 on the path)
"""
import sys

sys.path.insert(0, "/data/tk985/code-s1b-a3")
import ev_tape as T  # noqa: E402

T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", "2026-12-10")
T.FWD_FORCED_AFTER = "2026-11-24"
ROOT = sys.argv[1]
CELLS = [("base (2,5 %; ×1)", "x_e25_cn"), ("far take alone (2,5 %; ×2)", "cn_s2p5_m2"), ("stop 4 % alone", "cn_s4p0_m1"), ("both (4 %; ×2)", "cn_s4p0_m2"),
         ("stop 6 % alone", "cn_s6p0_m1"), ("both (6 %; ×2)", "cn_s6p0_m2"), ("stop 10 % alone", "cn_s10p0_m1"), ("both (10 %; ×2)", "cn_s10p0_m2")]


def main():
    print("| cell | trades | stops n · Σ % | small minuses n · Σ % | wins n · Σ % | Σ % of the deposit | Δ vs base | worst trade % | the trades ≤ −5 % |")
    print("|---|---|---|---|---|---|---|---|---|")
    base = None
    for lab, c in CELLS:
        rows = [r for r in T.load_cell(ROOT, c, ["n1", "fwd"]) if r["fc"] and "2026-11-14" <= r["day"] <= "2026-12-10"]
        tot = sum(r["pnl"] for r in rows) / 25.0
        base = tot if base is None else base
        f = lambda sel: f"{len(sel)} · {sum(r['pnl'] for r in sel) / 25.0:+.2f}"  # noqa: E731
        st = [r for r in rows if r["kind"] == "stop"]
        sm = [r for r in rows if r["kind"] != "stop" and r["pnl"] <= 0]
        wn = [r for r in rows if r["pnl"] > 0]
        tail = [f"{r['sym']} {r['pnl'] / 25.0:+.2f}" for r in rows if r["pnl"] / 25.0 <= -5]
        print(f"| {lab} | {len(rows)} | {f(st)} | {f(sm)} | {f(wn)} | {tot:+.2f} | {tot - base:+.2f} | {min((r['pnl'] for r in rows), default=0) / 25.0:+.2f} | {', '.join(tail) or '—'} |")


main()
