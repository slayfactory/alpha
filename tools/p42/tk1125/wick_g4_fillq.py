#!/usr/bin/env python3
"""TK-1125 round-2 G4 (rows 4 and 7, P2 / P3 part, of the gap list): P2's fill models on the STORED fills of R0's gate cell and of W10s10 at the four grid phases, with the 1-s marks of P3. Run stage (tables: `wick_g4_agg.py`).
Owner: «Когда все досчитается смотрю дохуя всего не считано» · «И почему 3 часа это быстро?» · «все нужно в ПРОЦЕНТАХ!»
Thesis (brief): the fill model (the whole order fills at the first print through the level) was tested only at phase +0 of R2's base: a 10 % queue share costs 12.3 % of the money, a 25 % share 5.3 % (P2). On R0's gate cell, the candidate, it was never tested at any phase, and the tail under a queue model is unknown.

The fills are NOT regenerated: they are the stored `ctrl-live` rows of a P5d run file (`wick_p5d.py`: the engine's own fills, one order per price across windows, no re-entry, maker 1.4 bps = 0.014 %, taker 3.5 bps = 0.035 %, 4 ms; exits are the engine's own, `ctrl-live` = every stack parameter 0).
Per stored window the tape slice is rebuilt as `wick_p5d.coin_job` builds it (`slice2(D - WARM, wend + TIMEOUT + 60 s)`); the marks use the stored entry / exit indexes `ie` / `kx` (checked: `t[ie] == t_in`).
For each fill, over the prints from the FIRST print of the fill's millisecond to t_in + w (the fill print included; `wick_p2_fill_model.at_through` and P2's start index, verbatim; the column `first_print` says on how many fills the engine's entry print `ie` is that first print): T = the notional printed THROUGH the level, A = the notional printed AT the level, w = 4 ms / 100 ms / 1 000 ms (the windows of P2; 1 s is primary).
Fill models (the size of a fill in $, a fixed rule written before any money of this layer was seen; `fill_sizes`):
  ctrl-live    500 $ whole (the current model: the first print through the level fills the whole order); the base
  fq-thr4ms    min(500, T4)            printed-through cap, window 4 ms  (P2 (b))
  fq-thr100ms  min(500, T100)          the same, 100 ms
  fq-thr1s     min(500, T1000)         the same, 1 s (P2's primary window)
  fq-thrat1s   min(500, T1000 + A1000 / 2)    the cap with half of the notional printed at the level (P2 (c); the tape has no taker side, so A includes the other side: an upper bound)
  fq-q10 / q25 / q50   min(500, s x (T1000 + A1000)) with s = 10 / 25 / 50 %: a share of the notional printed at or through the level stands for our place in the queue (H7 / P2 (d), (e)); a fill under 50 $ does not count (H7's minimum): the fill is LOST (no trade, no money, no marks)
  fq-q10p / q25p / q50p   the same shares, PARTIAL fills kept: every fill of size > 0 is held at its capped size, nothing is dropped
What a size does: the engine's exits, exit times and net in bps of the price are untouched (size-independent); $ = net x size / 1e4, the entry fee and the marks scale with the size. The stored net is scaled to net x size / 500 in the output file so every $ of the P5b aggregator (money, drawdown, episodes, book) is the size's $, % of the coin's ONE capital (the E1 base's).
NOT modelled: the engine's cap across windows counts positions at 500 $ (a smaller fill would free cap capacity), the order stays resting after a partial fill (no second fill of the remainder), no market impact, no queue ahead of the order beyond the share.
Usage:  python wick_g4_fillq.py run <stored run-<engine>-ph<P>.npz of P5d> <out dir> [nproc]   (env: TAPE_CACHE, G4_ENG = the file label, G4_ONLY = coins for a smoke run; srv)"""
import os
import sys
import time
import multiprocessing as mp

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p3_kernel as pk
from wick_e1_metrics import POS, MS0, MS1
from wick_p2_fill_model import at_through

OFF = 172_800                                                  # seconds kept before ms0 in a coin's series (a window's fills may start before the month; `wick_p5.OFF`)
NS = int((MS1 - MS0) // 1000) + 2 * OFF
WINDOWS = (4, 100, 1000)
MINSIZE = 50.0                                                 # H7: a fill under 50 $ does not count
MCOLS = ("cfg", "coin", "dd_mtm_usd", "dd_real_usd", "float_min_usd", "n_marks", "n_fills")
PCOLS = ("coin", "D", "src", "ie", "t_in", "sd", "level", "net", "T4", "A4", "T100", "A100", "T1000", "A1000", "first_print")
SCEN = ("ctrl-live", "fq-thr4ms", "fq-thr100ms", "fq-thr1s", "fq-thrat1s", "fq-q10", "fq-q25", "fq-q50", "fq-q10p", "fq-q25p", "fq-q50p")
SHARES = {"fq-q10": 0.10, "fq-q25": 0.25, "fq-q50": 0.50}


def fill_sizes(T4, A4, T100, A100, T1000, A1000):
    """The size ($) of every fill under each fill model, as {scenario: array}. A size of 0 = the fill is lost."""
    n = len(T1000)
    out = {"ctrl-live": np.full(n, POS)}
    out["fq-thr4ms"] = np.minimum(POS, T4)
    out["fq-thr100ms"] = np.minimum(POS, T100)
    out["fq-thr1s"] = np.minimum(POS, T1000)
    out["fq-thrat1s"] = np.minimum(POS, T1000 + 0.5 * A1000)
    for nm, s in SHARES.items():
        z = np.minimum(POS, s * (T1000 + A1000))
        out[nm] = np.where(z >= MINSIZE, z, 0.0)
        out[nm + "p"] = z
    return {k: out[k] for k in SCEN}


G = {}                                                         # shared, set before the fork: the stored run file


def load_stored(path):
    z = np.load(path, allow_pickle=True)
    G["fc"] = {str(c): i for i, c in enumerate(z["fcols"])}
    G["fcols"] = [str(c) for c in z["fcols"]]
    G["cfgs"] = [str(c) for c in z["cfgs"]]
    assert G["cfgs"][0] == "ctrl-live", G["cfgs"]
    G["syms"] = [str(s) for s in z["syms"]]
    G["F"] = z["F"]
    G["W"] = z["W"]
    G["wcols"] = [str(c) for c in z["wcols"]]
    G["mc"] = [str(c) for c in z["mcols"]]
    G["M"] = z["M"]
    G["base"] = str(z["base"][0])
    G["phase"] = int(z["phase"][0])


def coin_job(cid):
    import wick_only as wo
    import coin_fit as cf
    from coin_fit import WARM
    sym = G["syms"][cid]
    c_ = G["fc"]
    F0, Wm = G["F"], G["W"]
    wc = {c: i for i, c in enumerate(G["wcols"])}
    Fc = F0[(F0[:, c_["cfg"]] == 0) & (F0[:, c_["coin"]] == cid)]
    wend = {(int(r[wc["coin"]]), float(r[wc["D"]])): float(r[wc["wend"]]) for r in Wm if int(r[wc["coin"]]) == cid}
    tape = wo.Tape(sym)
    ns = len(SCEN)
    ser_u = [np.zeros(NS) for _ in SCEN]
    ser_s = [np.zeros(NS) for _ in SCEN]
    nmarks = [0] * ns
    nfill = [0] * ns
    rows, P, SZ = [], [], []
    keys = np.unique(Fc[:, [c_["D"], c_["src"]]], axis=0)
    chk = np.zeros(3)                                          # fills, t[ie] == t_in, ie is the first print of its millisecond
    for D, src in keys:
        R = Fc[(Fc[:, c_["D"]] == D) & (Fc[:, c_["src"]] == src)]
        R = R[np.argsort(R[:, c_["ie"]], kind="stable")]
        nc = len(R)
        t, pe8, nv, ok = tape.slice2(D - WARM, wend[(cid, float(D))] + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            raise RuntimeError(f"{sym} window D {D}: the tape slice failed (ok {ok}, {len(t)} prints)")
        p = pe8.astype(np.float64) / 1e8
        ie = R[:, c_["ie"]].astype(np.int64)
        kx = R[:, c_["kx"]].astype(np.int64)
        sd, lvl, t_in, pin, net = R[:, c_["sd"]], R[:, c_["level"]], R[:, c_["t_in"]], R[:, c_["p_in"]], R[:, c_["net"]]
        TA = np.zeros((nc, 6))
        fp = np.zeros(nc)
        for j in range(nc):
            i0 = int(np.searchsorted(t, t_in[j], side="left"))        # P2: the window starts at the FIRST print of the fill's millisecond (the engine's entry print `ie` may be a later print of that millisecond)
            for k, w in enumerate(WINDOWS):
                TA[j, 2 * k], TA[j, 2 * k + 1] = at_through(t, p, nv, i0, float(sd[j]), float(lvl[j]), float(t_in[j]), w)
            fp[j] = float(i0 == int(ie[j]))
        chk += [nc, int((t[ie] == t_in).sum()), int(fp.sum())]
        sizes = fill_sizes(TA[:, 0], TA[:, 1], TA[:, 2], TA[:, 3], TA[:, 4], TA[:, 5])
        for i, nm in enumerate(SCEN):
            z = np.ascontiguousarray(sizes[nm])
            nmarks[i] += pk.mtm_add_sized(t, p, float(MS0), OFF, ie, kx, sd.astype(np.float64), pin.astype(np.float64), net.astype(np.float64), z, ser_u[i], ser_s[i])
            nfill[i] += int((z > 0).sum())
        rows.append(R)
        SZ.append(np.column_stack([sizes[nm] for nm in SCEN]))
        P.append(np.column_stack([np.full(nc, cid), np.full(nc, D), np.full(nc, src), ie, t_in, sd, lvl, net, TA, fp]))
    Ra = np.concatenate(rows) if rows else np.zeros((0, len(G["fcols"])))
    Pa = np.concatenate(P) if P else np.zeros((0, len(PCOLS)))
    Sz = np.concatenate(SZ) if SZ else np.zeros((0, ns))
    M = []
    for i in range(ns):
        real = np.cumsum(ser_s[i])
        M.append([i, cid, pk.drawdown(real + ser_u[i])[0], pk.drawdown(real)[0], float(ser_u[i].min()), nmarks[i], nfill[i]])
    return sym, Ra, Pa, Sz, np.array(M, dtype=np.float64), tape.fallback, chk


def stage_run(path, outd, nproc=1):
    load_stored(path)
    c_ = G["fc"]
    ids = [int(x) for x in np.unique(G["F"][G["F"][:, c_["cfg"]] == 0][:, c_["coin"]])]
    nfills = {i: int(((G["F"][:, c_["cfg"]] == 0) & (G["F"][:, c_["coin"]] == i)).sum()) for i in ids}
    ids.sort(key=lambda i: -nfills[i])
    only = set(os.environ.get("G4_ONLY", "").split(",")) - {""}
    if only:
        ids = [i for i in ids if G["syms"][i] in only]
    print(f"G4: stored base {G['base']}, phase +{G['phase']} ms, coins {len(ids)}, fills {sum(nfills[i] for i in ids)}, scenarios {list(SCEN)}", flush=True)
    t0 = time.time()
    Rs, Ps, Ss, Ms, fb = [], [], [], [], 0
    chk = np.zeros(3)
    with mp.get_context("fork").Pool(nproc) as pool:
        for k, (sym, Ra, Pa, Sz, Mr, f, ck) in enumerate(pool.imap_unordered(coin_job, ids, chunksize=1)):
            Rs.append(Ra)
            Ps.append(Pa)
            Ss.append(Sz)
            Ms.append(Mr)
            fb += f
            chk += ck
            print(f"{k + 1} / {len(ids)} {sym}: fills {len(Ra)}, {time.time() - t0:.0f} s", flush=True)
    R = np.concatenate(Rs)
    Pm = np.concatenate(Ps)
    S = np.concatenate(Ss)
    Mm = np.concatenate(Ms)
    # the output F: one block per scenario, the stored ctrl-live rows with net scaled to net x size / POS (a lost fill is not written)
    blocks = []
    for i in range(len(SCEN)):
        keep = S[:, i] > 0
        B = R[keep].copy()
        B[:, c_["cfg"]] = i
        B[:, c_["net"]] = B[:, c_["net"]] * S[keep, i] / POS
        blocks.append(B)
    F = np.concatenate(blocks)
    # reconcile: the sized series at size POS against the stored P5d series of ctrl-live (M rows of cfg 0 per coin)
    mcs = G["mc"]
    SM = G["M"][G["M"][:, mcs.index("cfg")] == 0]
    st = {int(r[mcs.index("coin")]): r for r in SM}
    rec = np.zeros(3)
    for r in Mm[Mm[:, 0] == 0]:
        s = st.get(int(r[1]))
        if s is None:
            continue
        rec += [1, abs(r[2] - s[mcs.index("dd_mtm_usd")]) < 1e-6, abs(r[3] - s[mcs.index("dd_real_usd")]) < 1e-6]
    os.makedirs(outd, exist_ok=True)
    tag = os.environ.get("P5_TAG", f"ph{G['phase']}")
    eng = os.environ.get("G4_ENG", G["base"].split(":")[0])
    np.savez_compressed(f"{outd}/run-{eng}-{tag}.npz", F=F, W=G["W"], M=Mm, P=Pm, S=S, pcols=np.array(PCOLS), fcols=np.array(G["fcols"]), wcols=np.array(G["wcols"]), mcols=np.array(MCOLS), cfgs=np.array(SCEN), syms=np.array(G["syms"]),
                        base=np.array([G["base"]]), phase=np.array([G["phase"]]), reconcile=np.array([chk, rec]))
    print(f"CHECK fills {int(chk[0])}: t[ie] == t_in {int(chk[1])}, ie is the first print of its millisecond {int(chk[2])}; coins {int(rec[0])}: ctrl-live MTM dd equal to the stored P5d {int(rec[1])}, realised dd equal {int(rec[2])}", flush=True)
    print(f"run {tag}: base {G['base']}, scenarios {len(SCEN)}, coins {len(ids)}, fill rows {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "run":
        stage_run(sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 1)
    else:
        raise SystemExit(f"unknown command {sys.argv[1]}")
