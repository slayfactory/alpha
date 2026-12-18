#!/usr/bin/env python3
"""TK-1125 R1 · trades-app layer wk-r1: what the page draws for an EVENT-CLOCK layer (owner: «когда графяики починятся?»; verifier: the page drew the 1-s grid centre and the grid ladder, equal to the stored centre on 0 of 8 532 fills).

No engine rerun. The window of a fill is rebuilt from the same tape slice, the same selector mask and the same kernels the R1 run used (`wick_r1_kernel.centre_sigma` with tau 5 s, `wick_r1_kernel.place_pass` with H 8 s; `wick_r1.coin_job` is the model):
  - the CENTRE: the value c[i] at every print i (the centre at the instant t_i, updated on every print, memory tau = 5 s), kept as KNOTS: a print is kept when its centre differs from the last kept one by >= tick / 16, the print before a kept one is kept,
    the placement prints of the window and the entry / exit prints are always kept; so the drawn line is within tick / 8 of the engine's centre at every print and EXACT (to the stored quantum tick / 32 / 2) at every placement print. Times are ms, values are integers in steps of tick / 32 (`ctr` = {t0, u, c: first value, then differences, t: first 0, then ms differences});
  - the RUNGS: the placements of the window, one per gate-on print (the print's time, the 10 buy and 10 sell levels in whole ticks, -1 = no level), each held from print + 4 ms for 8 s (`bd` kind `P`); the placement of the fill is marked (`fp`) and its rung (side, multiple) is drawn thick.
Checks (per fill, counted in check.json): the placement of the fill is found (print time + 4 ms <= entry < end of the order), the recomputed centre at the placement print equals the stored `centre` (exact floats, and from the stored integers = what the page draws), the recomputed level of the fill's rung equals the stored `level` (exact, from the stored integers, within one tick).
The thin step 1/16 tick is mine: the page needs a line, not 10^5 points a fill."""
import numba
import numpy as np

TAU_MS = 5000.0                                              # the memory of the layer's cell (tau 5 s / H 8 s)
HOLD_MS = 8000.0
THIN_FRAC = 1.0 / 16.0                                       # of a tick: a print whose centre moved less than this since the last kept knot is not stored


@numba.njit(cache=True)
def thin_knots(c, a, b, eps, force):
    """The indices of the kept knots of c[a:b] (strictly increasing): the ends, every forced print (force[i - a]), every print whose c differs from the last kept one by >= eps, and the print before each kept one.
    Every skipped print is within eps of the last kept value; the chord of two kept knots is within 2 eps of every skipped print between them."""
    out = np.empty(b - a, np.int64)
    n = 0
    last = -1
    lastv = 0.0
    for i in range(a, b):
        keep = (i == a) or (i == b - 1) or force[i - a] or abs(c[i] - lastv) >= eps
        if keep:
            if i > a and last != i - 1:
                out[n] = i - 1
                n += 1
            out[n] = i
            n += 1
            last = i
            lastv = c[i]
    return out[:n].copy()


def load_inputs(attrs_path, events_path, watch_path, srcd, syms):
    """-> ({sym: (attrs rows A, events ev, rank row)}, {(coin index, D ms): wend ms}, {sym: coin index}) as `wick_r1.stage_run` builds them (the windows of frozen.npz / skipped.npz of the source dir `srcd`)."""
    import levers as lv
    from coin_fit import AI
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    cid = {str(s): i for i, s in enumerate(asyms)}
    fz = np.load(f"{srcd}/frozen.npz")["Wf"]
    sk = np.load(f"{srcd}/skipped.npz")["Wf"]
    wend = {}
    for W in (fz, sk):
        for r in W:
            wend[(int(r[1]), int(round(r[2])))] = float(r[3])
    inp = {}
    for sym in syms:
        c = cid.get(sym)
        if c is None:
            continue
        A = M[M[:, AI["coin"]] == c]
        g = df[df["sym"] == sym].sort_values("tx_ms")
        ev = dict(tk=((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64), tx=g["tx_ms"].to_numpy().astype(np.int64), half=g["half_s"].to_numpy().astype(np.float64), side=g["side"].to_numpy().astype(np.int64))
        order = np.argsort(ev["tk"], kind="stable")
        ev = {k: v[order] for k, v in ev.items()}
        inp[sym] = (A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16))
    return inp, wend, cid


def warm_up():
    """Compile the kernels in the parent before the pool forks (one numba cache)."""
    import wick_r1 as r1
    import wick_r1_kernel as rk
    rng = np.random.default_rng(1)
    n = 6000
    t = np.cumsum(rng.integers(1, 400, n)).astype(np.float64) + 1.79e12
    p = 100.0 + np.cumsum(rng.normal(0, 0.02, n))
    c, sg = rk.centre_sigma(t, p, TAU_MS, rk.CLIP, rk.SIG_WIN, rk.SIG_WARM, rk.SIG_FLOOR)
    pl = r1.alloc_pl(100, len(r1.LAD))
    rk.place_pass(t, p, c, sg, n // 2, n - 100, np.ones(n - 100 - n // 2, np.int8), HOLD_MS, r1.LAT, rk.GATE_K, r1.LAD, 0.01, 1.0, rk.RANGE_WIN, rk.LEG_WIN, *pl)
    thin_knots(c, 0, 100, 0.01, np.zeros(100, np.bool_))


def window_events(tape, inp, D, wend):
    """The event-clock window of one coin as the R1 run built it (`wick_r1.coin_job`): the centre at every print and the placements of the best cell (tau 5 s, H 8 s). -> dict or None (no tape / no placement).
    inp = (A, ev, rank_c) of the coin; tape = wick_only.Tape(sym)."""
    import coin_fit as cf
    import levers as lv
    import wick_burst as wb
    import wick_only as wo
    import wick_r1 as r1
    import wick_r1_kernel as rk
    from coin_fit import AI, WARM, known_mask, tick_of
    A, ev, rank_c = inp
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    D, wend = float(D), float(wend)
    kn = known_mask(t_last, D)
    t, pe8, _nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
    if not ok or len(t) < 1000:
        return None
    p = pe8.astype(np.float64) / 1e8
    t = np.asarray(t, dtype=np.float64)
    i0 = int(np.searchsorted(t, D, side="left"))
    i1 = int(np.searchsorted(t, wend, side="right"))
    tick = tick_of(pe8[i0:])
    predA = lv.predict_class(cls, t_last, D)[0] == 0
    dfl = float(wb.coin_floor(depth[kn]))
    sel = lv.gate_masks(t[i0:i1].astype(np.int64), tk, retk, retflag, rank_c, lv.SELECTORS[wo.MAIN_SEL], predA).astype(np.int8)
    c, sg = rk.centre_sigma(t, p, TAU_MS, rk.CLIP, rk.SIG_WIN, rk.SIG_WARM, rk.SIG_FLOOR)
    nr = len(r1.LAD)
    cap = 20_000
    while True:
        pl = r1.alloc_pl(cap, nr)
        npl = rk.place_pass(t, p, c, sg, i0, i1, sel, HOLD_MS, r1.LAT, rk.GATE_K, r1.LAD, tick, dfl, rk.RANGE_WIN, rk.LEG_WIN, *pl)
        if npl >= 0:
            break
        cap *= 4
        if cap > 8_000_000:
            raise RuntimeError("placement buffer overflow")
    pl_i, _ja, pl_te, _mn, _mx, pl_lvl, pl_cen, pl_sig, pl_unit = pl
    return dict(t=t, c=c, tick=float(tick), fl=dfl, nr=nr, lad=np.asarray(r1.LAD, dtype=np.float64), lat=float(r1.LAT), npl=int(npl), pl_i=pl_i[:npl].copy(), tp=t[pl_i[:npl]].copy(), te=pl_te[:npl].copy(),
                lvl=pl_lvl[:npl].copy(), cen=pl_cen[:npl].copy(), sig=pl_sig[:npl].copy(), unit=pl_unit[:npl].copy())


def centre_label():
    return ("Живой центр R1 — по событиям, не по секундной сетке: обновляется на каждой печати, память 5 с (центр стремится к последней печати, один шаг не больше 4 σ); выход стоит на нём же. "
            "Линия идёт через значения центра на печатях; печати, на которых центр сдвинулся меньше чем на 1/16 тика, слиты в один отрезок (линия отличается от центра движка не больше чем на 1/8 тика), "
            "а на печати, открывшей ворота, центр точный — он равен записанному у сделки.")


def band_label(fl):
    return (f"Ступени R1 — по событиям, не по секундной сетке: на каждой печати, открывшей ворота (диапазон за последнюю секунду ≥ 1,5 σ, отбор монет включён), ставится лестница из 10 уровней в каждую сторону "
            f"(с задержкой 4 мс, на 8 с): покупка — на j × V₁₀ ниже минимума последних 10 с, продажа — на j × V₁₀ выше максимума (V₁₀ — самый быстрый 1-с диапазон за 10 с), j = 0,5 … 16; "
            f"уровня нет, если он ближе к центру, чем граница монеты {fl:.1f} σ, или цена уже за ним. Каждая лестница — отрезки от своей печати до конца 8 с; следующая — не раньше чем через 8 с.")


def fill_overlay(W, f, tick_e8, pre_ms, post_ms, q):
    """The `ctr` and `bd` of one fill of the layer and its checks. W = `window_events`; f = dict(sd, t_in, t_out, centre, level, mult); tick_e8 = the minute-bar price step of the file (the unit of the centre is tick_e8 / 1e8 / q).
    -> (ctr dict or None, bd dict or None, chk dict of 0/1 and counts)."""
    t, c, tick, nr = W["t"], W["c"], W["tick"], W["nr"]
    chk = dict(found=0, cen_exact=0, cen_page=0, lvl_exact=0, lvl_page=0, lvl_near=0, n_knots=0, n_pl=0, ent_print=0)
    t_in, t_out = float(f["t_in"]), float(f["t_out"])
    a = int(np.searchsorted(t, t_in - pre_ms, side="left"))
    b = int(np.searchsorted(t, t_out + post_ms, side="right"))
    if b - a < 2:
        return None, None, chk
    sd = 1 if f["sd"] > 0 else -1
    r = int(np.argmin(np.abs(W["lad"] - float(f["mult"]))))
    key = r if sd > 0 else nr + r
    k = int(np.searchsorted(W["tp"] + W["lat"], t_in, side="right")) - 1
    found = 0 <= k < W["npl"] and t_in < W["te"][k] and abs(W["lad"][r] - float(f["mult"])) < 1e-9
    ie = int(np.searchsorted(t, t_in, side="left"))
    chk["ent_print"] = int(ie < len(t) and t[ie] == t_in)
    force = np.zeros(b - a, np.bool_)
    for idx in (ie, int(np.searchsorted(t, t_out, side="left"))):
        if a <= idx < b:
            force[idx - a] = True
    inwin = (W["pl_i"] >= a) & (W["pl_i"] < b)
    force[W["pl_i"][inwin] - a] = True
    keep = thin_knots(c, a, b, THIN_FRAC * tick, force)
    u = max(tick_e8, 1) / 1e8 / q
    qv = np.rint(c[keep] / u).astype(np.int64)
    kt = t[keep].astype(np.int64)
    chk["n_knots"] = len(keep)
    ctr = dict(t0=int(kt[0]), u=u, c=np.concatenate([qv[:1], np.diff(qv)]).tolist(), t=np.concatenate([[0], np.diff(kt)]).tolist(), lab=centre_label())
    t_lo, t_hi = t_in - pre_ms, t_out + post_ms
    sel = np.flatnonzero((W["te"] > t_lo) & (W["tp"] < t_hi))
    if not len(sel):
        return ctr, None, chk
    chk["n_pl"] = len(sel)
    tp = W["tp"][sel].astype(np.int64)
    L = W["lvl"][sel]
    with np.errstate(invalid="ignore"):
        Li = np.where(np.isfinite(L), np.rint(L / tick), -1).astype(np.int64)
    fp = int(np.flatnonzero(sel == k)[0]) if found and k in sel else -1
    bd = dict(k="P", t0=int(tp[0]), n=len(sel), u=tick, tk=tick, fl=W["fl"], nr=int(nr), lat=int(W["lat"]), hd=int(HOLD_MS), m=[float(x) for x in W["lad"]], fm=float(f["mult"]), fs=sd, fp=fp,
              pt=np.concatenate([[0], np.diff(tp)]).tolist(), lv=Li.ravel().tolist(), lab=band_label(W["fl"]))
    if found and fp >= 0:
        chk["found"] = 1
        tol_c = 1e-9 * abs(f["centre"])
        chk["cen_exact"] = int(abs(float(W["cen"][k]) - float(f["centre"])) <= tol_c)
        pos = np.flatnonzero(keep == W["pl_i"][k])
        if len(pos):
            pv = float(qv[pos[0]]) * u                              # what the page draws at the placement print
            chk["cen_page"] = int(kt[pos[0]] == int(W["tp"][k]) and abs(pv - float(f["centre"])) <= u / 2 * (1 + 1e-9) + tol_c)
        lv = float(f["level"])
        Lx = float(W["lvl"][k, key])
        chk["lvl_exact"] = int(Lx == Lx and abs(Lx - lv) <= 1e-6 * tick)
        Lq = float(Li[fp, key]) * tick if Li[fp, key] >= 0 else float("nan")
        chk["lvl_page"] = int(Lq == Lq and abs(Lq - lv) <= 1e-6 * tick)
        chk["lvl_near"] = int(Lq == Lq and abs(Lq - lv) <= tick * (1 + 1e-6))
    return ctr, bd, chk


def decode_ctr(ctr):
    """The arrays the page works with (lib/bars.ts decodeCentre): (knot times ms, values)."""
    v = np.cumsum(np.asarray(ctr["c"], dtype=np.int64)) * ctr["u"]
    tt = ctr["t0"] + np.cumsum(np.asarray(ctr["t"], dtype=np.int64))
    return tt, v


def decode_band(bd):
    """(placement times ms, levels (n, 2 nr) with NaN for none) as lib/bands.ts decodeBand does for kind P."""
    pt = bd["t0"] + np.cumsum(np.asarray(bd["pt"], dtype=np.int64))
    Li = np.asarray(bd["lv"], dtype=np.int64).reshape(bd["n"], 2 * bd["nr"])
    return pt, np.where(Li >= 0, Li * bd["tk"], np.nan)
