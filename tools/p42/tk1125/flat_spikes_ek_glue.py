#!/usr/bin/env python3
"""TK-1125 flat-spikes EK2 / EK4 glue (the computing code is Rust: `alpha-wickfit ek`, src/wickfit/regimeek.rs).

  coins   FILLS VERDICT_DIR CELL        print the coins of the fills the cell flags (verdict K), one per line (the position coins)
  flags   FILLS REG_DIR ALT_DIR OUT     compare the per-fill verdicts `verdict-<cell>.txt` of two gate runs; write OUT (md) and print the counts

Only strings and counts: a verdict file has one char (K flagged, R refused, U unknown) per base fill row, in the row order of the fills file.
"""
import glob
import os
import sys


def rows(path):
    with open(path, encoding="utf-8") as f:
        lines = f.read().split("\n")
    cols = lines[1].split("\t")
    ix = {c: i for i, c in enumerate(cols)}
    out = []
    for ln in lines[2:]:
        if not ln:
            continue
        v = ln.split("\t")
        out.append({k: v[i] for k, i in ix.items()})
    return out


def verdict(d, cell):
    with open(os.path.join(d, f"verdict-{cell}.txt"), encoding="utf-8") as f:
        return f.read().strip("\n")


def coins(fills, vdir, cell):
    r = rows(fills)
    v = verdict(vdir, cell)
    assert len(v) == len(r), (len(v), len(r))
    print("\n".join(sorted({x["sym"] for x, c in zip(r, v) if c == "K"})))


def flags(fills, reg, alt, out):
    r = rows(fills)
    cells = sorted(os.path.basename(p)[len("verdict-"):-4] for p in glob.glob(os.path.join(reg, "verdict-*.txt")))
    lines = ["| cell | fills | changed | K->R/R->K (value) | known<->U (coverage) | K gained | K lost |", "|---|---|---|---|---|---|---|"]
    detail = []
    tot = [0, 0, 0]
    for c in cells:
        a, b = verdict(reg, c), verdict(alt, c)
        assert len(a) == len(b) == len(r), (c, len(a), len(b), len(r))
        ch = [(i, x, y) for i, (x, y) in enumerate(zip(a, b)) if x != y]
        val = [t for t in ch if "U" not in (t[1], t[2])]
        cov = [t for t in ch if "U" in (t[1], t[2])]
        kg = sum(1 for t in ch if t[2] == "K")
        kl = sum(1 for t in ch if t[1] == "K")
        lines.append(f"| {c} | {len(a)} | {len(ch)} | {len(val)} | {len(cov)} | {kg} | {kl} |")
        tot[0] += len(ch)
        tot[1] += len(val)
        tot[2] += len(cov)
        for i, x, y in ch:
            f = r[i]
            detail.append(f"| {c} | {f['sym']} | {f['t_in']} | {f['level']} | {x} -> {y} | {'coverage' if 'U' in (x, y) else 'value'} |")
    text = "\n".join(lines) + f"\n\nchanged verdicts, all cells: {tot[0]} (value {tot[1]}, coverage {tot[2]})\n"
    if detail:
        text += "\n| cell | coin | t_in | level | old -> new | kind |\n|---|---|---|---|---|---|\n" + "\n".join(detail) + "\n"
    with open(out, "w", encoding="utf-8") as f:
        f.write(text)
    print(text if len(text) < 6000 else text[:6000] + "\n... (see " + out + ")")


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "coins" and len(sys.argv) == 5:
        coins(*sys.argv[2:5])
    elif cmd == "flags" and len(sys.argv) == 6:
        flags(*sys.argv[2:6])
    else:
        sys.exit(__doc__)
