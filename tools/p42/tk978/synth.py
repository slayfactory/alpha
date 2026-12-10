#!/usr/bin/env python3
"""TK-978 gate 5: the reader's core functions on synthetic planted data (no real data).

  python3 synth.py [out.json]

Planted (R1): G1 hit share = W + 10 of 100 at the same signal count; G2 / G3 / shufC / permM = W (no lift); G123 = W + 3 (below the
+5 bar). Expected: G1 pass, G2 / G3 fail, G123 fail, gate 4 pass. A one-year plant (G2 + 10 in 2026 only) → «лид, один год (2026)».
R3: G123 records with y ~ Bernoulli(0,85) above the stratum top 1 %, W ~ 0,55 → G123 pass at 1 %, the 0,1 % rate blind; a W-strong copy → «W finding».
R2: E entries with `refill30_P` in its top third net +10 bps, the rest −12 → «refill30_P high» on E 2 s pass, every other cell fail;
a winning money line on 3 coins → «проверка слепа (concentration)».
R4: net = +12 when G col 0 (refill10_P) > 0,6 else −12 → W + G1–G3 pass, W fail.
"""
import json
import sys

import numpy as np

import read978 as R

MONTHS = [f"2025-{m:02d}" for m in range(1, 13)] + [f"2026-{m:02d}" for m in range(1, 13)]


def dn_of(mo, d):
    return int((np.datetime64(mo + "-01", "D") + d).astype(np.int64))


def sig(rng, p, n_mo=400, ncoin=40, p2026=None):
    """signals: n_mo per month, y ~ Bernoulli(p) (p2026 in 2026 if given)."""
    rows = []
    for mo in MONTHS:
        pp = p2026 if (p2026 is not None and mo.startswith("2026")) else p
        d = rng.integers(0, 28, n_mo)
        dn = np.array([dn_of(mo, x) for x in d])
        c = rng.integers(0, ncoin, n_mo)
        y = rng.random(n_mo) < pp
        rows.append((dn, c, y))
    dn = np.concatenate([r[0] for r in rows])
    c = np.concatenate([r[1] for r in rows])
    y = np.concatenate([r[2] for r in rows])
    late = y & (rng.random(len(y)) < 0.7)
    return dict(key=R.key_of(dn, c, np.arange(len(dn))), y=y, late=late, half=rng.random(len(y)) < 0.3, dn=dn.astype(np.int32),
                coin=c.astype(np.int32), yr=R.year_of(dn), mo=R.month_of(dn))


def test_r1(rng):
    base = 0.30
    lift = dict(W=0, G1=0.10, G2=0, G3=0, G123=0.03, Gn=0, shufC=0, permM=0)
    SIG = {(st, sd): sig(rng, base + d) for st, d in lift.items() for sd in R.SEEDS}
    r = R.r1_eval(SIG, SIG, rng)
    g4 = R.gate4(SIG)
    out = {k: r[k]["outcome"] for k in R.SETS_R1}
    exp = dict(G1="pass", G2="fail", G3="fail", G123="fail", Gn="fail")
    ok = all(out[k] == v for k, v in exp.items()) and g4["pass"]
    SIG2 = dict(SIG)
    for sd in R.SEEDS:
        SIG2[("G2", sd)] = sig(rng, base, p2026=base + 0.10)
    r2 = R.r1_eval(SIG2, SIG2, rng)
    ok2 = r2["G2"]["outcome"] == "лид, один год (2026)"
    return dict(outcomes=out, gate4=g4["pass"], one_year=r2["G2"]["outcome"], ok=bool(ok and ok2))


def rec_of(rng, n_mo, p_hi, p_lo, q_hi=0.99):
    """R3 records: one stratum record per episode, score ~ U(0, 1); y ~ p_hi above the q_hi score, p_lo below."""
    E, Rr = [], []
    for mo in MONTHS:
        d = rng.integers(0, 28, n_mo)
        dn = np.array([dn_of(mo, x) for x in d], np.int32)
        c = rng.integers(0, 60, n_mo).astype(np.int32)
        k = R.key_of(dn, c, np.arange(n_mo))
        s = rng.random(n_mo).astype(np.float32)
        y = np.where(s >= q_hi, rng.random(n_mo) < p_hi, rng.random(n_mo) < p_lo)
        E.append((k, s, dn))
        Rr.append((k, s, y, y, np.zeros(n_mo, bool), dn, c))
    return dict(E=tuple(np.concatenate([e[i] for e in E]) for i in range(3)), R=tuple(np.concatenate([e[i] for e in Rr]) for i in range(7)))


def test_r3(rng):
    REC, TH = {}, {}
    for sd in R.SEEDS:
        REC[("G123", sd)] = rec_of(rng, 2000, 0.85, 0.2)
        REC[("W", sd)] = rec_of(rng, 2000, 0.55, 0.2)
        for st in ("W", "G123"):
            for rate in R.R3_RATES:
                TH[(st, sd, rate)] = {mo: 1 - rate for mo in MONTHS}
    r = R.r3_eval(REC, TH, "clean", rng)
    out = {k: (v["outcome"], v["outcome_W"]) for k, v in r.items()}
    REC2 = dict(REC)
    for sd in R.SEEDS:
        REC2[("W", sd)] = rec_of(rng, 2000, 0.85, 0.2)
    rW = R.r3_eval(REC2, TH, "clean", rng)
    ok = out["0.01"] == ("pass", "fail") and out["0.001"][0].startswith("проверка слепа") and rW["0.01"]["outcome_W"] == "pass" \
        and rW["0.01"]["outcome"] == "fail"
    return dict(outcomes=out, w_strong=(rW["0.01"]["outcome"], rW["0.01"]["outcome_W"]), ok=bool(ok))


def entries(rng, n_day=12, ncoin=40):
    """synthetic TK-977 entries: rows E / B / Bc per episode, 5 holds; E net +10 when refill30_P is in its top third, else −12."""
    from flow import GFEATS
    days = [dn_of(mo, d) for mo in MONTHS for d in range(0, 28, 2)]
    L = []
    for dn in days:
        for c in rng.choice(ncoin, 6, replace=False):
            t = np.sort(rng.integers(3_600_000, 86_000_000, n_day))
            L.append((dn, c, t))
    row, coin, day, tau, ep = [], [], [], [], []
    for dn, c, t in L:
        for i, tt in enumerate(t):
            for r_ in (0, 1, 2):
                row.append(r_)
                coin.append(c)
                day.append(dn)
                tau.append(tt)
                ep.append(i)
    n = len(row)
    T = dict(row=np.array(row, np.int8), coin=np.array(coin, np.int32), day=np.array(day, np.int32), tau=np.array(tau, np.int64),
             ep=np.array(ep, np.int64))
    T["t_exit"] = T["tau"][:, None] + 4 + np.array([2000, 10000, 60000, 300000, 1800000])[None, :]
    T["pair"] = np.where(T["row"] == 2, np.arange(n) - 1, -1)
    G = rng.random((n, len(GFEATS))).astype(np.float32)
    G[T["row"] == 1] = G[np.flatnonzero(T["row"] == 1) - 1]  # one frame per episode: B / Bc share E's frame
    G[T["row"] == 2] = G[np.flatnonzero(T["row"] == 2) - 2]
    hi = G[:, GFEATS.index("refill30_P")] >= 2 / 3
    net = np.where((T["row"] == 0) & hi, 10.0, -12.0)[:, None] + rng.normal(0, 3, (n, 5))
    T.update(net4=net.astype(np.float32), net200=(net - 0.5).astype(np.float32), spread=np.full(n, 2.0, np.float32),
             s=rng.random(n).astype(np.float32), use=np.ones(n, bool), dirty=np.zeros(n, bool))
    T["yr"] = R.year_of(T["day"])
    XW = rng.random((n, 59)).astype(np.float32)
    return T, G, XW, GFEATS


def test_r2(rng):
    T, G, _, gfe = entries(rng)
    r = R.r2_eval(T, G, gfe, rng)
    passed = sorted(f"{ln} {c}" for ln, d in r.items() for c, v in d.items() if v["outcome"] == "pass")
    # concentration: a winning line whose trades sit on 3 coins → «проверка слепа (concentration)»
    n = 1200
    dn = np.array([dn_of(MONTHS[i % 24], i % 28) for i in range(n)], np.int32)
    net = (10 + rng.normal(0, 3, n)).astype(np.float64)
    conc = R.money_line(net, net - 0.5, np.full(n, 2.0), dn, (np.arange(n) % 3).astype(np.int32), np.arange(n, dtype=np.int64) * 1000,
                        rng, 0.05 / 24)["outcome"]
    return dict(passed=passed, concentration=conc, ok=bool(passed == ["E 10s refill30_P high", "E 2s refill30_P high"] and conc.startswith("проверка слепа")))


def test_r4(rng):
    T, G, XW, _ = entries(rng, n_day=6)
    good = G[:, 0] > 0.6
    T["net4"] = (np.where(good, 12.0, -12.0)[:, None] + rng.normal(0, 3, T["net4"].shape)).astype(np.float32)
    T["net200"] = T["net4"] - 0.5
    r = R.r4_fit(T, XW, G, T["use"], rng)
    out = {ln: (r[ln]["outcome"], r[ln]["outcome_W"]) for ln in r}
    return dict(outcomes=out, ok=bool(all(v == ("pass", "fail") for v in out.values())))


def main(outp=None):
    rng = np.random.default_rng(5)
    res = dict(R1=test_r1(rng), R3=test_r3(rng), R2=test_r2(rng), R4=test_r4(rng))
    mk = lambda o, d25, d26: dict(outcome=o, years={"2025": dict(dN_mean=d25), "2026": dict(dN_mean=d26)})  # noqa: E731
    mx = [R.r1_matrix(mk("pass", 6, 7), mk("pass", 6, 7)), R.r1_matrix(mk("pass", 6, 7), mk("fail", 1, -1)),
          R.r1_matrix(mk("fail", 1, 1), mk("pass", 6, 7)), R.r1_matrix(mk("fail", 1, 1), mk("fail", 1, 1)),
          R.r1_matrix(mk("fail", 1, 1), mk("проверка слепа (2025)", 1, 1))]
    res["matrix"] = dict(out=mx, ok=bool(mx[0] == "pass" and mx[1].startswith("лид (operating point)") and mx[2].startswith("лид (prereg-as-written")
                                         and mx[3] == "fail" and mx[4].startswith("не решено")))
    res["lines_agree"] = R.lines_agree("pass", "fail") .startswith("не решено") and R.lines_agree("fail", "fail") == "fail"
    res["pass"] = bool(all(v["ok"] for k, v in res.items() if isinstance(v, dict)) and res["lines_agree"])
    s = json.dumps(res, ensure_ascii=False, indent=1, default=str)
    print(s)
    if outp:
        open(outp, "w").write(s)
    print("SYNTH PASS" if res["pass"] else "SYNTH FAIL")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else None)
