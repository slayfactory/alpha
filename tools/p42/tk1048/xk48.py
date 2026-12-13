#!/usr/bin/env python3
"""TK-1048 R3 (protocol PS-1387 §10 G2 / G3, §11 R3): engine confirm of the headline keep-lists with the EXISTING keys `xk=<cell>` + `P42_XE` rows (`cell,sym,sig_ms,t_ms`; no new code; the same machinery as xk40.py).
A keep-list skips EVERY signal of a coin outside its keep set (the score part of the signal month, the age at the signal, `+U`): the rows are every owned signal of the stored rows and every candidate of the K0 dump on such a coin
(seed: faster fixed point), then `fix` adds a row for every owned engine trade on a skipped coin (fixed point; the engine runs into a NEW out root each pass).
  make: writes <out>/xe.csv and <out>/cells_r3.txt (the two stored controls, the two empty-row cells `xk=9` for G2, one cell per selected keep-list).
  fix : reads the previous engine run, adds rows for owned trades on skipped signals, prints whether the fixed point is reached.
  cmp : G2 (empty-row cells byte-equal to the stored cells, per window) and G3 (engine trades of every cell against the post-hoc reading `run_keep`, per trade) + the engine-row В-299 reading.
  srv: /data/tk592/venv/bin/python -I xk48.py make|fix|cmp <out dir> "<cell numbers, comma separated, e.g. 4,13,18,19,17>" [<run root of the previous pass | the run root to compare>]
"""
import os
import subprocess
import sys

MODE, OUTD, SEL = sys.argv[1], sys.argv[2], [int(x) for x in sys.argv[3].split(",")]
PREV = sys.argv[4] if len(sys.argv) > 4 else None
sys.path[:0] = ["/data/tk1048/code"]
sys.argv = [sys.argv[0], OUTD + "/_read"]
import numpy as np  # noqa: E402
import read48 as K  # noqa: E402  (builds the data and the cells at import)

R = K.R
KEYLINE = {"L1": [ln for ln in open("/data/tk1040/cells1040.txt") if ln.startswith("x_e25_cn ")][0].strip(), "A8": [ln for ln in open("/data/tk1036/cells1036.txt") if ln.startswith("a8_l1 ")][0].strip()}
STORED = {"L1": ("/data/tk1024/run", "x_e25_cn"), "A8": ("/data/tk1036/batch1/run", "a8_l1")}
RUN = (PREV if MODE == "cmp" and PREV else "/data/tk1048/p/r3/run")
CELL = {c.no: c for c in K.CELLS}
XI = {no: i for i, no in enumerate(SEL, 1)}


def cname(c):
    return f"xk_c{c.no:02d}_" + "".join(ch if ch.isalnum() else "_" for ch in c.name.split(" ")[0]).lower() + ("_a8" if c.ln == "A8" else "")


def skipped_rows(c, rows):
    """rows (dicts of any loader) whose signal the keep-list skips."""
    sm = np.array([K.MON.index(r["sm"]) if r["sm"] in K.MON else -1 for r in rows])
    ci = np.array([K.CI[r["sym"]] for r in rows])
    age = K.age_of(rows)
    return [r for r, k in zip(rows, c.keep(rows, sm, ci, age)) if not k]


def make():
    os.makedirs(OUTD, exist_ok=True)
    lines = [KEYLINE["L1"], KEYLINE["A8"]]
    rows = ["cell,sym,sig_ms,t_ms"]
    for ln in ("L1", "A8"):
        nm, keys = KEYLINE[ln].split(" ", 1)
        lines.append(f"xk_empty_{ln.lower()} {keys} xk=9")
    for no in SEL:
        c = CELL[no]
        nm, keys = KEYLINE[c.ln].split(" ", 1)
        lines.append(f"{cname(c)} {keys} xk={XI[no]}")
        seen = set()
        src = list(R.OWN[c.ln]) + (list(R.CAND) if c.ln == "L1" else [])
        for r in skipped_rows(c, src):
            if (r["sym"], r["sig"]) not in seen:
                seen.add((r["sym"], r["sig"]))
                rows.append(f"{XI[no]},{r['sym']},{r['sig']},{r['sig']}")
        own = len(skipped_rows(c, R.OWN[c.ln]))
        print(f"xk={XI[no]} {cname(c)} ({c.ln}): {len(seen)} rows ({own} owned stored rows + candidates of the K0 dump on skipped coins); base trades cut {int((~c.kf()).sum())}")
    open(f"{OUTD}/xe.csv", "w").write("\n".join(rows) + "\n")
    open(f"{OUTD}/cells_r3.txt", "w").write("\n".join(lines) + "\n")
    print(f"wrote {OUTD}/xe.csv ({len(rows) - 1} rows) and {OUTD}/cells_r3.txt ({len(lines)} cells)")


def fix():
    rows = [ln.strip() for ln in open(f"{OUTD}/xe.csv")][1:]
    have = set(rows)
    add = {}
    for no in SEL:
        c = CELL[no]
        eng = R.owned(PREV, cname(c), R.MAIN_W)
        for r in skipped_rows(c, eng):
            row = f"{XI[no]},{r['sym']},{r['sig']},{r['sig']}"
            if row not in have:
                have.add(row)
                add[no] = add.get(no, 0) + 1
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
            a, b = f"{RUN}/{w}/xk_empty_{ln.lower()}/short-trades.csv", f"{root}/{w}/{cell}/short-trades.csv"
            same = os.path.exists(a) and subprocess.run(["cmp", "-s", a, b]).returncode == 0
            ok += same
            if not same:
                print(f"- {ln} {w}: DIFFERENT {a}")
        print(f"- {ln}: {ok} / {len(R.MAIN_W)} windows byte-equal")
        bad += len(R.MAIN_W) - ok
    print("\n## G3 independence: engine run with `xk` rows against the post-hoc reading (per trade: sym, sig, entry, exit, net)\n")
    print("| cell | engine trades | post-hoc trades | identical | differing trades | engine Σ % | post-hoc Σ % | engine Δ pp a month | post-hoc Δ pp a month | engine trades on a skipped signal |\n|---|---|---|---|---|---|---|---|---|---|")
    eng_rows, g3 = {}, True
    for no in SEL:
        c = CELL[no]
        eng = [r for r in R.owned(RUN, cname(c), R.MAIN_W) if r["fc"]]
        post = K.run_keep(R.OWN[c.ln], c.ko())
        key = lambda r: (r["sym"], r["sig"], r["ent"], r["ext"], round(r["pnl"], 3))
        ek, pk = {key(r) for r in eng}, {key(r) for r in post}
        base = sum(r["pnl"] for r in R.FC[c.ln]) / 25
        e, p = sum(r["pnl"] for r in eng) / 25, sum(r["pnl"] for r in post) / 25
        leak = len(skipped_rows(c, eng))
        g3 &= (ek == pk) and leak == 0
        print(f"| {no} {c.name} | {len(eng)} | {len(post)} | {len(ek & pk)} | {len(ek ^ pk)} | {e:+.2f} | {p:+.2f} | {(e - base) / 16:+.2f} | {(p - base) / 16:+.2f} | {leak} |")
        eng_rows[no] = (eng, ek - pk, pk - ek)
    for no, (eng, a, b) in eng_rows.items():
        if a or b:
            print(f"\ncell {no}: engine-only {sorted(a)[:6]}\n    post-hoc-only {sorted(b)[:6]}")
    print(f"\nG2 {'PASS' if bad == 0 else 'FAIL'}; G3 {'PASS (engine trades = the post-hoc reading per trade)' if g3 else 'DIFFERENCES: the engine rows are the primary reading of the skip cells'}")
    print("\n## Engine-row reading (primary where G3 differs): Δ vs the base of the line, pp a month; interval = 90 % paired 7-day block on the daily difference\n")
    print("| cell | engine Δ 2025 | engine Δ 2026 | engine Δ pooled | interval pooled | перехай days (base) | max DD % (base) | months ≥ 0 (base) | max stops in a row (base) | n · stops · small minuses |\n|---|---|---|---|---|---|---|---|---|---|")
    by = lambda rr, y: sum(r["pnl"] for r in rr if (r["mo"] < "2026") == (y == 0)) / 25 / K.MY[y]
    for no, (eng, _a, _b) in eng_rows.items():
        c = CELL[no]
        base = R.FC[c.ln]
        d25, d26 = by(eng, 0) - by(base, 0), by(eng, 1) - by(base, 1)
        d = K.RB.daily(eng) - K.RB.daily(base)
        lo, hi = K.A.boot_ci(d, np.random.default_rng(1048), 7, 4000, (5, 95))
        b, bb = K.RB.block(eng, base, K.MON), K.BBLK[c.ln]
        print(f"| {no} {c.name} | {d25:+.2f} | {d26:+.2f} | {(d25 * 5 + d26 * 11) / 16:+.2f} | [{lo / 16:+.2f}, {hi / 16:+.2f}] | {b['gap']} ({bb['gap']}) | {b['dd']:.1f} ({bb['dd']:.1f}) | {b['nonneg']} ({bb['nonneg']}) | {b['run_stop']} ({bb['run_stop']}) | {b['n']} · {b['stops']} · {b['minus']} |")
    for no, (eng, _a, _b) in eng_rows.items():
        c = CELL[no]
        print("\n" + K.RB.month_table(eng, R.FC[c.ln], K.MON, label=f"engine rows of cell {no} {c.name} (line {c.ln})"))


{"make": make, "fix": fix, "cmp": cmp}[MODE]()
