#!/usr/bin/env python3
"""TK-1107 wave 1C: the five engine batches (B-ENTRY, B-RETURN, B-LADDER, B-LOT, B-STOP) as cell files + campaign file + manifest.

  python3 cells1107.py <cells3.txt> <out dir>        (stdlib only; the base key lines are read from the stored TK-985 cell file, never retyped)

Every batch holds, for both lines (K0N = `x_e25_cn`, K5N = `k5n_e25`): the two stored base cells (the byte gate) + the reference cells the batch needs + its variants.
Reference cells: `fu0` = the base with `fu=0` and `fu0n2` = `fu=0 e2=0` (no lot 2): the engine refuses `fu=1` with `mk` / `ek` / `xb` / `reentry` and `xb` with `e2`,
so those cells are read against their own reference, never against the `fu=1` base (critic 4: «put `xb` cells against the no-lot-2 base»).
Names: K0N `n_<id>`, K5N `k_<id>` (the stored cells keep their stored names). manifest.tsv: batch, cell, line, row, ref cell, key delta against the line's base.
"""
import os
import sys

BASE = {"K0N": "x_e25_cn", "K5N": "k5n_e25"}
PFX = {"K0N": "n", "K5N": "k"}
STORED_S = {"K0N": "cn", "K5N": "k5"}


def parse(line):
    d = {}
    for t in line.split()[1:]:
        k, v = t.split("=", 1)
        d[k] = v
    return d


def num(x):
    x = float(x)
    return str(int(x)) if x == int(x) else repr(x)


def render(name, d):
    return name + " " + " ".join(f"{k}={v}" for k, v in d.items())


def delta(base, d):
    out = []
    for k, v in d.items():
        if base.get(k) != v:
            out.append(f"{k}={v}")
    for k in base:
        if k not in d:
            out.append(f"{k}=off")
    return " ".join(out)


class Batch:
    def __init__(self, name, lines, bases):
        self.name, self.lines, self.bases, self.cells, self.man = name, lines, bases, [], []

    def add(self, line, cid, row, ref, sets=None, drop=(), stored=None):
        """a cell of `line`: id `cid` (name `<n|k>_<cid>` unless `stored`), row = plan row id, ref = id of its reference cell ('base' = the stored base)."""
        base = self.bases[line]
        d = dict(base)
        for k, v in (sets or {}).items():
            d[k] = num(v) if not isinstance(v, str) else v
        for k in drop:
            d.pop(k, None)
        name = stored or f"{PFX[line]}_{cid}"
        self.cells.append(render(name, d))
        refname = BASE[line] if ref == "base" else f"{PFX[line]}_{ref}"
        self.man.append((self.name, name, line, row, refname, delta(base, d)))
        return name

    def both(self, cid, row, ref, sets=None, drop=()):
        for line in self.lines:
            self.add(line, cid, row, ref, sets, drop)

    def base_cells(self, bl):
        for line in self.lines:
            self.cells.append(bl[BASE[line]])
            self.man.append((self.name, BASE[line], line, "base", BASE[line], ""))


def main():
    src, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    stored = {ln.split()[0]: ln.rstrip("\n") for ln in open(src, encoding="utf-8") if ln.strip()}
    bases = {ln: parse(stored[BASE[ln]]) for ln in BASE}
    lines = ("K0N", "K5N")
    batches = []

    def new(name):
        b = Batch(name, lines, bases)
        b.base_cells(stored)
        batches.append(b)
        return b

    def fu0(b, n2=False):
        b.both("fu0", "ref", "base", {"fu": 0})
        if n2:
            b.both("fu0n2", "ref", "base", {"fu": 0, "e2": 0})

    # ---- B-ENTRY: SM-01 (ek, xb), SM-11 (mk, e), R5 (delay)
    b = new("entry")
    fu0(b, n2=True)
    for k in (5, 10, 20):
        b.both(f"ek{k}", "SM-01", "fu0", {"fu": 0, "ek": k})
    for x in (0.1, 0.2):
        b.both(f"xb{num(x).replace('.', 'p')}", "SM-01", "fu0n2", {"fu": 0, "e2": 0, "xb": x})
    for e in (0.15, 0.35):
        b.both(f"e{num(e).replace('.', 'p')}", "SM-01 (opposite)", "base", {"e": e})
    for m in (1, 2):
        b.both(f"mk{m}", "SM-11", "fu0", {"fu": 0, "mk": m})
    for lat in (20, 50, 100):
        b.both(f"lat{lat}", "R5", "base", {"lat": lat, "ew": lat + 1})      # ew (max age of the tape price) must follow lat: base ew 5 / lat 4; lat alone makes every entry stale (first run: 129 / 80 / 46 trades of 615, discarded)

    # ---- B-RETURN: SM-09 (xc, xp), SM-08 / W-19 (rm, rx), W-09 / SM-17 (c, reentry)
    b = new("return")
    fu0(b)
    b.both("xc1", "SM-09", "base", {"xc": 1})
    b.both("xc1xp1", "SM-09", "base", {"xc": 1, "xp": 1})
    b.both("xc1xp2", "SM-09", "base", {"xc": 1, "xp": 2})
    for rx in (30, 60, 100):
        b.both(f"rm1rx{rx}", "SM-08 / W-19", "base", {"rm": 1, "rx": rx})
    for c in (0, 1):
        b.both(f"c{c}", "W-09 / SM-17", "base", {"c": c})
    for r in (1, 2):
        b.both(f"re{r}", "W-09 / SM-17", "fu0", {"fu": 0, "reentry": r})

    # ---- B-LADDER: W-01 (t_low), SM-16 (t_low 0.5 / 0.7, q), W-12 (near rung), W-22 (plateau S x M)
    b = new("ladder")
    for tl in (0.5, 0.7, 1.25, 1.5, 2, 2.5):
        b.both(f"tl{num(tl).replace('.', 'p')}", "W-01 / SM-16", "base", {"t_low": tl})
    for q in (30, 70):
        b.both(f"q{q}", "SM-16", "base", {"q": q})
    for n in (9, 10):
        b.both(f"tl0p6n{n}", "W-12", "base", {"t_low": 0.6, "n_tp": n})
    for s in (6, 8, 12):
        for m in (2, 3, 4):
            sc = f"{float(s):.1f}".replace(".", "p")
            mc = {2: "2", 3: "3", 4: "4"}[m]
            for line in lines:
                nm = f"{STORED_S[line]}_s{sc}_m{mc}" if (s, m) in ((6, 2), (8, 2)) else None
                b.add(line, f"s{s}m{m}", "W-22", "base", {"s": s, "t_low": m, "t_high": 5 * m}, stored=nm)

    # ---- B-LOT: ST-A6 / SM-02 (w2, e2, e2x); the per-lot split is read from short-lots.csv of every cell
    b = new("lot")
    for w2 in (30, 70):
        b.both(f"w2_{w2}", "SM-02", "base", {"w2": w2})
    for e2 in (0.15, 0.3):
        b.both(f"e2_{num(e2).replace('.', 'p')}", "SM-02", "base", {"e2": e2})
    for x in (5, 10, 15):
        b.both(f"e2x{x}", "SM-02", "base", {"e2x": x})

    # ---- B-STOP: ST-A3 (sk on the 2.5 % stop), ST-A2 (sk on the 10 % stop, base take and far take), age 30 / 60 / 120 s, busy flag off
    b = new("stop")
    for line in lines:
        for sname in ("s10p0_m1", "s10p0_m2"):
            b.cells.append(stored[f"{STORED_S[line]}_{sname}"])
            b.man.append(("stop", f"{STORED_S[line]}_{sname}", line, "ref (stored)", BASE[line], "s=10" + (" t_low=2 t_high=10" if sname.endswith("m2") else "")))
    for age in (30, 60, 120):
        b.both(f"sk{age}", "ST-A3", "base", {"sk": age, "sre": 0})
    b.both("sk60f0", "ST-A3", "base", {"sk": 60, "sre": 0, "skf": 0})
    for line in lines:
        for sname, ref in (("s10p0_m1", "s10p0_m1"), ("s10p0_m2", "s10p0_m2")):
            st = parse(stored[f"{STORED_S[line]}_{sname}"])
            for age in (30, 60, 120):
                d = dict(st)
                d.update(sk=str(age), sre="0")
                nm = f"{PFX[line]}_{sname}_sk{age}"
                b.cells.append(render(nm, d))
                b.man.append(("stop", nm, line, "ST-A2", f"{STORED_S[line]}_{ref}", delta(parse(stored[BASE[line]]), d)))
            d = dict(st)
            d.update(sk="60", sre="0", skf="0")
            nm = f"{PFX[line]}_{sname}_sk60f0"
            b.cells.append(render(nm, d))
            b.man.append(("stop", nm, line, "ST-A2", f"{STORED_S[line]}_{ref}", delta(parse(stored[BASE[line]]), d)))

    camp = []
    for b in batches:
        names = [c.split()[0] for c in b.cells]
        assert len(set(names)) == len(names), (b.name, [n for n in names if names.count(n) > 1])
        p = os.path.join(out, f"cells_{b.name}.txt")
        open(p, "w", encoding="utf-8", newline="\n").write("\n".join(b.cells) + "\n")
        camp.append(f"{b.name} {{CELLS}}/cells_{b.name}.txt")
    open(os.path.join(out, "campaign.txt"), "w", encoding="utf-8", newline="\n").write("\n".join(camp) + "\n")
    with open(os.path.join(out, "manifest.tsv"), "w", encoding="utf-8", newline="\n") as f:
        f.write("batch\tcell\tline\trow\tref\tdelta\n")
        for b in batches:
            for r in b.man:
                f.write("\t".join(r) + "\n")
    print({b.name: len(b.cells) for b in batches}, file=sys.stderr)


if __name__ == "__main__":
    main()
