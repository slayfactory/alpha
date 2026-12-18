#!/usr/bin/env python3
"""TK-1125: the equality check of the Rust entry engines against the STORED Python entries. The stored side is the `ctrl-live` rows (cfg 0) and the window rows of a P5 run file (`run-<engine>-ph<P>.npz`), the Rust side is
`fills-<engine>-ph<P>.tsv` and `windows-<engine>-ph<P>.tsv` of `alpha-wickentry run`. A fill is keyed by (coin, D, ie, rung, sd): two rungs can fill at the same print; every entry column and the base-exit columns are compared bit for bit (floats read back from the shortest repr).

  compare <run.npz> <fills.tsv> <windows.tsv> [<fills_natf.tsv>]    exit code 1 on any difference; one summary line per part (missing, extra, per-column mismatches, window rows)
  r2 <run.npz> <cfg name> <fills.tsv> <windows.tsv>                 the stored run of `wick_r2.py` / `wick_p3.py` (P1 / P8: one cell `cfg name` of several, e.g. `W60-f2-a0.33@5/30`, `W120-p15-a0.33@5/30`): keys (sym, D, t_in, rung, sd),
                                                                    columns sd rung t_in p_in t_out p_out how net mfe mae level centre sigma unit; the windows: status and n_fills = n_cand
The columns: rung sd ie t_in p_in level centre sigma unit sec (entry), kx0 t_out0 net0 how0 (the base exit; stored names kx0, t_out0, net0, how0); the window rows: status, n_act, n_cand.
Glue only (Python): the engines are in Rust."""
import sys

import numpy as np

ENTRY = ("rung", "sd", "ie", "t_in", "p_in", "level", "centre", "sigma", "unit", "sec")
EXIT = ("kx0", "t_out0", "net0", "how0")
RUST_NAME = {"kx0": "kx0", "t_out0": "t_out0", "net0": "net0", "how0": "how0"}


def read_tsv(path, skip_meta=True):
    with open(path, encoding="utf-8") as fh:
        lines = fh.read().splitlines()
    if skip_meta and lines[0].startswith("#meta"):
        meta, lines = lines[0], lines[1:]
    else:
        meta = ""
    cols = lines[0].split("\t")
    rows = [ln.split("\t") for ln in lines[1:] if ln]
    return meta, cols, rows


def same(a, b):
    return (a != a and b != b) or a == b


def compare(run, fills, wins):
    z = np.load(run, allow_pickle=True)
    fc = {str(c): i for i, c in enumerate(z["fcols"])}
    F = z["F"]
    R = F[F[:, fc["cfg"]] == 0]
    base, phase = str(z["base"][0]), int(z["phase"][0])
    meta, cols, rows = read_tsv(fills)
    ci = {c: i for i, c in enumerate(cols)}
    rust = {}
    for r in rows:
        key = (int(float(r[ci["coin"]])), float(r[ci["D"]]), float(r[ci["ie"]]), float(r[ci["rung"]]), float(r[ci["sd"]]))
        if key in rust:
            print(f"DUPLICATE rust key {key}")
        rust[key] = r
    stored = {}
    for r in R:
        key = (int(r[fc["coin"]]), float(r[fc["D"]]), float(r[fc["ie"]]), float(r[fc["rung"]]), float(r[fc["sd"]]))
        if key in stored:
            print(f"DUPLICATE stored key {key}")
        stored[key] = r
    missing = [k for k in stored if k not in rust]
    extra = [k for k in rust if k not in stored]
    cols_cmp = ENTRY + EXIT + (("natf",) if "natf" in fc and "natf" in ci else ())   # natf: only runs that carry it (P5c, not P5d)
    bad = {c: 0 for c in cols_cmp}
    first = {}
    n_cmp = 0
    for k, r in stored.items():
        if k not in rust:
            continue
        n_cmp += 1
        q = rust[k]
        for c in cols_cmp:
            a = float(r[fc[c]])
            b = float(q[ci[c]])
            if not same(a, b):
                bad[c] += 1
                first.setdefault(c, (k, a, b))
    total_bad = sum(bad.values())
    print(f"{base} phase {phase}: stored {len(stored)}, rust {len(rust)}, matched keys {n_cmp}, missing in rust {len(missing)}, extra in rust {len(extra)}, column mismatches {total_bad}")
    for c, n in bad.items():
        if n:
            print(f"  column {c}: {n} mismatches, first {first[c]}")
    for k in missing[:5]:
        print(f"  missing {k}")
    for k in extra[:5]:
        print(f"  extra {k}")
    # window rows
    W = z["W"]
    wc = [str(c) for c in z["wcols"]]
    _, wcols, wrows = read_tsv(wins, skip_meta=False)
    wi = {c: i for i, c in enumerate(wcols)}
    rw = {(int(float(r[wi["coin"]])), float(r[wi["D"]])): r for r in wrows}
    wbad = {"status": 0, "n_act": 0, "n_cand": 0}
    wmiss = 0
    for r in W:
        key = (int(r[wc.index("coin")]), float(r[wc.index("D")]))
        q = rw.get(key)
        if q is None:
            wmiss += 1
            continue
        for c in wbad:
            if int(r[wc.index(c)]) != int(float(q[wi[c]])):
                wbad[c] += 1
    wextra = len(rw) - (len(W) - wmiss)
    print(f"  windows: stored {len(W)}, rust {len(rw)}, missing in rust {wmiss}, extra in rust {wextra}, mismatches {wbad}")
    return total_bad + len(missing) + len(extra) + sum(wbad.values()) + wmiss + wextra


R2_PAIRS = (("sd", "sd"), ("rung", "rung"), ("t_in", "t_in"), ("p_in", "p_in"), ("t_out", "t_out0"), ("p_out", "p_out0"), ("how", "how0"), ("net", "net0"), ("mfe", "mfe0"), ("mae", "mae0"),
            ("level", "level"), ("centre", "centre"), ("sigma", "sigma"), ("unit", "unit"))


def compare_r2(run, cfg, fills, wins):
    z = np.load(run, allow_pickle=True)
    fc = {str(c): i for i, c in enumerate(z["fcols"])}
    cfgs = [str(c) for c in z["cfgs"]]
    k = cfgs.index(cfg)
    syms = [str(x) for x in z["syms"]]
    F = z["F"]
    R = F[F[:, fc["cfg"]] == k]
    meta, cols, rows = read_tsv(fills)
    ci = {c: i for i, c in enumerate(cols)}
    rust = {}
    for r in rows:
        key = (r[ci["sym"]], float(r[ci["D"]]), float(r[ci["t_in"]]), float(r[ci["rung"]]), float(r[ci["sd"]]))
        if key in rust:
            print(f"DUPLICATE rust key {key}")
        rust[key] = r
    stored = {}
    for r in R:
        key = (syms[int(r[fc["coin"]])], float(r[fc["D"]]), float(r[fc["t_in"]]), float(r[fc["rung"]]), float(r[fc["sd"]]))
        if key in stored:
            print(f"DUPLICATE stored key {key}")
        stored[key] = r
    missing = [x for x in stored if x not in rust]
    extra = [x for x in rust if x not in stored]
    bad = {a: 0 for a, _ in R2_PAIRS}
    first = {}
    n_cmp = 0
    for key, r in stored.items():
        q = rust.get(key)
        if q is None:
            continue
        n_cmp += 1
        for a, b in R2_PAIRS:
            x, y = float(r[fc[a]]), float(q[ci[b]])
            if not same(x, y):
                bad[a] += 1
                first.setdefault(a, (key, x, y))
    total_bad = sum(bad.values())
    print(f"{cfg} (stored cfg {k}, phase {int(z['phase'][0]) if 'phase' in z.files else 'n/a'}): stored {len(stored)}, rust {len(rust)}, matched keys {n_cmp}, missing in rust {len(missing)}, extra in rust {len(extra)}, column mismatches {total_bad}")
    for a, n in bad.items():
        if n:
            print(f"  column {a}: {n} mismatches, first {first[a]}")
    for x in missing[:5]:
        print(f"  missing {x}")
    for x in extra[:5]:
        print(f"  extra {x}")
    W = z["W"]
    wc = {str(c): i for i, c in enumerate(z["wcols"])}
    _, wcols, wrows = read_tsv(wins, skip_meta=False)
    wi = {c: i for i, c in enumerate(wcols)}
    rw = {(r[wi["sym"]], float(r[wi["D"]])): r for r in wrows}
    wbad = {"status": 0, "n_fills": 0}
    wmiss = 0
    nstored = 0
    for r in W[W[:, wc["cfg"]] == k]:
        nstored += 1
        key = (syms[int(r[wc["coin"]])], float(r[wc["D"]]))
        q = rw.get(key)
        if q is None:
            wmiss += 1
            continue
        if int(r[wc["status"]]) != int(float(q[wi["status"]])):
            wbad["status"] += 1
        if int(r[wc["n_fills"]]) != int(float(q[wi["n_cand"]])):
            wbad["n_fills"] += 1
    wextra = len(rw) - (nstored - wmiss)
    print(f"  windows: stored {nstored}, rust {len(rw)}, missing in rust {wmiss}, extra in rust {wextra}, mismatches {wbad}")
    return total_bad + len(missing) + len(extra) + sum(wbad.values()) + wmiss + wextra


if __name__ == "__main__":
    if sys.argv[1] == "compare":
        bad = compare(*sys.argv[2:5])
    elif sys.argv[1] == "r2":
        bad = compare_r2(*sys.argv[2:6])
    else:
        bad = 1
    sys.exit(1 if bad else 0)
