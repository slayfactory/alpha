#!/usr/bin/env python3
"""TK-1108 part E: count the repeats of per-window walk outcomes from the records of a `walkrep` build.

The records come from `tools/p42/tk1108/walk_repeats.patch` (a feature build that is never landed): one 33-word record per window walk of a box.
Usage: walk_repeats.py --dirs D1 [D2 ...] --np-all 2 --blk 108 --threads 8 --plain-json a.json [b.json ...] --out out.json
  D1.. are the record directories of runs of the same spec (the primary structure is D1's; the time of a (variant, window) is the minimum over the runs).
Keys of a memo of a window walk (the same window, the same portfolio keys `pc`):
  K1  the whole outcome vector of the window (what a memo can hash before the walk)
  K2  the outcomes of the rows the walk reads (what the walk's result depends on; only known after the walk)
  K3  the trade list the walk made (the result itself: the floor of distinct walks)
Scopes: global (one shared table), thread (one table a thread), block (a table reset per block of exit configs, as the block memos of the engine).
"""
import argparse
import glob
import json
import sys

import numpy as np

NW = 33
(ID, T0, WALK, HASH, TOT, H1, H2, H3, NRD, DU, PCO) = range(11)
AX, LO, HI, FOLD = 11, 18, 25, 32
NAX = 7
M64 = np.uint64(0x9E3779B97F4A7C15)
LOAD_AUX = {}


def load(d):
    recs, th, hz = [], [], []
    for ti, f in enumerate(sorted(glob.glob(d + "/wrep-*.bin"))):
        b = np.fromfile(f, dtype="<u8")
        if b.size < 4:
            continue
        tsc0, ns0, tsc1, ns1 = (int(x) for x in b[:4])
        if ns1 > ns0:
            hz.append((tsc1 - tsc0) / (ns1 - ns0) * 1e9)
        body = b[4:].reshape(-1, NW)
        recs.append(body)
        th.append(np.full(len(body), ti, dtype=np.int64))
    # a file with under 2 % of the records of the largest is an auxiliary thread's (the main thread's self-check walks, the threads of the null after the sweep): not part of the sweep, counted apart
    sz = np.array([len(x) for x in recs])
    keep = sz >= 0.02 * sz.max()
    aux = int(sz[~keep].sum())
    recs = [x for x, k in zip(recs, keep) if k]
    th = [x for x, k in zip(th, keep) if k]
    LOAD_AUX[d] = aux
    r = np.concatenate(recs)
    return r, np.concatenate(th), float(np.median(hz))


def comb(*cols):
    """One 64-bit key from several columns (a hash combine; 2^-64 per pair of keys to collide)."""
    k = np.zeros(len(cols[0]), dtype=np.uint64)
    for c in cols:
        k = (k ^ c.astype(np.uint64)) * M64
        k ^= k >> np.uint64(29)
    return k


def groups(key, w):
    u, inv, cnt = np.unique(key, return_inverse=True, return_counts=True)
    tw = np.bincount(inv, weights=w)
    return inv, cnt, tw


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dirs", nargs="+", required=True)
    ap.add_argument("--np-all", type=int, default=2)
    ap.add_argument("--blk", type=int, required=True)
    ap.add_argument("--threads", type=int, default=8)
    ap.add_argument("--plain-json", nargs="*", default=[])
    ap.add_argument("--wr-json", nargs="*", default=[])
    ap.add_argument("--axes", default="", help="exit axes in spec order, slowest first, e.g. s=8,t_low=4: the radix of the exit config index")
    ap.add_argument("--lookup-ns", type=float, default=100.0)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()

    r_raw, th_raw, hz = load(a.dirs[0])
    n = len(r_raw)
    # position of a record in its thread's file = the order the thread walked
    pos_raw = np.zeros(n, dtype=np.int64)
    for ti in np.unique(th_raw):
        m = th_raw == ti
        pos_raw[m] = np.arange(int(m.sum()))
    # canonical order of every run = (id, t0); the time is the minimum over the runs
    o2 = np.lexsort((r_raw[:, T0], r_raw[:, ID]))
    r, th, pos = r_raw[o2], th_raw[o2], pos_raw[o2]
    th0_of = th
    walk = r[:, WALK].astype(np.float64)
    hsh = r[:, HASH].astype(np.float64)
    fold = r[:, FOLD].astype(np.float64)
    tot = r[:, TOT].astype(np.float64)
    for d in a.dirs[1:]:
        rr, _, hz2 = load(d)
        rr = rr[np.lexsort((rr[:, T0], rr[:, ID]))]
        assert len(rr) == n and (rr[:, ID] == r[:, ID]).all() and (rr[:, H1] == r[:, H1]).all(), "runs differ in structure"
        walk = np.minimum(walk, rr[:, WALK].astype(np.float64))
        hsh = np.minimum(hsh, rr[:, HASH].astype(np.float64))
        fold = np.minimum(fold, rr[:, FOLD].astype(np.float64))
        tot = np.minimum(tot, rr[:, TOT].astype(np.float64))
    ns = 1e9 / hz
    walk_ns, hash_ns, fold_ns, tot_ns = walk * ns, hsh * ns, fold * ns, tot * ns

    t0s = np.unique(r[:, T0])
    win = np.searchsorted(t0s, r[:, T0]).astype(np.int64)
    W = len(t0s)
    e = (r[:, ID] // np.uint64(a.np_all)).astype(np.int64)
    blk = e // a.blk
    n_e = int(e.max()) + 1
    flags = r[:, DU] >> np.uint64(32)
    eager_all = bool(((flags & np.uint64(1)) == 1).all())
    ntr = (r[:, NRD] >> np.uint64(32)).astype(np.int64)
    nrd = (r[:, NRD] & np.uint64(0xFFFFFFFF)).astype(np.int64)
    nsig = (flags >> np.uint64(1)).astype(np.int64)
    pco = r[:, PCO]
    pcax = r[:, AX : AX + NAX].view(np.int64)
    lo = r[:, LO : LO + NAX].view(np.int64)
    hi = r[:, HI : HI + NAX].view(np.int64)

    out = {
        "records": n,
        "aux_thread_records_excluded": LOAD_AUX[a.dirs[0]],
        "windows": W,
        "boxes": n // W,
        "exit_configs": n_e,
        "tsc_hz": hz,
        "eager_all": eager_all,
        "rows_per_window": [int(nsig[win == k][0]) for k in range(W)],
        "walk_s_total": float(walk_ns.sum() / 1e9),
        "k1_hash_s_total": float(hash_ns.sum() / 1e9),
        "fold_s_total": float(fold_ns.sum() / 1e9),
        "wrapper_s_total": float(tot_ns.sum() / 1e9),
        "walk_us_per_window_walk": float(walk_ns.mean() / 1e3),
        "read_rows_per_walk": float(nrd.mean()),
        "trades_per_walk": float(ntr.mean()),
    }
    ids = r[:, ID]
    assert len(np.unique(ids)) * W == n, "a box does not have one record per window"
    out["walks_per_exit_config"] = out["boxes"] / n_e

    # consistency of the keys (hard checks)
    for kn, kc in (("K1", H1), ("K2", H2)):
        k = comb(win, r[:, kc], pco, *[pcax[:, j] for j in range(NAX)])
        inv, cnt, _ = groups(k, walk_ns)
        # within a group of the same window, key and exact portfolio keys the result must be the same
        k3 = r[:, H3]
        mn = np.full(inv.max() + 1, np.iinfo(np.uint64).max, dtype=np.uint64)
        mx = np.zeros(inv.max() + 1, dtype=np.uint64)
        np.minimum.at(mn, inv, k3)
        np.maximum.at(mx, inv, k3)
        out["check_" + kn + "_exact_pc_gives_same_K3_violations"] = int((mn != mx).sum())

    # the counts: distinct keys by scope
    scopes = {"global": np.zeros(n, dtype=np.int64), "thread": th, "block": blk}
    tab = {}
    for kn, kc in (("K1", H1), ("K2", H2), ("K3", H3)):
        for sn, sv in scopes.items():
            key = comb(win, sv, r[:, kc])
            inv, cnt, tw = groups(key, walk_ns)
            d = len(cnt)
            skipped_mean = float((tw * (cnt - 1) / cnt).sum())
            tab[f"{kn}_{sn}"] = {
                "distinct": d,
                "walks": n,
                "repeat_share": 1 - d / n,
                "skipped_walk_cpu_share_mean": skipped_mean / float(walk_ns.sum()),
                "skipped_s_mean": skipped_mean / 1e9,
            }
    out["counts_ignoring_pc"] = tab

    # per window (global scope)
    pw = []
    for k in range(W):
        m = win == k
        row = {"window": k, "walks": int(m.sum()), "rows": int(nsig[m][0])}
        for kn, kc in (("K1", H1), ("K2", H2), ("K3", H3)):
            row["distinct_" + kn] = int(len(np.unique(r[m, kc])))
        row["walk_us_mean"] = float(walk_ns[m].mean() / 1e3)
        row["trades_mean"] = float(ntr[m].mean())
        row["read_mean"] = float(nrd[m].mean())
        pw.append(row)
    out["per_window"] = pw

    # whole-box repeats: the 16 windows of a box
    for kn, kc in (("K1", H1), ("K2", H2), ("K3", H3)):
        cols = r[:, kc].reshape(-1, W)
        bk = comb(*[cols[:, j] for j in range(W)])
        out[f"box_distinct_{kn}"] = int(len(np.unique(bk)))
        # the same with the box's portfolio keys (one walk of the box = one cell of the portfolio grid): equal vectors under different keys are different walks
        pk = [pco[::W]] + [pcax[::W, j] for j in range(NAX)]
        out[f"box_distinct_{kn}_with_pc"] = int(len(np.unique(comb(bk, *pk))))
    out["boxes_note"] = "box = one walk of the 16 windows; engine's distinct_result_vectors counts equal metrics (VarOut) of boxes"

    # exit configs whose outcome vector is the same in all windows (the outcome side of an exit key that does not matter on this data), and which axis the collapses sit on
    ue, i0 = np.unique(e, return_index=True)
    assert len(ue) == n_e and (ue == np.arange(n_e)).all()
    k1m = r[:, H1][i0[:, None] + np.arange(W)[None, :]]
    vec_e = comb(*[k1m[:, j] for j in range(W)])
    out["exit_configs_distinct_outcome_vectors"] = int(len(np.unique(vec_e)))
    if a.axes:
        names, dims = [], []
        for t in a.axes.split(","):
            nm, v = t.split("=")
            names.append(nm)
            dims.append(int(v))
        assert int(np.prod(dims)) == n_e, "axes do not multiply to the exit config count"
        cube = vec_e.reshape(dims)
        ax = {}
        for k, nm in enumerate(names):
            m = np.moveaxis(cube, k, -1).reshape(-1, dims[k])
            sm = np.sort(m, axis=1)
            nd = 1 + (sm[:, 1:] != sm[:, :-1]).sum(1)
            ax[nm] = {
                "values": dims[k],
                "lines": int(m.shape[0]),
                "share_of_lines_with_any_collapse": float((nd < dims[k]).mean()),
                "share_of_lines_fully_collapsed": float((nd == 1).mean()),
                "mean_distinct_over_values": float(nd.mean() / dims[k]),
            }
        out["exit_axis_collapse"] = ax
        # for an axis with collapses: which value of another axis decides it (share of the lines of the axis that collapse, by the value of one other axis)
        by = {}
        for k, nm in enumerate(names):
            if ax[nm]["share_of_lines_with_any_collapse"] == 0:
                continue
            others = [j for j in range(len(names)) if j != k]
            m = np.moveaxis(cube, k, -1).reshape(-1, dims[k])
            sm = np.sort(m, axis=1)
            nd = 1 + (sm[:, 1:] != sm[:, :-1]).sum(1)
            # line index -> the radix of the other axes (in the order of `others`)
            odims = [dims[j] for j in others]
            idx = np.arange(m.shape[0])
            rad = np.zeros((m.shape[0], len(others)), dtype=np.int64)
            for q in range(len(others) - 1, -1, -1):
                rad[:, q] = idx % odims[q]
                idx = idx // odims[q]
            tab2 = {}
            for q, j in enumerate(others):
                tab2[names[j]] = [
                    {"value_index": v, "lines": int((rad[:, q] == v).sum()), "any_collapse": float((nd[rad[:, q] == v] < dims[k]).mean()), "full_collapse": float((nd[rad[:, q] == v] == 1).mean())}
                    for v in range(odims[q])
                ]
            by[nm] = tab2
        out["exit_axis_collapse_by_other_axis"] = by

    # what a memo would still find after one representative of every class of equal outcome vectors was kept (the duplicates of whole exit configs removed first)
    cls_rep = np.unique(vec_e, return_index=True)[1]
    in_rep = np.isin(e, cls_rep)
    nrep = int(in_rep.sum())
    kr = comb(win[in_rep], r[in_rep, H1])
    out["after_config_dedupe"] = {
        "exit_configs_kept": int(len(cls_rep)),
        "walks_left": nrep,
        "walks_left_share": nrep / n,
        "walk_cpu_share_left": float(walk_ns[in_rep].sum() / walk_ns.sum()),
        "K1_distinct_ignoring_pc": int(len(np.unique(kr))),
        "K1_repeat_share_left_ignoring_pc": 1 - len(np.unique(kr)) / nrep,
    }

    # the region simulation: a hit when the portfolio keys of the walk are inside the region a stored walk of the same window and K1 recorded (the margin box of one window)
    def simulate(scope_vec, label):
        key = comb(win, scope_vec, r[:, H1])
        inv, cnt, tw = groups(key, walk_ns)
        multi = cnt[inv] >= 2
        idx = np.nonzero(multi)[0]
        # the walk order of a thread: its own record order (the position in the file); the global order is by thread then position
        idx = idx[np.lexsort((pos[idx], th0_of[idx]))]
        stored = {}
        hit = np.zeros(n, dtype=bool)
        bad = 0
        entries = 0
        for i in idx:
            g = inv[i]
            lst = stored.setdefault(g, [])
            ok = False
            for (o, l, h, k3) in lst:
                if o == pco[i] and (pcax[i] >= l).all() and (pcax[i] <= h).all():
                    ok = True
                    if k3 != r[i, H3]:
                        bad += 1
                    break
            if ok:
                hit[i] = True
            else:
                lst.append((pco[i], lo[i], hi[i], r[i, H3]))
        misses = n - int(hit.sum())
        return hit, bad, misses

    sim = {}
    for sn, sv in scopes.items():
        hit, bad, misses = simulate(sv, sn)
        hc = float(hit.sum())
        skipped_ns = float(walk_ns[hit].sum())
        # a hit replays the fold of the stored trade list and narrows the margin; the K1 hash is paid by every walk
        replay_ns = float(fold_ns[hit].sum())
        # memory of the stored entries (the misses): key 16 B + unres 4 + margin 112 + the trade list (`Tr` 32 B; packed bucket/stop/class + net = 16 B)
        miss = ~hit
        by_tr = ntr[miss]
        mem_tr32 = float((by_tr * 32 + 16 + 8 + 112).sum())
        mem_tr16 = float((by_tr * 16 + 16 + 8 + 112).sum())
        # the memo a unit holds: the whole table (global), a thread's table (thread), a block's table (reset per block; the largest block)
        if sn == "global":
            unit_tr32, unit_tr16, units = mem_tr32, mem_tr16, 1
        else:
            uv = (th if sn == "thread" else blk)[miss]
            w40 = by_tr * 32 + 16 + 8 + 112
            w16 = by_tr * 16 + 16 + 8 + 112
            unit_tr32 = float(np.bincount(uv, weights=w40).max())
            unit_tr16 = float(np.bincount(uv, weights=w16).max())
            units = int(len(np.unique(uv)))
        sim[sn] = {
            "largest_unit_memory_bytes_tr32": unit_tr32,
            "largest_unit_memory_bytes_tr16": unit_tr16,
            "units": units,
            "hits": int(hc),
            "misses_stored_entries": int(misses),
            "hit_share": hc / n,
            "hit_K3_mismatch": int(bad),
            "skipped_walk_cpu_share": skipped_ns / float(walk_ns.sum()),
            "skipped_s": skipped_ns / 1e9,
            "replay_fold_s": replay_ns / 1e9,
            "memory_bytes_tr32": mem_tr32,
            "memory_bytes_tr16": mem_tr16,
        }
    out["region_simulation_K1"] = sim

    # the base CPU of the evaluation (the plain runs' cpu_s) and the factor
    cpus = []
    for f in a.plain_json:
        j = json.load(open(f))
        cpus.append(float(j["cpu_s"]))
    wr = []
    for f in a.wr_json:
        j = json.load(open(f))
        wr.append(float(j["cpu_s"]))
    out["plain_cpu_s_runs"] = cpus
    out["wr_cpu_s_runs"] = wr
    if cpus:
        base = float(np.median(cpus))
        out["plain_cpu_s_median"] = base
        out["cpu_ms_per_exit_config_plain"] = base / n_e * 1e3
        out["walk_share_of_plain_cpu"] = float(walk_ns.sum() / 1e9) / base
        out["k1_hash_share_of_plain_cpu"] = float(hash_ns.sum() / 1e9) / base
        fac = {}
        for sn in scopes:
            s = sim[sn]
            skipped = s["skipped_s"]
            hashing = float(hash_ns.sum() / 1e9)
            replay = s["replay_fold_s"]
            lookup = n * a.lookup_ns / 1e9
            fac[sn] = {
                "ceiling_no_overhead": base / (base - skipped),
                "with_hash_replay": base / (base - skipped + hashing + replay),
                "with_hash_replay_lookup": base / (base - skipped + hashing + replay + lookup),
            }
        out["factor_region_simulation_K1_on_evaluation_cpu"] = fac
        # the same memo when the walk is a larger share f of the evaluation CPU (after the other parts of the plan shrink the rest): factor = 1 / (1 - (skipped - overhead) f)
        wsum = float(walk_ns.sum() / 1e9)
        tbl = {}
        for sn in scopes:
            sk = sim[sn]["skipped_s"] / wsum
            ov = (float(hash_ns.sum() / 1e9) + sim[sn]["replay_fold_s"]) / wsum
            tbl[sn] = {
                "skipped_share_of_walk": sk,
                "overhead_share_of_walk": ov,
                "by_walk_share": {f"{f:.3f}": {"ceiling": 1 / (1 - sk * f), "net": 1 / (1 - (sk - ov) * f)} for f in sorted({round(out["walk_share_of_plain_cpu"], 3), 0.132, 0.144, 0.3, 0.5, 0.6})},
            }
        out["factor_by_walk_share"] = tbl
        # K1 ignoring pc, mean attribution (the upper reading)
        facu = {}
        for sn in scopes:
            s = tab[f"K1_{sn}"]
            sk = s["skipped_s_mean"]
            facu[sn] = base / (base - sk)
        out["factor_K1_ignoring_pc_ceiling"] = facu
        facu = {}
        for sn in scopes:
            s = tab[f"K3_{sn}"]
            sk = s["skipped_s_mean"]
            facu[sn] = base / (base - sk)
        out["factor_K3_floor_of_distinct_walks_ceiling"] = facu
    lines = ["| window | rows | walks | distinct K1 | distinct K2 | distinct K3 | repeat share K1 | walk us (mean) | trades (mean) |", "|---|---|---|---|---|---|---|---|---|"]
    for q in pw:
        lines.append("| {window} | {rows} | {walks} | {distinct_K1} | {distinct_K2} | {distinct_K3} | {rs:.1%} | {walk_us_mean:.1f} | {trades_mean:.0f} |".format(rs=1 - q["distinct_K1"] / q["walks"], **q))
    open(a.out.replace(".json", ".table.md"), "w").write("\n".join(lines) + "\n")
    json.dump(out, open(a.out, "w"), indent=1, default=lambda x: x.item() if hasattr(x, "item") else str(x))
    o2 = {k: v for k, v in out.items() if k != "per_window"}
    print(json.dumps(o2, indent=1, default=lambda x: x.item() if hasattr(x, "item") else str(x))[:12000])


if __name__ == "__main__":
    sys.exit(main())
