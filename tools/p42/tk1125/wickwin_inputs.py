#!/usr/bin/env python3
"""TK-1125 month C: glue of the Rust armed-window builder (`alpha-wickwin`, `src/wickwin/`). Python only reads and writes files; nothing is computed here that the Rust computes (В-339).
Owner words: «а че ноябрь есть декабря нет» · «я не писал переделываем в раст. я писал всё в раст».

  inputs <attrs.npz> <events.npz> <watch.npz> <out dir>
        the STORED fit inputs of the A / B run as the flat files `alpha-wickwin` reads:
        syms.txt (coin id = line number), attrs.tsv (the `coin_fit.ACOLS` header + one row per burst, `repr` floats), events.tsv (sym, tk, tx, half, side: the per-coin arrays of `levers.stage_run`, sorted by tk, stable),
        rank.i16 + rank-syms.txt (the `alpha-wickfit watch` layout: hours x coins, little endian i16; the coin order of the watch file)
  npz <alpha-wickwin out dir> <out dir> [<stored dir with frozen.npz, skipped.npz>]
        the Rust `frozen.tsv` / `skipped.tsv` -> `frozen.npz` / `skipped.npz` of `wick_only.stage_frozen` / `skipped.npz` of the critic's probe (same arrays, dtypes and keys; the exporter `wick_entry_export.py ctx` reads them as they are);
        when the stored files are given, every field is compared (np.array_equal on the float64 arrays), the number of differing windows is printed: 0 = equal
  rs2inputs <alpha-wickfit events out dir> <out dir>
        the Rust events + bursts output (`events.tsv`, `attrs.tsv`, `syms.txt`, `attrs-syms.txt`) as the flat inputs `alpha-wickwin build` / `ctx` read (syms.txt, attrs.tsv, events.tsv in the layout of `inputs`; rank.i16 comes from `alpha-wickwin watch`)
  cmpinputs <inputs dir> <inputs dir>
        two input dirs equal? (syms.txt, attrs.tsv as float64 bit patterns, events.tsv per coin in order; the number of differences, 0 = equal)
  windows <alpha-wickwin out dir> <stored shard dir>
        the Rust `windows.tsv` against the rows of the stored shards (`W` of `levers.stage_run`): coin, fam, id, D, wend, status, nk, t_first, t_last of every row, in row order
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))


def f(x):
    return repr(float(x))


def cmd_inputs(attrs, events, watch, out):
    import levers as lv
    from coin_fit import ACOLS, AI
    M, asyms, df, rank, widx = lv.build_ctx(attrs, events, watch)
    z = np.load(watch, allow_pickle=True)
    os.makedirs(out, exist_ok=True)
    with open(f"{out}/syms.txt", "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(str(s) for s in asyms) + "\n")
    with open(f"{out}/attrs.tsv", "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\t".join(ACOLS) + "\n")
        for row in M:
            fh.write("\t".join(f(x) for x in row) + "\n")
    syms = sorted({str(s) for s in asyms[np.unique(M[:, AI["coin"]]).astype(int)]})
    with open(f"{out}/events.tsv", "w", encoding="utf-8", newline="\n") as fh:
        fh.write("sym\ttk\ttx\thalf\tside\n")
        for sym in syms:
            g = df[df["sym"] == sym].sort_values("tx_ms")
            ev = dict(tk=((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64), tx=g["tx_ms"].to_numpy().astype(np.int64), half=g["half_s"].to_numpy().astype(np.float64), side=g["side"].to_numpy().astype(np.int64))
            order = np.argsort(ev["tk"], kind="stable")
            ev = {k: v[order] for k, v in ev.items()}
            for a, b, c, d in zip(ev["tk"], ev["tx"], ev["half"], ev["side"]):
                fh.write(f"{sym}\t{int(a)}\t{int(b)}\t{f(c)}\t{int(d)}\n")
    np.ascontiguousarray(rank, dtype="<i2").tofile(f"{out}/rank.i16")
    with open(f"{out}/rank-syms.txt", "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(str(s) for s in z["syms"]) + "\n")
    print(f"inputs {out}: coins {len(asyms)}, bursts {len(M)}, events {len(df)}, rank {rank.shape}")


def cmd_rs2inputs(rdir, out):
    os.makedirs(out, exist_ok=True)
    asyms = [ln for ln in open(f"{rdir}/attrs-syms.txt", encoding="utf-8").read().split("\n") if ln]
    esyms = [ln for ln in open(f"{rdir}/syms.txt", encoding="utf-8").read().split("\n") if ln]
    with open(f"{out}/syms.txt", "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(asyms) + "\n")
    ah, arows = read_tsv(f"{rdir}/attrs.tsv")
    ic = ah.index("coin")
    with_bursts = sorted({asyms[int(float(r[ic]))] for r in arows})
    with open(f"{out}/attrs.tsv", "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\t".join(ah) + "\n")
        for r in arows:
            fh.write("\t".join(r) + "\n")
    eh, erows = read_tsv(f"{rdir}/events.tsv")
    ix = {n: eh.index(n) for n in ("coin", "side", "minute", "tx_ms", "half_s")}
    by = {}
    for r in erows:
        tx = float(r[ix["tx_ms"]])
        if tx != tx:                                         # build_ctx: df[df.tx_ms.notna()]
            continue
        by.setdefault(esyms[int(float(r[ix["coin"]]))], []).append((int(float(r[ix["minute"]])), int(tx), float(r[ix["half_s"]]), int(float(r[ix["side"]]))))
    n = 0
    with open(f"{out}/events.tsv", "w", encoding="utf-8", newline="\n") as fh:
        fh.write("sym\ttk\ttx\thalf\tside\n")
        for sym in with_bursts:
            g = sorted(by.get(sym, []), key=lambda e: e[1])    # sort_values("tx_ms")
            ev = sorted((((m + 1) * 60_000, tx, half, side) for m, tx, half, side in g), key=lambda e: e[0])   # stable argsort by tk
            for a, b, c, d in ev:
                fh.write(f"{sym}\t{a}\t{b}\t{f(c)}\t{d}\n")
                n += 1
    print(f"rs2inputs {out}: coins {len(asyms)}, bursts {len(arows)}, events {n}")


def cmd_cmpinputs(a, b):
    bad = 0
    sa = open(f"{a}/syms.txt", encoding="utf-8").read().split()
    sb = open(f"{b}/syms.txt", encoding="utf-8").read().split()
    print(f"syms {len(sa)} vs {len(sb)}: {'equal' if sa == sb else 'DIFFER'}")
    bad += sa != sb
    ha, ra = read_tsv(f"{a}/attrs.tsv")
    hb, rb = read_tsv(f"{b}/attrs.tsv")
    A = np.array(ra, dtype=np.float64).reshape(len(ra), -1)
    B = np.array(rb, dtype=np.float64).reshape(len(rb), -1)
    ne = 0 if (ha == hb and A.shape == B.shape) else -1
    if ne == 0:
        ne = int((~((A.view(np.int64) == B.view(np.int64)) | (np.isnan(A) & np.isnan(B)))).sum())
    print(f"attrs {A.shape} vs {B.shape}, header {'equal' if ha == hb else 'DIFFER'}: differing cells {ne}")
    bad += abs(ne)
    ea = read_tsv(f"{a}/events.tsv")[1]
    eb = read_tsv(f"{b}/events.tsv")[1]
    ne = 0 if len(ea) == len(eb) else -1
    if ne == 0:
        for x, y in zip(ea, eb):
            hx, hy = float(x[3]), float(y[3])
            if x[:3] + x[4:] != y[:3] + y[4:] or not (hx == hy or (hx != hx and hy != hy)):
                ne += 1
    print(f"events {len(ea)} vs {len(eb)}: differing rows {ne}")
    bad += abs(ne)
    print("EQUAL: 0 diffs" if bad == 0 else f"NOT EQUAL: {bad}")


def read_tsv(path):
    with open(path, encoding="utf-8") as fh:
        head = fh.readline().rstrip("\n").split("\t")
        rows = [ln.rstrip("\n").split("\t") for ln in fh if ln.strip()]
    return head, rows


def cmd_npz(rdir, out, stored=None):
    os.makedirs(out, exist_ok=True)
    h, rows = read_tsv(f"{rdir}/frozen.tsv")
    assert h == ["w", "coin", "D", "wend", "vf", "nk"], h
    Wf = np.array(rows, dtype=np.float64).reshape(-1, 6)
    h, rows = read_tsv(f"{rdir}/skipped.tsv")
    assert h == ["w", "coin", "D", "wend", "vf", "nk", "why"], h
    S = np.array(rows, dtype=np.float64).reshape(-1, 7)
    bf = None
    if os.path.exists(f"{rdir}/bf.tsv"):
        hb, rb = read_tsv(f"{rdir}/bf.tsv")
        bcols = hb
        bf = np.array(rb, dtype=np.float64).reshape(-1, len(hb))
    kw = dict(Wf=Wf, wcols=np.array(["w", "coin", "D", "wend", "vf", "nk"]))
    if bf is not None:
        kw.update(Bf=bf, bcols=np.array(bcols))
    np.savez_compressed(f"{out}/frozen.npz", **kw)
    np.savez_compressed(f"{out}/skipped.npz", Wf=S[:, :6], why=S[:, 6].astype(np.int64))
    print(f"npz {out}: frozen {len(Wf)} windows, skipped {len(S)} windows" + (f", base fills {len(bf)}" if bf is not None else ""))
    if not stored:
        return
    fz = np.load(f"{stored}/frozen.npz")
    sk = np.load(f"{stored}/skipped.npz")
    bad = 0
    for name, a, b in (("frozen Wf", Wf, fz["Wf"]), ("skipped Wf", S[:, :6], sk["Wf"]), ("skipped why", S[:, 6].astype(np.int64), sk["why"]), ("frozen Bf", bf, fz["Bf"] if "Bf" in fz.files else None)):
        if b is None or a is None:
            print(f"{name}: not compared")
            continue
        if a.shape != b.shape:
            print(f"{name}: SHAPE {a.shape} vs stored {b.shape}")
            bad += 1
            continue
        ne = ~((a == b) | (np.isnan(a) & np.isnan(b))) if a.dtype.kind == "f" else (a != b)
        nrow = int(ne.any(axis=1).sum()) if ne.ndim > 1 else int(ne.sum())
        print(f"{name}: rows {len(a)}, differing rows {nrow}")
        bad += nrow
    print("EQUAL: 0 diffs" if bad == 0 else f"NOT EQUAL: {bad}")


def cmd_windows(rdir, shards):
    import glob
    h, rows = read_tsv(f"{rdir}/windows.tsv")
    got = {c: [r[i] for r in rows] for i, c in enumerate(h)}
    W = np.concatenate([np.load(p, allow_pickle=True)["W"] for p in sorted(glob.glob(f"{shards}/shard*.npz"))])
    cols = ["coin", "fam", "id", "D", "wend", "status", "nk", "t_first", "t_last"]
    from levers import WCOLS
    bad = 0
    if len(rows) != len(W):
        print(f"ROWS {len(rows)} vs stored {len(W)}")
        bad += 1
    n = min(len(rows), len(W))
    for c in cols:
        a = np.array(got[c][:n], dtype=np.float64)
        b = W[:n, WCOLS.index(c)]
        ne = ~((a == b) | (np.isnan(a) & np.isnan(b)))
        print(f"{c}: differing {int(ne.sum())}")
        bad += int(ne.sum())
    print("EQUAL: 0 diffs" if bad == 0 else f"NOT EQUAL: {bad}")


if __name__ == "__main__":
    c = sys.argv[1]
    if c == "inputs":
        cmd_inputs(*sys.argv[2:6])
    elif c == "npz":
        cmd_npz(*sys.argv[2:5])
    elif c == "rs2inputs":
        cmd_rs2inputs(*sys.argv[2:4])
    elif c == "cmpinputs":
        cmd_cmpinputs(*sys.argv[2:4])
    elif c == "windows":
        cmd_windows(*sys.argv[2:4])
    else:
        raise SystemExit(f"unknown command {c}")
