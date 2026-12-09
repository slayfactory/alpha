#!/usr/bin/env python3
"""TK-968 critic FIX 8: synthetic test of q1.py / q2.py before the full run (tiny frame set, planted values, hand counts).

  python3 test968.py <features.tsv of a real pass> <work dir>

Synthetic setups per year: 40 trades (10 stops, 15 small, 15 wins) + 10 held touches; frames every 250 ms over [t − 3 min, max(t + 3 min,
exit)]. Run «planted»: wb5_r = stop label (all frames), wb15_r = small label, wa15_r = the stop label shuffled across trades; X9 ntr3 = the eat label
w2 (eat within (0, 2 s] after τ). Run «shuffled»: no planted park columns, the TK-950 rows permuted across all frames. Price paths (closed form): wins and touches
approach L (30 ticks above until t, − 1 tick per s to L at t + 30 s), taker sells at L (sellL3_P = 0,3) from t + 38,5 s, eat at t + 40 s;
stops rise 1 bps per s from + 20 bps after t (short: mid up = adverse). Checks: planted AUC ≈ 1 and precision ≈ 1, shuffled AUC ≈ 0,5, SR(1, 0,1)
first fire = t + 38,5 s by hand, adverse first fire d = 10 / 20 / 30 bps = t + ⌈4·d·1,002⌉ / 4 s by hand, θ matching: model firing setups on the
hold-out = SR's.
"""
import csv
import json
import math
import os
import re
import shutil
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import lib968 as L  # noqa: E402

L.PARAMS["num_threads"] = 1  # tiny data: one thread (6 threads under a CPU quota spin)
_init = L.Boot.__init__
L.Boot.__init__ = lambda self, y, p, grp, draws=2000, seed=968: _init(self, y, p, grp, draws=100, seed=seed)  # speed only (CIs not checked)
import q1  # noqa: E402
import q2  # noqa: E402

STEP, PRE, POST = 250, 180_000, 180_000
TICK, LP, N = 1e-4, 1.0, 50.0
EAT_DT, SR_DT, NEAR_S = 40_000, 38_500, 30


def build(fe_path, d, shuffled, seed=968):
    rng = np.random.default_rng(seed)
    fe = list(csv.DictReader(open(fe_path), delimiter="\t"))
    names = [r["name"] for r in fe]
    nX = sum(r["block"] == "X" for r in fe)
    nXE = sum(r["block"] == "XE" for r in fe)
    ix = {n: i for i, n in enumerate(names)}
    if os.path.exists(d):
        shutil.rmtree(d)
    os.makedirs(f"{d}/f")
    shutil.copy(fe_path, f"{d}/features.tsv")
    info, setups = [], []
    i = 0
    for yr, t0 in (("2025", 1751760000000), ("2026", 1767657600000)):  # 2025-07-06, 2026-01-06 00:00 UTC
        kinds = ["stop"] * 10 + ["loss"] * 15 + ["win"] * 15 + ["touch"] * 10
        for a, kd in enumerate(kinds):
            t = t0 + a * 3 * 86_400_000 + 3_600_000  # every 3 days, on the 1 s grid
            ev = "touch" if kd == "touch" else "trade"
            ex = t + 240_000 if kd == "stop" else t + 45_000 if kd == "win" else t + 60_000 if kd == "loss" else None
            eat = kd in ("win", "touch")
            setups.append(dict(i=i, yr=yr, t=t, kd=kd, ev=ev, ex=ex, eat=eat))
            i += 1
    stop_lab = np.array([s["kd"] == "stop" for s in setups if s["ev"] == "trade"])
    shuf_stop = rng.permutation(stop_lab)
    ti = 0
    allX9 = []
    for s in setups:
        t, ex = s["t"], s["ex"]
        f_lo, f_hi = t - PRE, max(t + POST, ex or 0)
        tau = np.arange(f_lo, f_hi + 1, STEP, dtype=np.int64)
        n = len(tau)
        X = rng.normal(size=(n, nX)).astype(np.float32)
        XE = rng.normal(size=(n, nXE)).astype(np.float32)
        X9 = rng.normal(size=(n, len(names) - nX - nXE)).astype(np.float32)
        if s["ev"] == "trade" and not shuffled:
            X[:, ix["wb5_r"]] = float(s["kd"] == "stop")
            X[:, ix["wb15_r"]] = float(s["kd"] == "loss")
            X[:, ix["wa15_r"]] = float(shuf_stop[ti])
            ti += 1
        j9 = lambda nm: ix[nm] - nX - nXE  # noqa: E731
        dt = (tau - t) / 1000.0
        if s["eat"]:
            dist = np.where(dt <= 0, NEAR_S, np.maximum(NEAR_S - dt, 0.0))
            bps = dist * TICK / LP * 1e4
            sl3 = np.where((tau >= t + SR_DT) & (tau < t + EAT_DT), 0.3, 0.0)
            te = t + EAT_DT
            lab = (te - tau > 0) & (te - tau <= 2000)
        else:
            bps = np.where(dt <= 0, 20.0, 20.0 + dt) if s["kd"] == "stop" else np.full(n, 20.0)
            sl3 = np.zeros(n)
            lab = np.zeros(n, bool)
        X9[:, j9("bbL_N")] = bps / N
        X9[:, j9("spread_bps")] = 2.0
        X9[:, j9("P_norm")] = 2.0
        X9[:, j9("sellL3_P")] = sl3
        X9[:, j9("ntr3")] = lab.astype(np.float32)
        allX9.append((s, X9, lab))
        np.savez(f"{d}/f/{s['i']}.npz", tau=tau, X=X, XE=XE, X9=X9, bad=np.zeros(n, bool))
        import datetime as dtm
        day = dtm.datetime.fromtimestamp(t / 1000, dtm.timezone.utc).strftime("%Y-%m-%d")
        out = {"stop": "stop", "loss": "loss", "win": "win", "touch": "touch"}[s["kd"]]
        pnl = {"stop": "-30", "loss": "-1", "win": "10", "touch": ""}[s["kd"]]
        info.append(dict(ev=s["ev"], src="engine", w="syn", sym=f"S{s['i']}USDT", anchor=t, L=LP, out=out, kind="x", pnl=pnl,
                         exit=str(ex) if ex else "", day=day, t=t, status="ok", tick=TICK, i=s["i"], f_lo=f_lo, f_hi=f_hi, N=N,
                         t_eat10=(t + EAT_DT) if s["eat"] else None, t_thru=(t + EAT_DT + 500) if s["eat"] else None))
    if shuffled:  # no planted park columns; the TK-950 rows (price path, sells, planted label) permuted across all frames -> no link to the eat
        X9all = np.concatenate([x[1] for x in allX9])
        X9all = X9all[rng.permutation(len(X9all))]
        k = 0
        for s, X9, _ in allX9:
            z = dict(np.load(f"{d}/f/{s['i']}.npz"))
            m = len(X9)
            z["X9"] = X9all[k:k + m]
            k += m
            np.savez(f"{d}/f/{s['i']}.npz", **z)
    with open(f"{d}/info.jsonl", "w") as fo:
        for r in info:
            fo.write(json.dumps(r) + "\n")
    return setups


def first_aucs(md, row_re):
    for l in open(md, encoding="utf-8"):
        if re.match(row_re, l):
            return [float(x.replace(",", ".").replace("−", "-")) for x in re.findall(r"\| ([−\d,]+) \[", l)]
    return None


def main(fe_path, work):
    ok = True

    def check(name, cond, detail=""):
        nonlocal ok
        ok &= bool(cond)
        print(("PASS " if cond else "FAIL ") + name + " — " + detail, flush=True)

    build(fe_path, f"{work}/planted", shuffled=False)
    q1.main(f"{work}/planted", f"{work}/planted/q")
    md = f"{work}/planted/q/q1.md"
    txt = open(md, encoding="utf-8").read()
    a = re.search(r"\| wb5_r \| walls \| ([\d,]+) \[[^|]*\| ([\d,]+) \[", txt)
    check("Q1a planted stop feature AUC ≈ 1", a and min(float(a.group(1).replace(",", ".")), float(a.group(2).replace(",", "."))) > 0.99,
          f"wb5_r AUC {a.groups() if a else None}")
    F = L.Frames(f"{work}/planted")
    T = [j for j, r in enumerate(F.S) if r["ev"] == "trade"]
    M = q1.moments(F, T)
    out = np.array([F.S[j]["out"] for j in T])
    yr = np.array([F.S[j]["yr"] for j in T])
    noise = []
    for y in ("2025", "2026"):
        m = yr == y
        for c in range(0, 129, 7):
            if F.names[c] in ("wb5_r", "wb15_r", "wa15_r"):
                continue
            noise.append(L.auc(out[m] == "stop", M["sig"][m, c]))
    sh = [L.auc(out[yr == y] == "stop", M["sig"][yr == y, F.ix["wa15_r"]]) for y in ("2025", "2026")]
    check("Q1a noise / shuffled features AUC ≈ 0,5", abs(np.median(noise) - 0.5) < 0.05,
          f"median of {len(noise)} noise AUCs {np.median(noise):.3f}; shuffled-label feature {sh[0]:.3f} / {sh[1]:.3f}")
    post = M["post_max"][:, F.ix["wb5_r"]]
    check("FIX 4 post_max only for trades open at + 3 min", np.isfinite(post[out == "stop"]).all() and np.isnan(post[out != "stop"]).all(),
          f"finite on stops {int(np.isfinite(post[out == 'stop']).sum())}/{int((out == 'stop').sum())}, on others {int(np.isfinite(post[out != 'stop']).sum())}")
    m_ = re.search(r"## Q1d — stop coming.*?\| W \| A \| ([\d,]+) \[[^|]*\| ([\d,]+) \[", txt, re.S)
    check("Q1d planted stop-coming AUC ≈ 1 (set A)", m_ and min(float(m_.group(1).replace(",", ".")), float(m_.group(2).replace(",", "."))) > 0.99,
          f"{m_.groups() if m_ else None}")
    m_ = re.search(r"## Q1d — small coming.*?\| W \| A \| ([\d,]+) \[[^|]*\| ([\d,]+) \[", txt, re.S)
    check("Q1d planted small-coming AUC ≈ 1 (set A)", m_ and min(float(m_.group(1).replace(",", ".")), float(m_.group(2).replace(",", "."))) > 0.99,
          f"{m_.groups() if m_ else None}")
    check("R1: the default pass (fires, then desc) says the descriptive N / A scores and the Q1d scores / θ are the fires pass's own, loaded, not refitted",
          "loaded, not refitted" in txt and "DIFFERS" not in txt, txt[txt.index("The N / A"):][:140] if "The N / A" in txt else "line missing")
    # R1: the two passes separately; the stored fits are loaded; a tampered pickle / a corrupted sidecar / no sidecar -> the label, files never rewritten
    import pickle
    import shutil
    os.environ["TK968_Q1_PASS"] = "fires"
    q1.main(f"{work}/planted", f"{work}/r1f")
    check("R1: TK968_Q1_PASS=fires writes q1-fires.pkl + q1-scores.npz only (no q1.md), same fires as the default pass",
          sorted(os.listdir(f"{work}/r1f")) == ["q1-fires.pkl", "q1-scores.npz"] and pickle.load(open(f"{work}/r1f/q1-fires.pkl", "rb"))["stopfires"] ==
          pickle.load(open(f"{work}/planted/q/q1-fires.pkl", "rb"))["stopfires"], str(sorted(os.listdir(f"{work}/r1f"))))
    os.environ["TK968_Q1_PASS"] = "desc"

    def desc_variant(name, mutate):
        shutil.rmtree(f"{work}/{name}", ignore_errors=True)
        shutil.copytree(f"{work}/r1f", f"{work}/{name}")
        mutate(f"{work}/{name}")
        before = {f: open(f"{work}/{name}/{f}", "rb").read() for f in os.listdir(f"{work}/{name}")}
        q1.main(f"{work}/planted", f"{work}/{name}")
        after_ok = all(open(f"{work}/{name}/{f}", "rb").read() == b_ for f, b_ in before.items())
        return open(f"{work}/{name}/q1.md", encoding="utf-8").read(), after_ok

    def tamper_pkl(d):
        ref = pickle.load(open(f"{d}/q1-fires.pkl", "rb"))
        k = next(k for k, v in ref["stopfires"].items() if k[2] == "A")
        ref["stopfires"][k] = {**ref["stopfires"][k], 10 ** 6: 123}  # a fire the stored scores do not give
        pickle.dump(ref, open(f"{d}/q1-fires.pkl", "wb"))

    td, ok_ = desc_variant("r1d", tamper_pkl)
    check("R1: desc with a pickle whose fires differ from the stored scores -> labelled tables, files untouched",
          "DESCRIPTIVE PASS DIFFERS FROM THE FIRES PASS" in td and td.count("DESCRIPTIVE PASS DIFFERS") >= 3 and ok_, f"{td.count('DESCRIPTIVE PASS DIFFERS')} labels")

    def corrupt_sidecar(d):
        z = dict(np.load(f"{d}/q1-scores.npz"))
        k = next(k for k in z if k.startswith("p|stop|W|A"))
        i = np.flatnonzero(np.isfinite(z[k]))[0]
        z[k] = z[k].copy()
        z[k][i] += 1e-9  # one score off, the stored digest not updated
        np.savez_compressed(f"{d}/q1-scores.npz", **z)

    td, ok_ = desc_variant("r1e", corrupt_sidecar)
    check("R1: desc with a sidecar array that fails its digest -> not loaded, refit, labelled", "fail their digest" in td and "DESCRIPTIVE PASS DIFFERS" in td and ok_,
          td[td.index("DESCRIPTIVE"):][:200] if "DESCRIPTIVE" in td else "no label")
    td, ok_ = desc_variant("r1g", lambda d: os.remove(f"{d}/q1-scores.npz"))
    check("R1: desc with no sidecar -> refit, labelled «no q1-scores.npz»", "no q1-scores.npz" in td and "DESCRIPTIVE PASS DIFFERS" in td, "")
    os.environ.pop("TK968_Q1_PASS")
    check("T4: the Q1c table carries the paired wu difference and the «reading» column", "wu − no wu 2025 [CI]" in txt and "| reading |" in txt, "")
    r = q2.main(f"{work}/planted", f"{work}/planted/q")
    t2 = open(f"{work}/planted/q/q2.md", encoding="utf-8").read()
    m_ = re.search(r"\| A \| W \| ([\d,]+) \[[^|]*\| ([\d,]+) \[", t2)
    v = [float(x.replace(",", ".")) for x in m_.groups()] if m_ else None
    # precision of the first fires at θ q 2 % (the engine eat cells' fires, raw margin, θ from the inner hold-out): the planted data separate perfectly, so the
    # θ matched to SR from the INNER model sits on a plateau the full model does not reach (FIX 31: no fire, the column prints «nan % · 0»)
    from q2 import precision as q2_precision
    teat_ = {j: rr["t_eat10"] for j, rr in enumerate(F.S) if rr.get("t_eat10") is not None}
    prc = [q2_precision(r["fires"][("A", "W", yy)], teat_) for yy in ("2025", "2026")]
    check("Q2 planted eat feature AUC ≈ 1, precision of the θ q 2 % first fires ≈ 1 (set A, W)", v and min(v) > 0.99 and all(n_ >= 20 and p_ > 0.99 for p_, n_ in prc),
          f"AUC {v}, precision / fires {prc}")
    # SR hand count: k = 1, s = 0,1 -> first fire at t + 38,5 s on every eat setup (wins and touches), never on stops / small
    ff = r["fires"][(("SR", 1, 0.1), "all", "2025")] | r["fires"][(("SR", 1, 0.1), "all", "2026")]
    hand = {j: F.S[j]["t"] + SR_DT for j in range(len(F.S)) if F.S[j]["out"] in ("win",)}
    got = {j: v_ for j, v_ in ff.items() if F.S[j]["ev"] == "trade"}
    check("Q2 SR(1; 0,1) first fires = hand count (trades)", got == hand, f"{len(got)} fires, equal {got == hand}; e.g. setup {list(hand)[:2]}: "
          f"hand {[hand[j] - F.S[j]['t'] for j in list(hand)[:2]]} ms after t, code {[got.get(j, -1) - F.S[j]['t'] for j in list(hand)[:2]]}")
    adv_ok, ex_ = True, []
    for j, rr in enumerate(F.S):
        if rr["out"] != "stop":
            continue
        for dbps in (10, 20, 30):
            hand_t = rr["t"] + math.ceil(4 * dbps * 1.002) * 250
            code_t = r["adverse"].get((j, dbps))
            adv_ok &= code_t == hand_t
            if len(ex_) < 3:
                ex_.append((dbps, hand_t - rr["t"], (code_t or 0) - rr["t"]))
    nonstop_adv = [k for k in r["adverse"] if F.S[k[0]]["out"] != "stop"]
    check("Q2 adverse-move first fires = hand count (mid up)", adv_ok and not nonstop_adv, f"(d, hand ms, code ms) {ex_}; fires on non-stops {len(nonstop_adv)}")
    dg = {k: v_ for k, v_ in r["diag"].items() if k[0] in ("T", "N", "A")}
    check("Q2 θ matching: model firing setups on the hold-out = SR's", all(v_["model_fires_ho"] == v_["sr_fires_ho"] for v_ in dg.values()),
          f"{ {f'{k[0]}→{k[1]}': (v_['model_fires_ho'], v_['sr_fires_ho']) for k, v_ in dg.items()} }")
    import q2b
    q2b.main(f"{work}/planted", f"{work}/planted/q")
    t4 = open(f"{work}/planted/q/q2b.md", encoding="utf-8").read()
    check("q2b: the RW equal-count columns are dropped (FIX 26), native RW(r) stays", "RW @ N" not in t4 and "RW @ M" not in t4 and "Remaining-wall rule RW(r) native" in t4)
    check("q2b: the tie table (FIX 25 b) is printed before the equal-count tables; no «look-ahead» label (FIX 27)",
          t4.index("FIX 25 (b)") < t4.index("## FIX 1 / 3") and "look-ahead" not in t4)
    gate = open(f"{work}/planted/q/r4-gate.txt", encoding="utf-8").read().splitlines()
    check("q2b: r4-gate.txt first line is yes / no, the per-year lines follow", gate[0] in ("yes", "no") and len(gate) >= 5, gate[0] + " | " + gate[1][:120])
    z = np.load(f"{work}/planted/q/q2-scores.npz")
    check("q2: raw margins stored as float64 with θ and the causal-frame scores (speed item 3)", z["T|pos"].dtype == np.float64 and z["A|causal"].dtype == np.float64 and
          "thm|A|2026" in z.files and "thq|A|2026" in z.files and os.path.exists(f"{work}/planted/q/q2-models/A_2025.txt"), f"{len(z.files)} arrays")
    build(fe_path, f"{work}/shuffled", shuffled=True)
    q2.main(f"{work}/shuffled", f"{work}/shuffled/q")
    t3 = open(f"{work}/shuffled/q/q2.md", encoding="utf-8").read()
    rows = re.findall(r"\| (T\+[a-z]+|A|N|T|A-liq) \| W \| ([\d,]+) \[[^|]*\| ([\d,]+) \[", t3)
    vals = [float(x.replace(",", ".")) for _, a_, b_ in rows for x in (a_, b_)]
    check("Q2 shuffled eat feature AUC ≈ 0,5 (sets without a real signal)", vals and abs(np.median(vals) - 0.5) < 0.1,
          f"median of {len(vals)} set AUCs {np.median(vals):.3f} (range {min(vals):.3f}…{max(vals):.3f})")
    print("ALL PASS" if ok else "SOME FAIL")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
