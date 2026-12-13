#!/usr/bin/env python3
"""TK-1040 R3 (protocol PS-1383 §10 G2 / G3, §11 R3): engine confirm of the skip lists with the EXISTING keys `xk=<cell>` + `P42_XE` rows (`cell,sym,sig_ms,t_ms`; no new code).
  make: writes <out>/xe.csv (a row per owned signal of every listed coin of the month, absolute epoch ms) and <out>/cells_r3.txt (the stored control, two empty-row cells `xk=9` for G2, and one cell per list).
  fix : the stop-list must skip EVERY signal of a listed coin, also the ones the stored rows never owned (the slot was busy in the base): reads the previous engine run, adds a row for every owned row on a
        listed coin (fixed point; a few passes), writes <out>/xe.csv again (run the engine into a NEW out root each pass: run.sh skips finished windows).
  cmp : G2 (the empty-row cells byte-equal to the stored cells, per window) and G3 (the engine trades of every list cell against the post-hoc reading `run_cell`, per trade: sym, sig, entry, exit, net).
  srv: /data/tk592/venv/bin/python -I xk40.py make|cmp <out dir> "<cell names, comma separated>"        (cell names as printed by read40.py, e.g. "C skip,C skip (A8),S1b skip")
"""
import os
import subprocess
import sys

MODE, OUTD, SEL = sys.argv[1], sys.argv[2], sys.argv[3].split(",")
PREV = sys.argv[4] if len(sys.argv) > 4 else None      # fix: the previous engine run root (<..>/run); cmp: the run root to compare (default R3)
sys.path[:0] = ["/data/tk1040/code"]
sys.argv = [sys.argv[0], OUTD + "/_read"]
import read40 as R  # noqa: E402  (builds the data and the cells at import)

KEYLINE = {"L1": [ln for ln in open("/data/tk1040/cells1040.txt") if ln.startswith("x_e25_cn ")][0].strip(), "A8": [ln for ln in open("/data/tk1036/cells1036.txt") if ln.startswith("a8_l1 ")][0].strip()}
STORED = {"L1": ("/data/tk1024/run", "x_e25_cn"), "A8": ("/data/tk1036/batch1/run", "a8_l1")}
R3 = (PREV if MODE == "cmp" and PREV else "/data/tk1040/p/r3/run")
NAME = {c.name: c for c in R.CELLS}


def cname(c):
    return "xk_" + "".join(ch if ch.isalnum() else "_" for ch in c.name).strip("_").lower()


def make():
    os.makedirs(OUTD, exist_ok=True)
    lines = [KEYLINE["L1"], KEYLINE["A8"]]
    rows = ["cell,sym,sig_ms,t_ms"]
    for ln in ("L1", "A8"):
        nm, keys = KEYLINE[ln].split(" ", 1)
        lines.append(f"xk_empty_{ln.lower()} {keys} xk=9")
    for i, n in enumerate(SEL, 1):
        c = NAME[n]
        assert c.act == "skip", n
        nm, keys = KEYLINE[c.ln].split(" ", 1)
        lines.append(f"{cname(c)} {keys} xk={i}")
        seen = set()
        for r in R.OWN[c.ln]:
            if R.size_of(r, c.Ls, "skip") == 0.0 and (r["sym"], r["sig"]) not in seen:
                seen.add((r["sym"], r["sig"]))
                rows.append(f"{i},{r['sym']},{r['sig']},{r['sig']}")
        print(f"xk={i} {cname(c)} ({c.ln}): {len(seen)} rows; the list: {sum(c.kT)} coin-months, {sum(c.cutT)} base trades cut")
    open(f"{OUTD}/xe.csv", "w").write("\n".join(rows) + "\n")
    open(f"{OUTD}/cells_r3.txt", "w").write("\n".join(lines) + "\n")
    print(f"wrote {OUTD}/xe.csv ({len(rows) - 1} rows) and {OUTD}/cells_r3.txt ({len(lines)} cells)")


def fix():
    rows = [ln.strip() for ln in open(f"{OUTD}/xe.csv")][1:]
    have = set(rows)
    add = {}
    for i, n in enumerate(SEL, 1):
        c = NAME[n]
        for r in R.owned(PREV, cname(c), R.MAIN_W):
            if R.size_of(r, c.Ls, "skip") == 0.0:
                row = f"{i},{r['sym']},{r['sig']},{r['sig']}"
                if row not in have:
                    have.add(row)
                    add[n] = add.get(n, 0) + 1
                    rows.append(row)
    open(f"{OUTD}/xe.csv", "w").write("cell,sym,sig_ms,t_ms\n" + "\n".join(rows) + "\n")
    print(f"rows added per cell: {add}; total {len(rows)}; fixed point reached: {not add}")


def cmp():
    bad = 0
    print("## G2 byte gate: `xk` with an empty row set = the stored cell, per window\n")
    for ln in ("L1", "A8"):
        root, cell = STORED[ln]
        ok = 0
        for w in R.MAIN_W:
            a, b = f"{R3}/{w}/xk_empty_{ln.lower()}/short-trades.csv", f"{root}/{w}/{cell}/short-trades.csv"
            same = os.path.exists(a) and subprocess.run(["cmp", "-s", a, b]).returncode == 0
            ok += same
            if not same:
                print(f"- {ln} {w}: DIFFERENT {a}")
        print(f"- {ln}: {ok} / {len(R.MAIN_W)} windows byte-equal")
        bad += len(R.MAIN_W) - ok
    print("\n## G3 independence: engine run with `xk` rows against the post-hoc reading (per trade: sym, sig, entry, exit, net)\n")
    print("| cell | engine trades | post-hoc trades | identical | differing trades | engine Σ % | post-hoc Σ % | engine Δ pp a month | post-hoc Δ pp a month |\n|---|---|---|---|---|---|---|---|---|")
    out = {}
    for n in SEL:
        c = NAME[n]
        eng = [r for r in R.owned(R3, cname(c), R.MAIN_W) if r["fc"]]
        post = R.run_cell(R.OWN[c.ln], c.Ls, "skip")
        key = lambda r: (r["sym"], r["sig"], r["ent"], r["ext"], round(r["pnl"], 3))
        ek, pk = {key(r) for r in eng}, {key(r) for r in post}
        base = sum(r["pnl"] for r in R.FC[c.ln]) / 25
        e, p = sum(r["pnl"] for r in eng) / 25, sum(r["pnl"] for r in post) / 25
        print(f"| {n} | {len(eng)} | {len(post)} | {len(ek & pk)} | {len(ek ^ pk)} | {e:+.2f} | {p:+.2f} | {(e - base) / 16:+.2f} | {(p - base) / 16:+.2f} |")
        out[n] = (sorted(ek - pk)[:6], sorted(pk - ek)[:6])
    print("\n**Leaks (engine trades on a coin that was LISTED in its signal month; a skip row exists only for the signals of the stored owned rows):**\n")
    for n in SEL:
        c = NAME[n]
        eng = [r for r in R.owned(R3, cname(c), R.MAIN_W) if r["fc"]]
        lk = [r for r in eng if r["sm"] in R.MON and r["sym"] in c.Ls[r["sm"]][0]]
        print(f"- {n}: engine trades {len(eng)}, on a listed coin {len(lk)}, Σ {sum(r['pnl'] for r in lk) / 25:+.2f} %")
    for n, (a, b) in out.items():
        if a or b:
            print(f"\n{n}: engine-only {a}\n    post-hoc-only {b}")
    print(f"\nG2 {'PASS' if bad == 0 else 'FAIL'}")


{"make": make, "fix": fix, "cmp": cmp}[MODE]()
