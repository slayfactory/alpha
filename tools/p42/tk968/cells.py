#!/usr/bin/env python3
"""TK-968 Q3: the rows of the ONE engine batch (file `P42_XE`: cell,sym,sig_ms,t_ms; epoch ms; t = the decision moment, the engine adds
`lat` = 4 ms from the graph) and its variants file (PS-1267 / PS-1268 / PS-1271 items 9–11). Base c5n = K5N two lots; `xe` cells on K1 (e2 = 0).

Row cells (one row set may serve two actions — the variant picks the action by its key):
  1…12    skip `xk`: trade model at the signal, label stop / loss × set N / A × top q 5 / 10 / 20 % (θ of the training year)   t = signal − 4
  21…32   stop coming (Q1d), first fire: range W / W ∪ W+ × set N / A × q 2 / 5 / 10 %  → `xx` (exit all) and `x2c` (cut lot 2)       t = τ
  41…52   small coming (Q1d, PS-1271 item 11), same grid → `x2c`                                                                     t = τ
  61…66   eat model first fire after the signal, q 2 %: set T / N / A × owner window W / all → `xe` (K1 whole stake) and `x2` (`x2m=1`)  t = τ
  71…79   SR(k, s) first fire after the signal (k 1 / 2 / 3 × s 0,1 / 0,25 / 0,5) → `xe` and `x2`                                     t = τ
  81…89   stall: SR(k, 0,1) has not fired in (entry, entry + T] → at entry + T; k 1 / 2 / 3 × T 30 / 60 / 180 s → `xx` and `x2c`        t = entry + T
  91…96   adverse: first good frame after the entry with mid ≥ entry price × (1 + d bps); range W / W ∪ W+ × d 10 / 20 / 30 → `xx`, `x2c`  t = τ
  261…290 causal eat cells (amendments 7 / 12): set T / N / A × part W / all × setup rate 5 / 10 / 20 % (261…278), 30 / 50 % (279…290) → `xe` and `x2`  t = τ
  101…189 grid (null machinery of PS-1271 item 9): signal + 5, 10, … 180 s, then 210, 240, … 1 800 s, every trade → `xx`, `x2c`, `xe`, `x2`
Variants: c5n, k5n1, v<key><cell> (key xk / xx / x2c / xe / x2), entry-model cells also at lat 0 / 200 ms (beside).

  python3 cells.py <feature dir> <q dir> <out dir>       (srv; PYTHONPATH = /data/tk968/code/tk955; lib968 next to this file)
"""
import collections
import csv
import datetime as dt
import json
import os
import pickle
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib968 as L  # noqa: E402

C5N = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5 fu=1"
K1 = C5N.replace("e2=0.05", "e2=0")
LAT = 4
POST = 180_000
R_CAUSAL = (5, 10, 20)  # amendment 7 critic FIX 2: setup-level rates, %
R_CAUSAL2 = (30, 50)  # amendment 12 T1(f): rates at and above the eat base rate (cells 279…290)
WARM_SETUPS = 20
W25 = ("y08", "y09", "y10", "y11", "y12")
W26 = ("m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc", "n1", "fwd")
T0 = {"y08": "2025-07-12", "y09": "2025-08-12", "y10": "2025-09-11", "y11": "2025-10-12", "y12": "2025-11-11", "m01": "2025-12-12",
      "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17",
      "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}
GRID = list(range(5_000, 180_001, 5_000)) + list(range(210_000, 1_800_001, 30_000))  # 36 + 53 = 89 delays
SETS2, SETS3 = ("N", "A"), ("T", "N", "A")


def causal_cells():
    """the causal eat cells (cell, set, part, setup rate %): 261…278 = set T / N / A × part W / all × r 5 / 10 / 20 (amendment 7), then 279…290 = the same
    × r 30 / 50 (amendment 12 T1(f)); the first 18 keep their numbers and their order."""
    out = [(261 + si * 6 + pi * 3 + ri, st, part, r) for si, st in enumerate(SETS3) for pi, part in enumerate(("W", "all"))
           for ri, r in enumerate(R_CAUSAL)]
    out += [(279 + si * 4 + pi * 2 + ri, st, part, r) for si, st in enumerate(SETS3) for pi, part in enumerate(("W", "all"))
            for ri, r in enumerate(R_CAUSAL2)]
    return out


def share_note(v):
    """amendment 12 T7 (Fable third pass): trades have frames up to the exit, non-trades up to signal + 3 min, θ comes from the per-setup max over all
    setups → base trades fire above r; stated beside the cell when the base-trade share > 1,5 × the share of all setups (print only)."""
    return " · share > 1,5 × share_all" if v["share"] > 1.5 * v["share_all"] else ""


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def base_trades(ref="/data/tk951"):
    """(sym, signal epoch ms) -> dict(w, entry, exit, px) of the gate reference c5n (byte-equal to the batch's c5n by the gate)."""
    out = {}
    for w in W25 + W26:
        b = ms(T0[w])
        for r in csv.DictReader(open(f"{ref}/{'y25' if w in W25 else 'y26'}/{w}/c5n/short-trades.csv")):
            out[(r["sym"], b + int(r["sig_ms"]))] = dict(w=w, entry=b + int(r["entry_ms"]), exit=b + int(r["exit_ms"]), px=int(r["entry_px_e8"]) / 1e8,
                                                         kind=r["kind"])
    return out


def main(d, qd, outd):
    os.makedirs(outd, exist_ok=True)
    F = L.Frames(d)
    S = F.S
    ix = F.ix
    T = [j for j, r in enumerate(S) if r["ev"] == "trade" and r["src"] == "engine"]
    q1 = pickle.load(open(f"{qd}/q1-fires.pkl", "rb"))
    q2 = pickle.load(open(f"{qd}/q2-fires.pkl", "rb"))
    assert q1["T"] == T and q1["keys"] == [(S[j]["sym"], S[j]["t"]) for j in T], "q1 trade list differs from the feature pass"
    B = base_trades()
    sig = {j: S[j]["t"] for j in range(len(S))}
    sym = {j: S[j]["sym"] for j in range(len(S))}
    miss = [j for j in T if (sym[j], sig[j]) not in B]
    ent = {j: B[(sym[j], sig[j])] for j in T if (sym[j], sig[j]) in B}
    rows, names = [], {}
    seen = set()

    def add(cell, j, t, name, fam):
        k = (cell, j)
        if k in seen:
            raise SystemExit(f"repeated row cell {cell} setup {j}")
        seen.add(k)
        rows.append((cell, sym[j], sig[j], int(t)))
        names.setdefault(cell, dict(name=name, fam=fam))

    # 1…12 skip
    for li, lab in enumerate(("stop", "loss")):
        for si, st in enumerate(SETS2):
            r = q1["skip"][(lab, st)]
            p, th = r["p"], r["th"]
            for qi, q in enumerate((5, 10, 20)):
                c = 1 + li * 6 + si * 3 + qi
                for a, j in enumerate(T):
                    yy = S[j]["yr"]
                    if yy in th and np.isfinite(p[a]) and p[a] >= th[yy][q]:
                        add(c, j, sig[j] - LAT, f"skip · P({lab}) at the signal · set {st} · top {q} %", "skip")
                names.setdefault(c, dict(name=f"skip · P({lab}) at the signal · set {st} · top {q} %", fam="skip"))
    # 21…32 stop coming, 41…52 small coming
    for base, lab in ((21, "stop"), (41, "small")):
        for ri, rng in enumerate(("W", "WW")):
            for si, st in enumerate(SETS2):
                for qi, q in enumerate((2, 5, 10)):
                    c = base + ri * 6 + si * 3 + qi
                    nm = f"{lab} coming · {'W' if rng == 'W' else 'W ∪ W+'} · set {st} · q {q} %"
                    names.setdefault(c, dict(name=nm, fam=f"{lab}-coming"))
                    for yy in ("2025", "2026"):
                        for a, tau in q1["stopfires"][(lab, rng, st, q, yy)].items():
                            add(c, T[a], tau, nm, f"{lab}-coming")
    # 61…66 eat model, 71…79 SR
    for si, st in enumerate(SETS3):
        for pi, part in enumerate(("W", "all")):
            c = 61 + si * 2 + pi
            nm = f"eat model first fire · set {st} · {'owner window' if part == 'W' else 'all'} · q 2 %"
            names.setdefault(c, dict(name=nm, fam="eat-model"))
            for yy in ("2025", "2026"):
                for j, tau in q2["fires"][(st, part, yy)].items():
                    add(c, j, tau, nm, "eat-model")
    for ki, k in enumerate((1, 2, 3)):
        for si, s_ in enumerate((0.1, 0.25, 0.5)):
            c = 71 + ki * 3 + si
            nm = f"SR(k {k}, s {s_}) first fire"
            names.setdefault(c, dict(name=nm, fam="eat-SR"))
            for yy in ("2025", "2026"):
                for j, tau in q2["fires"][(("SR", k, s_), "all", yy)].items():
                    add(c, j, tau, nm, "eat-SR")
    # 261…278 (amendment 7 + critic FIX 1–2): causal-rate eat fires on the CAUSAL frame set (q2b `rows_causal`: not bad, P_norm ≥ 1, best bid
    # ≥ L − 3 ticks; no future times) with the cross-year model's score; SETUP-level rate r: on day d a frame fires when its score ≥ θ_d = the
    # (1 − r) quantile of the per-setup max score over the frames before d (same year, same part); < WARM_SETUPS setups in that pool → no fire;
    # first fire per setup; realised share = fired setups ÷ setups with frames in the part (outside [r / 2, 2 r] → the cell is not read)
    zs = np.load(f"{qd}/q2-scores.npz")
    rws = zs["rows_causal"]
    g_, t_ = F.s[rws], F.tau[rws]
    yr_all = np.array([r["yr"] for r in S])
    tsig = np.array([r["t"] for r in S], np.int64)
    yy_, inw, day = yr_all[g_], t_ <= tsig[g_] + POST, t_ // 86_400_000
    # Fable 968-C (critic BLOCKING, fable-all-adjudication @ 223157b15): fire frames and the θ pool start at the signal (τ ≥ signal); the rate band
    # is on the share of BASE TRADES fired (not all setups); printed per cell / year: rows t < signal (must be 0), rows t + LAT < base entry
    aft = t_ >= tsig[g_]
    ent_t = {j: v["entry"] for j, v in ent.items()}
    causal = {}
    pc = {st: zs[f"{st}|causal"].astype(float) for st in SETS3}
    for c, st, part, rr_ in causal_cells():  # 261…278 (amendment 7), 279…290 = rates 30 / 50 % (amendment 12 T1(f))
        p = pc[st]
        nm = f"eat model causal first fire · set {st} · {'owner window' if part == 'W' else 'all'} · setup rate {rr_} %"
        names.setdefault(c, dict(name=nm, fam="eat-causal"))
        for yy in ("2025", "2026"):
            idx = np.flatnonzero((yy_ == yy) & aft & np.isfinite(p) & (inw if part == "W" else True))
            idx = idx[np.argsort(t_[idx], kind="stable")]
            gmax = {}
            first, ths = {}, []
            for dd in np.unique(day[idx]):
                today = idx[day[idx] == dd]
                if len(gmax) >= WARM_SETUPS:
                    th = float(np.percentile(np.fromiter(gmax.values(), float), 100 - rr_))
                    ths.append(th)
                    for i in today[p[today] >= th]:
                        j = int(g_[i])
                        if j not in first:
                            first[j] = int(t_[i])
                for j, v in zip(g_[today].tolist(), p[today].tolist()):
                    if v > gmax.get(j, -np.inf):
                        gmax[j] = v
            for j, tau in first.items():
                add(c, j, tau, nm, "eat-causal")
            n_set = int(len(np.unique(g_[idx])))
            bt = [j for j in T if S[j]["yr"] == yy and (sym[j], sig[j]) in B]
            bt_f = [j for j in bt if j in first]
            sh = len(bt_f) / max(1, len(bt))
            causal[f"{c}|{yy}"] = dict(r=rr_, fires=len(first), setups=n_set, share_all=len(first) / max(1, n_set),
                                       base_trades=len(bt), base_fired=len(bt_f), share=sh, read=bool(rr_ / 200 <= sh <= rr_ / 50),
                                       pre_signal=sum(1 for j, tau in first.items() if tau < sig[j]),
                                       before_entry=sum(1 for j in bt_f if first[j] + LAT < ent_t[j]),
                                       theta_p10_p50_p90=[float(np.percentile(ths, q)) for q in (10, 50, 90)] if ths else [])
    # per-frame price / SR state for stall and adverse (q2.py formulas)
    Lp = np.array([float(r["L"]) for r in S])
    tick = np.array([float(r["tick"]) for r in S])
    Nn = np.array([float(r["N"]) for r in S])
    s, tau = F.s, F.tau
    bb = Lp[s] * (1 + F.X[:, ix["bbL_N"]].astype(float) * Nn[s] / 1e4)
    dist = (bb - Lp[s]) / tick[s]
    sL3 = np.nan_to_num(F.X[:, ix["sellL3_P"]].astype(float))
    mid = bb * (1 + F.X[:, ix["spread_bps"]].astype(float) / 2e4)
    nostall = collections.Counter()
    tinfo = {}  # per trade: k (amendment 2 item 1), wall $ at L ± 2 ticks at the base entry frame (boost size check, PS-1271 item 10)
    P = np.array([float(r.get("P") or np.nan) for r in S])
    zlp = F.X[:, ix["ZL_P"]].astype(float)
    for j in T:
        i = F.at(j, ent[j]["entry"]) if j in ent else -1
        tinfo[f"{sym[j]},{sig[j]}"] = dict(k=int(S[j].get("k") or 1), zl_usd=float(zlp[i] * P[j]) if i >= 0 else None, yr=S[j]["yr"])
    for j in T:
        if j not in ent:
            continue
        e, px = ent[j]["entry"], ent[j]["px"]
        rr = F.rows(j)
        rr = rr[(tau[rr] > e) & ~F.bad[rr]]
        for ki, k in enumerate((1, 2, 3)):
            fire_t = tau[rr[(dist[rr] <= k + 1e-6) & (sL3[rr] >= 0.1)]]
            for Ti, Tm in enumerate((30_000, 60_000, 180_000)):
                c = 81 + ki * 3 + Ti
                nm = f"stall · SR(k {k}, 0,1) silent for {Tm // 1000} s after the entry"
                names.setdefault(c, dict(name=nm, fam="stall"))
                if ((fire_t > e) & (fire_t <= e + Tm)).any():
                    nostall[c] += 1
                    continue
                add(c, j, e + Tm, nm, "stall")
        for ri, rng in enumerate(("W", "WW")):
            r2 = rr if rng == "WW" else rr[tau[rr] <= sig[j] + POST]
            for di, dbps in enumerate((10, 20, 30)):
                c = 91 + ri * 3 + di
                nm = f"adverse · mid ≥ entry + {dbps} bps · {'W' if rng == 'W' else 'W ∪ W+'}"
                names.setdefault(c, dict(name=nm, fam="adverse"))
                hit = r2[np.isfinite(mid[r2]) & (mid[r2] >= px * (1 + dbps / 1e4))]
                if len(hit):
                    add(c, j, tau[hit[0]], nm, "adverse")
    # 101…189 grid
    for g, dm in enumerate(GRID):
        c = 101 + g
        names.setdefault(c, dict(name=f"grid · signal + {dm // 1000} s", fam="grid", delay_ms=dm))
        for j in T:
            add(c, j, sig[j] + dm, "", "grid")
    with open(f"{outd}/xe.csv", "w") as fo:
        fo.write("cell,sym,sig_ms,t_ms\n")
        for r in rows:
            fo.write("%d,%s,%d,%d\n" % r)
    acts = {"skip": ("xk",), "stop-coming": ("xx", "x2c"), "small-coming": ("x2c",), "eat-model": ("xe", "x2"), "eat-SR": ("xe", "x2"),
            "eat-causal": ("xe", "x2"),
            "stall": ("xx", "x2c"), "adverse": ("xx", "x2c"), "grid": ("xx", "x2c", "xe", "x2")}
    var = [f"c5n {C5N}", f"k5n1 {K1}"]
    vmap = {}
    for c, v in sorted(names.items()):
        for key in acts[v["fam"]]:
            base = K1 if key == "xe" else C5N
            extra = " x2m=2" if key == "x2" else ""  # amendment 5 item 3: causal mode (x2m=1 is look-ahead, params.rs:404)
            nm = f"v{key}{c}"
            var.append(f"{nm} {base} {key}={c}{extra}")
            vmap[nm] = dict(cell=c, key=key, fam=v["fam"], name=v["name"])
            if v["fam"] == "eat-model":
                for lat in (0, 200):
                    var.append(f"{nm}l{lat} {base} {key}={c}{extra} lat={lat}")
                    vmap[f"{nm}l{lat}"] = dict(cell=c, key=key, fam="eat-model-lat", name=f"{v['name']} · lat {lat} ms")
    open(f"{outd}/cells.txt", "w").write("\n".join(var) + "\n")
    cnt = collections.Counter(r[0] for r in rows)
    json.dump(dict(cells={str(k): v for k, v in sorted(names.items())}, variants=vmap, grid_ms=GRID, rows=dict(cnt), nostall=dict(nostall),
                   missing_base=[(sym[j], sig[j]) for j in miss], trades=len(T), tinfo=tinfo,
                   q1p=f"{qd}/q1-fires.pkl", causal=causal), open(f"{outd}/cells.json", "w"), indent=1, ensure_ascii=False)
    print(f"trades {len(T)} (no base trade {len(miss)}) · rows {len(rows)} · row cells {len(cnt)} · variants {len(var)}")
    for k, v in causal.items():  # 968-C check lines; amendment 12 T7: base-trade share beside share_all (print only)
        print(f"causal {k}: r {v['r']} % · base fired {v['base_fired']} / {v['base_trades']} = {100 * v['share']:.1f} % · "
              f"setups fired {v['fires']} / {v['setups']} = {100 * v['share_all']:.1f} % · rows t < signal {v['pre_signal']} · t + {LAT} ms < base entry "
              f"{v['before_entry']} · {'read' if v['read'] else 'NOT read'}{share_note(v)}")
        assert v["pre_signal"] == 0, k
    for c in sorted(cnt):
        if c < 100:
            print(f"  {c} {names[c]['name']}: {cnt[c]}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
