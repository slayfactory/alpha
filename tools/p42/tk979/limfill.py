#!/usr/bin/env python3
"""TK-979 post-hoc (critic review 11 / 14, readings P1–P5): the limit-4-ms «лид» split by through-depth of the fill print and by time to the fill, from the EVENT TAPE.

  limfill.py <ev_dir> <out2_dir> <out.md> [tk977-cd.txt] [cache.npz]

Rebuilt (full-trigger X* = 12 500 $ bursts and the no-burst pool moments of the same coins, both from the tape; fresh = not a TK-977 coin-day):
  • the limit at q[i0] (v2.trade: the FIRST print at / after t0 = the first print of the burst's millisecond; the event-pass P* is the trigger print and can be higher inside a
    sweeping ms) placed at t0 + 4 ms, life 2 s (v2.LIMIT_LIFE), filled at that price by the first print through it by at least
    D = max(1 tick, 0 / 1 / 2 bps of P*): «1 tick» is the engine rule (the 4-ms read), «≥ 1 bps» / «≥ 2 bps» are stricter fill models = a CONSERVATIVE BOUND (P3: the
    qualifying print is below the fill price by construction, so the depth rows fall by construction; a row ≤ 0 = «the lead does not survive the conservative fill», not «не работает»);
  • the exit of the lead cell «time only»: maker take at ceil((L60 + 1 NATR) / tick) · tick (filled by a print ≥ take + 1 tick, from t_e + 5 ms), else market at
    t_e + 300 s, no stop. Fills and takes are read from the PRINTS of the tape (t0 − 10 s … t0 + 5 min); the time exit has no prints (the tape ends at t0 + 5 min) → the last
    print of the 1-s grid at the second boundary ≥ t_e + 300 s (the engine takes the first exit-side aggressor print at / after that time): an approximation, GATED below.
    A take hit in the last ≤ 2 s of the hold is not seen.
  • money: 2 500 $ a trade, maker 1,4 bps in, maker 1,4 at a take / taker 3,5 at a market exit; «taker-fee variant» = entry fee 3,5.
P1 GATE (before any depth row; a failure stops the script): the rebuilt «1 tick» rule against the run2 records (limit 4 ms, cell «time only») on the same fresh bursts, ALL days
  (the lead of the 4-ms read: 29 550 trades, +11,0 bps; < 50 ms 15 075 +17,9; 50–250 ms 6 441 +8,0; 250 ms – 1 s 5 127 −2,0; > 1 s 2 907 +5,0). Tolerances (stated before the first run):
  filled bursts |Δn| ≤ 1 %; fill time identical on ≥ 99 % of the common fills; kind (take / time) identical on ≥ 99 %; take gross identical (|Δ| < 0,01 bps) on ≥ 99 % of common takes;
  sequenced stream (one position per coin) trades |Δn| ≤ 2 % and net bps |Δ| ≤ 1,0 (all fills), ≤ 1,5 in each of the four time classes.
P2: 9 rows = depth {1 tick, ≥ 1 bps, ≥ 2 bps} × time to the fill {< 50 ms, 50–250 ms, > 250 ms}, every filled burst a sample (no one-position), beside the same rule at the
  no-burst pool moments of the same coins (P4); P5: read period 01.07 – 06.12.2026 GMT+4, the context before it apart, months > 0, Σ without the best coin / the best day.
Descriptive only: the lead is post-hoc (best of 95), «найдено на этих данных»; no Chronicle verdict comes from this file.
"""
import datetime as dt
import glob
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))
from ev import load_tape  # noqa: E402

LAT, LIFE, HOLD, K_TAKE = 4, 2_000, 300_000, 1.0
DEPTHS = (("1 tick", 0.0), ("≥ 1 bps", 1.0), ("≥ 2 bps", 2.0))
POS, MAKER, TAKER = 2500.0, 1.4, 3.5
CLS3 = (("< 50 ms", 0, 50), ("50–250 ms", 50, 250), ("> 250 ms", 250, 10 ** 9))
CLS4 = (("< 50 ms", 0, 50), ("50–250 ms", 50, 250), ("250 ms – 1 s", 250, 1000), ("> 1 s", 1000, 10 ** 9))
DAY = 86_400_000
NB = 2000
TZ = 4 * 3_600_000


def ms_gmt4(y, m, d):
    return int(dt.datetime(y, m, d, tzinfo=dt.timezone.utc).timestamp() * 1000) - TZ


P0, P1 = ms_gmt4(2026, 7, 1), ms_gmt4(2026, 12, 7)
ENG_REF = {"n": 29550, "net": 11.0, "cls": (15075, 17.9, 6441, 8.0, 5127, -2.0, 2907, 5.0)}


def fill_exit(t, q, pstar, tick, tl, grid_q, t0, depth_bps):
    """→ (t_e − t0 or −1, kind 1 take / 4 time / 0 none, gross bps, off ms from the fill to the exit).
    The limit price is the engine's (v2.trade): q[i0], i0 = the FIRST print at / after t0 (the first print of the burst's millisecond), NOT the trigger print P* of the event
    pass — they differ when the burst sweeps several prices inside one ms (found while building this gate; run2's «burst price» = the first print of the ms)."""
    i0 = int(np.searchsorted(t, t0, "left"))
    pstar = int(q[i0])
    j = int(np.searchsorted(t, t0 + LAT, "left"))
    j2 = int(np.searchsorted(t, t0 + LAT + LIFE, "left"))
    dep = max(float(tick), float(np.ceil(depth_bps * abs(pstar) / 1e4))) if depth_bps > 0 else float(tick)
    hit = np.flatnonzero(q[j:j2] <= pstar - dep)
    if not len(hit):
        return -1, 0, np.nan, 0
    k = j + int(hit[0])
    t_e = int(t[k])
    if tl <= pstar:
        return t_e - t0, 0, np.nan, 0
    ea = abs(pstar)
    jt = int(np.searchsorted(t, t_e + 5, "right"))
    je = int(np.searchsorted(t, t_e + HOLD, "left"))
    h = np.flatnonzero(q[jt:je] >= tl + tick)
    if len(h):
        return t_e - t0, 1, (tl - pstar) / ea * 1e4, int(t[jt + int(h[0])] - t_e)
    s = min(max(int(np.ceil((t_e + HOLD - t0) / 1000.0)) - 1, 0), len(grid_q) - 1)
    return t_e - t0, 4, (grid_q[s] - pstar) / ea * 1e4, int((s + 1) * 1000 + t0 - t_e)


COLS = ["src", "t0", "d", "tick_bps"] + [f"{n}_{c}" for n in ("a", "b", "c") for c in ("tf", "kind", "g", "off")] + ["e_tf", "e_kind", "e_g", "e_off"]


def coin(sym, ev_dir, out2_dir):
    z = {k: v for k, v in np.load(f"{ev_dir}/{sym}.npz").items() if k != "lost"}      # NpzFile re-decompresses on every access: materialise once
    base = (z["row"] == 1) & (z["lat"] == 4) & (z["tape"] >= 0)
    burst = base & (z["src"] == 1) & (z["xi"] == 2)
    pool = base & (z["src"] == 2) & (z["dprev"][:, 1] > 10_000)
    ix = np.flatnonzero(burst | pool)
    if not len(ix):
        return None
    T = load_tape(f"{ev_dir}/tape/{sym}.npz")
    eo = {k: v for k, v in np.load(f"{out2_dir}/{sym}.npz").items() if k in ("src", "zx", "ent", "t0", "d", "t_e", "kind", "g", "off")}
    mo = np.flatnonzero((eo["src"] == 1) & (eo["zx"] == 2) & (eo["ent"] == 3))
    eng = {(int(eo["t0"][i]), int(eo["d"][i])): i for i in mo}
    out = []
    for r in ix:
        ti = int(z["tape"][r])
        src = int(z["src"][r])
        if int(T["ev_src"][ti]) != src:
            continue
        nb, l60 = float(z["natr"][r]), float(z["l60"][r])
        if not (np.isfinite(nb) and np.isfinite(l60)):
            continue
        t, q, _u = T["prints"](ti)
        gq, _go, _ge = T["grid"](ti)
        pstar, d, tick, t0 = int(T["ev_pstar"][ti]), int(T["ev_d"][ti]), int(T["ev_g"][ti]), int(T["ev_t0"][ti])
        lq = d * abs(l60)                  # the engine: lq_abs = round(|L60|), lq = lq_abs · d (l60 of the ev record is in q-space, i.e. already signed)
        tl = float(np.ceil((lq + abs(lq) * K_TAKE * nb / 1e4) / tick) * tick)
        row = [src, t0, d, tick / abs(pstar) * 1e4]
        for _nm, db in DEPTHS:
            tf, kind, g, off = fill_exit(t, q, pstar, tick, tl, gq, t0, db)
            row += [tf, kind, g, off]
        e = eng.get((t0, d)) if src == 1 else None
        row += [eo["t_e"][e] - t0 if e is not None else -1, eo["kind"][e, 3] if e is not None else -9,
                eo["g"][e, 3] if e is not None else np.nan, eo["off"][e, 3] if e is not None else 0]
        out.append(row)
    return np.array(out, np.float64) if out else None


def sequence(coin_id, t_e, off, ok):
    """One position per coin: a trade is taken if its entry is at / after the previous taken exit of the coin (the read.py rule)."""
    ix = np.flatnonzero(ok)
    ix = ix[np.lexsort((t_e[ix], coin_id[ix]))]
    keep = np.zeros(len(ok), bool)
    lc, lx = -1, -1
    for i in ix:
        if coin_id[i] != lc:
            lc, lx = coin_id[i], -1
        if t_e[i] >= lx:
            keep[i] = True
            lx = t_e[i] + off[i]
    return keep


def net_of(kind, g):
    return g - MAKER - np.where(kind == 1, MAKER, TAKER)


def boot(v, day, rng):
    if len(v) == 0:
        return np.nan, np.nan, np.nan
    u, inv = np.unique(day, return_inverse=True)
    s = np.bincount(inv, v, len(u))
    c = np.bincount(inv, None, len(u))
    pick = rng.integers(0, len(u), (NB, len(u)))
    b = s[pick].sum(1) / np.maximum(c[pick].sum(1), 1)
    return float(v.mean()), float(np.percentile(b, 2.5)), float(np.percentile(b, 97.5))


def boot_diff(vb, db, vp, dp, rng):
    """Burst − pool mean difference, day-cluster bootstrap over the union of days (both resampled by the same days)."""
    if len(vb) == 0 or len(vp) == 0:
        return np.nan, np.nan, np.nan
    u = np.unique(np.concatenate([db, dp]))
    ib, ip = np.searchsorted(u, db), np.searchsorted(u, dp)
    sb, cb = np.bincount(ib, vb, len(u)), np.bincount(ib, None, len(u))
    sp, cp = np.bincount(ip, vp, len(u)), np.bincount(ip, None, len(u))
    pick = rng.integers(0, len(u), (NB, len(u)))
    b = sb[pick].sum(1) / np.maximum(cb[pick].sum(1), 1) - sp[pick].sum(1) / np.maximum(cp[pick].sum(1), 1)
    return float(vb.mean() - vp.mean()), float(np.percentile(b, 2.5)), float(np.percentile(b, 97.5))


def cell(v, day, rng):
    mu, lo, hi = boot(v, day, rng)
    return f"**{mu:+.1f}** [{lo:+.1f}; {hi:+.1f}]" if len(v) else "—"


def line(label, v, day, kind, rng):
    if len(v) == 0:
        return f"| {label} | 0 | — | — | — | — | — |"
    return (f"| {label} | {len(v)} | {v.sum() * POS / 1e4:+,.0f} | {cell(v, day, rng)} | {100 * (v > 0).mean():.0f} | {100 * (kind == 1).mean():.0f} | "
            f"{v.mean() - (TAKER - MAKER):+.1f} |")


def month_key(t0):
    return (t0 + TZ).astype("datetime64[ms]").astype("datetime64[M]").astype(np.int64)      # calendar month GMT+4


def main(ev_dir, out2_dir, dst, cd="/data/tk979/tk977-cd.txt", cache="/data/tk979/limfill.npz"):
    rng = np.random.default_rng(979)
    if cache and os.path.exists(cache):
        zz = np.load(cache, allow_pickle=True)
        D, syms, cid = zz["D"], list(zz["syms"]), zz["cid"]
    else:
        syms = sorted(os.path.basename(p)[:-4] for p in glob.glob(f"{ev_dir}/*.npz"))
        parts, cids = [], []
        for ci, s in enumerate(syms):
            r = coin(s, ev_dir, out2_dir)
            if r is not None:
                parts.append(r)
                cids.append(np.full(len(r), ci, np.int32))
            if ci % 25 == 0:
                print(f"{ci}/{len(syms)} {s}", flush=True)
        D, cid = np.concatenate(parts), np.concatenate(cids)
        if cache:
            np.savez(cache, D=D, cid=cid, syms=np.array(syms))
    c = {n: D[:, i] for i, n in enumerate(COLS)}
    excl = set()
    if os.path.exists(cd):
        for ln in open(cd).read().split():
            s_, d_ = ln.split("/")
            excl.add((s_, (dt.date.fromisoformat(d_) - dt.date(1970, 1, 1)).days))
    sa = np.array(syms)
    t0 = c["t0"].astype(np.int64)
    fresh = np.array([(s_, int(t // DAY)) not in excl for s_, t in zip(sa[cid], t0)])
    day = ((t0 + TZ) // DAY).astype(np.int64)
    isb, isp = c["src"] == 1, c["src"] == 2
    per = (t0 >= P0) & (t0 < P1)
    pre = t0 < P0
    out = ["# TK-979 post-hoc: the limit-4-ms «лид» split by through-depth of the fill print and by time to the fill (event tape)\n",
           "Descriptive, **найдено на этих данных** (the lead is the best of 95, post-hoc); not a verdict; the tape fill is a model (no queue, no book); a deeper through-depth is a "
           "CONSERVATIVE BOUND, not the truth (the qualifying print is below the fill price by construction). Method, rebuilt exit, tolerances: header of `tools/p42/tk979/limfill.py`.\n",
           f"Bursts (full trigger X* = 12 500 $, fresh): {int((isb & fresh).sum())} of {int(isb.sum())} in the tape; pool moments (no burst in the last 10 s, same coins, tape sample): "
           f"{int((isp & fresh).sum())} of {int(isp.sum())}; coins {len(np.unique(cid))}. Exit = the lead cell «time only» (maker take at L(60) + 1 NATR, else market at 5 min, no stop), "
           "rebuilt from the tape; net = gross − 1,4 (maker in) − (1,4 take / 3,5 market). Day-cluster bootstrap (GMT+4 day), 2 000 draws.\n"]
    # ---------------- P1 gate
    a_tf, a_kind, a_g, a_off = c["a_tf"], c["a_kind"], c["a_g"], c["a_off"]
    e_tf, e_kind, e_g, e_off = c["e_tf"], c["e_kind"], c["e_g"], c["e_off"]
    mine = fresh & isb & (a_tf >= 0)
    eng = fresh & isb & (e_tf >= 0)
    both = mine & eng
    ok = []
    out.append("## P1 identity gate — rule «1 tick» against the run2 records (limit 4 ms, cell «time only»), same fresh bursts, all days\n")
    r_n = abs(int(mine.sum()) - int(eng.sum())) / max(int(eng.sum()), 1)
    ok.append(r_n <= 0.01)
    out.append(f"- filled bursts: rebuilt {int(mine.sum())}, engine {int(eng.sum())}, common {int(both.sum())}; |Δn| {100 * r_n:.2f} % (tolerance 1 %) → **{'ok' if ok[-1] else 'FAIL'}**")
    same_t = float((a_tf[both] == e_tf[both]).mean()) if both.any() else 0.0
    ok.append(same_t >= 0.99)
    out.append(f"- fill time identical on {100 * same_t:.2f} % of the common fills (tolerance ≥ 99 %) → **{'ok' if ok[-1] else 'FAIL'}**")
    same_k = float((a_kind[both] == e_kind[both]).mean()) if both.any() else 0.0
    ok.append(same_k >= 0.99)
    out.append(f"- kind (take / time) identical on {100 * same_k:.2f} % (tolerance ≥ 99 %) → **{'ok' if ok[-1] else 'FAIL'}**")
    mt = both & (a_kind == 1) & (e_kind == 1)
    tk_same = float((np.abs(a_g[mt] - e_g[mt]) < 0.01).mean()) if mt.any() else 0.0
    ok.append(tk_same >= 0.99)
    out.append(f"- take gross identical (|Δ| < 0,01 bps) on {100 * tk_same:.2f} % of {int(mt.sum())} common takes (tolerance ≥ 99 %) → **{'ok' if ok[-1] else 'FAIL'}**")
    mx = both & (a_kind == 4) & (e_kind == 4)
    if mx.any():
        dd = a_g[mx] - e_g[mx]
        out.append(f"- time exits (grid approximation), n {int(mx.sum())}: mean Δ gross rebuilt − engine {np.nanmean(dd):+.2f} bps, median {np.nanmedian(dd):+.2f}, sd {np.nanstd(dd):.1f} (info; tested through the net rows below)")
    kE = sequence(cid, t0 + np.where(eng, e_tf, 0), e_off, eng & (e_kind > 0))
    kM = sequence(cid, t0 + np.where(mine, a_tf, 0), a_off, mine & (a_kind > 0))
    nE, nM = net_of(e_kind, e_g), net_of(a_kind, a_g)
    out.append("")
    out.append("| stream (one position per coin, all days) | trades | Σ net $ | net bps [95 %] | of 100 net > 0 | of 100 take | taker-fee entry variant, bps |")
    out.append("|---|---|---|---|---|---|---|")
    out.append(line("engine records, all fills (4-ms read: 29 550 · +81 470 · +11,0)", nE[kE], day[kE], e_kind[kE], rng))
    out.append(line("rebuilt, all fills", nM[kM], day[kM], a_kind[kM], rng))
    nn_ok = abs(int(kM.sum()) - int(kE.sum())) / max(int(kE.sum()), 1) <= 0.02
    mu_ok = abs(nM[kM].mean() - nE[kE].mean()) <= 1.0
    ok += [nn_ok, mu_ok]
    out.append(f"\n- sequenced trades |Δn| {100 * abs(int(kM.sum()) - int(kE.sum())) / max(int(kE.sum()), 1):.2f} % (tolerance 2 %) → **{'ok' if nn_ok else 'FAIL'}**; "
               f"net bps Δ {nM[kM].mean() - nE[kE].mean():+.2f} (tolerance 1,0) → **{'ok' if mu_ok else 'FAIL'}**\n")
    out.append("| class (time from the burst print to the fill) | engine trades | engine net bps | rebuilt trades | rebuilt net bps | Δ bps (tolerance 1,5) |")
    out.append("|---|---|---|---|---|---|")
    for nm, lo, hi in CLS4:
        mE = kE & (e_tf >= lo) & (e_tf < hi)
        mM = kM & (a_tf >= lo) & (a_tf < hi)
        dlt = nM[mM].mean() - nE[mE].mean() if mE.any() and mM.any() else np.nan
        ok.append(bool(np.isfinite(dlt) and abs(dlt) <= 1.5))
        out.append(f"| {nm} | {int(mE.sum())} | {nE[mE].mean():+.1f} | {int(mM.sum())} | {nM[mM].mean():+.1f} | {dlt:+.2f} → **{'ok' if ok[-1] else 'FAIL'}** |")
    gate = all(ok)
    out.append(f"\n**Gate: {'PASS' if gate else 'FAIL — the script stops here (P1: a mismatch = stop); no depth row is printed.'}**\n")
    if not gate:
        open(dst, "w").write("\n".join(out) + "\n")
        print("\n".join(out), flush=True)
        return 1
    # ---------------- P2 / P4 / P5: the 9 rows
    def block(title, pmask):
        out.append(f"## {title}\n")
        for ri, (rn, _db) in enumerate(DEPTHS):
            p = "abc"[ri]
            tf, kind, g = c[f"{p}_tf"], c[f"{p}_kind"], c[f"{p}_g"]
            fb = fresh & isb & pmask
            fp = fresh & isp & pmask
            n_ord, n_ordp = int(fb.sum()), int(fp.sum())
            okb = fb & (tf >= 0) & (kind > 0)
            okp = fp & (tf >= 0) & (kind > 0)
            net = net_of(kind, g)
            out.append(f"### Fill rule: print through the limit by {rn} — orders: bursts {n_ord}, pool moments {n_ordp}; filled with a trade: bursts {int(okb.sum())} ({100 * okb.sum() / max(n_ord, 1):.0f} %), pool {int(okp.sum())} ({100 * okp.sum() / max(n_ordp, 1):.0f} %)\n")
            out.append("| time to fill | burst fills | Σ net $ | burst net bps [95 %] | of 100 net > 0 | taker-fee entry variant | pool fills · net bps [95 %] | burst − pool [95 %] | months > 0 of N (burst) | Σ $ without the best coin / best day |")
            out.append("|---|---|---|---|---|---|---|---|---|---|")
            for nm, lo, hi in CLS3 + (("all fills (reference)", 0, 10 ** 9),):
                mb = okb & (tf >= lo) & (tf < hi)
                mp = okp & (tf >= lo) & (tf < hi)
                if not mb.any():
                    out.append(f"| {nm} | 0 | — | — | — | — | — | — | — | — |")
                    continue
                v, dv = net[mb], day[mb]
                sd = v * POS / 1e4
                mon = month_key(t0[mb])
                msum = np.bincount(mon - mon.min(), sd)
                mcnt = np.bincount(mon - mon.min())
                nm_pos, nm_all = int(((msum > 0) & (mcnt > 0)).sum()), int((mcnt > 0).sum())
                cs = np.bincount(cid[mb], sd)
                ds = np.bincount(dv - dv.min(), sd)
                dd = boot_diff(v, dv, net[mp], day[mp], rng)
                out.append(f"| {nm} | {int(mb.sum())} | {sd.sum():+,.0f} | {cell(v, dv, rng)} | {100 * (v > 0).mean():.0f} | {v.mean() - (TAKER - MAKER):+.1f} | "
                           f"{int(mp.sum())} · {cell(net[mp], day[mp], rng)} | {dd[0]:+.1f} [{dd[1]:+.1f}; {dd[2]:+.1f}] | {nm_pos} of {nm_all} | "
                           f"{sd.sum() - cs.max():+,.0f} / {sd.sum() - ds.max():+,.0f} |")
            out.append("")
    block("Read period 01.07 – 06.12.2026 GMT+4 (the counted period; 9 rows = 3 fill rules × 3 time classes; every filled burst / pool moment a sample, no one-position)", per)
    block("Context: before 01.07.2026 (does not count; «найдено на этих данных»)", pre)
    out.append("Count of rows: 9 (3 depth rules × 3 time classes) per period, 18 with the context; the «all fills» line is a reference, not a row. "
               "Reading rule (P3): a depth row ≤ 0 = «the lead does not survive the conservative fill» (lead label unchanged, no «не работает» of the passive entry); "
               "a ≥ 1 bps row at ≥ 50 ms above zero with the lower bound > 0 = «лид» for the book run, never «кандидат».")
    open(dst, "w").write("\n".join(out) + "\n")
    print("\n".join(out), flush=True)
    return 0


if __name__ == "__main__":
    a = sys.argv
    sys.exit(main(a[1], a[2], a[3], *a[4:6]))
