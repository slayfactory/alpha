#!/usr/bin/env python3
"""TK-975 V2b critic (descriptive, post-hoc): re-run of the V2b events with (a) no look-ahead drop of quiet tails (span + 600 s slack,
flag std_drop = the executor's span would have dropped the event), (b) E250 entry beside E5, (c) level-age ladder 7 / 14 / 30 / 60 / 90
days, any speed stored (speed and busy rule applied in the analysis), (d) grid past the V2b edges: take 50…500 bps / none, stop none /
150 / 300, tau 900 s … 4 h.   python3 ev2.py <SYM> <rankpit.csv> <ev_dir> <out_dir>"""
import datetime as dt
import sys

import numpy as np

sys.path.insert(0, "/data/tk-975/code/tools/p42/tk975")
import tk975 as T  # noqa: E402

T.OS = [50, 100, 200, 300, 500, 5000]
T.SS = [0, 150, 300]
T.TAUS = [900, 1800, 3600, 7200, 14400]
T.SARR = np.array(T.SS, np.float64)
T.TARR = np.array(T.TAUS, np.int64)
T.CELLS = [(o, s, tau) for o in T.OS for s in T.SS for tau in T.TAUS]
T.NC = len(T.CELLS)
T.ENTRIES = ["E5", "E250"]
STD_SPAN = 60_000 + 10_000 + 1_800_000 + 20_000
T.SPAN_MS = 60_000 + 10_000 + 14_400_000 + 600_000
XW = [(10_080, 1_440), (20_160, 2_880), (43_200, 4_320), (86_400, 4_320), (129_600, 4_320)]   # li 0..4; li 5 = R38
RAND_CAP = 80


def main(sym, rankpit, evdir, out):
    ranks = T.rank_months(rankpit, sym)
    a = np.load(f"{evdir}/{sym}.npz")
    rng = np.random.default_rng(975 + sum(map(ord, sym)))
    jobs = []
    z10 = (a["z"] == 10) & (a["rank"] <= 100)
    for li, thr in ((None, 23.0), (5, 38.0)):          # the same draw as V2 / V2b
        idx = np.nonzero(z10 & (a["di"] == 3) & (a["m60"] <= thr))[0]
        if len(idx) > RAND_CAP:
            idx = np.sort(rng.choice(idx, RAND_CAP, replace=False))
        if li is not None:
            for i in idx:
                jobs.append((int(a["t0"][i]), li, int(a["d"][i]), int(a["px"][i])))
    m0, o, h, l, ok = T.load_bars(sym, d0=dt.date(2025, 8, 1))
    m_lo, m_hi = T.aday(T.EV0) * T.D - m0, (T.aday(T.EV1) + 1) * T.D - m0
    for k, (w, age) in enumerate(XW):
        x = T.x_events(o, h, l, ok, m_lo, m_hi, w, age)
        for m, d, px, _ in x[10]:
            ms = (m0 + m) * 60_000
            if ranks.get(T.ym_of_ms(ms), 999) <= 100:
                jobs.append((ms, k, d, px))
    jobs.sort()
    tk = T.Ticks(sym)
    rows, lost = [], {}
    for t, li, d, px in jobs:
        t_min = t // 60_000 * 60_000
        r = T.run_event(tk, t_min, d, px, 10)
        if isinstance(r, str) or r["E5"] is None:
            key = f"{li}:{r if isinstance(r, str) else 'noentry'}"
            lost[key] = lost.get(key, 0) + 1
            continue
        e, e2 = r["E5"], r["E250"]
        v = tk.span(e["t_e"] + 1_800_000, t_min + STD_SPAN)
        std_drop = -1 if v is None else int(len(v[0]) == 0)
        z = np.zeros(T.NC)
        rows.append(dict(li=li, d=d, t0=r["t0"], m60=r["m60"], dist0=r["dist0"], px=px, rank=ranks.get(T.ym_of_ms(r["t0"]), 999),
                         std_drop=std_drop, te=e["t_e"], e=e["e"], kind=e["kind"], g=e["g"], g250=e["g250"], off=e["off"],
                         te2=e2["t_e"] if e2 else -1, e2=e2["e"] if e2 else -1,
                         kind2=e2["kind"] if e2 else np.full(T.NC, -1, np.int8), g2=e2["g"] if e2 else z, off2=e2["off"] if e2 else z.astype(np.int64)))
    n = len(rows)
    keys = list(rows[0].keys()) if n else []
    arr = {k: np.array([r[k] for r in rows]) for k in keys}
    np.savez_compressed(f"{out}/{sym}.npz", sym=np.array(sym), **arr)
    print(sym, n, lost, flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:5])
