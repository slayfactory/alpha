#!/usr/bin/env python3
"""TK-992 step 2 (defs-v3 + v4): second-break entry on the stabbed stratum, barrier model on ticks + mirror twin + G2 gate on the original first entries.
Run on srv: python3 second_break.py [--selftest]   Output /data/tk992/out/second_break.json + stdout."""
import csv, datetime as dt, json, os, sys, collections
import numpy as np
sys.path.insert(0, "/data/tk990/code/tools/p42")
FEE = 6.3          # bps a round trip (taker 3,5 x 2, minus 10 % refund)
SLIP = 1.0         # bps a market leg (engine)
W = 3_600_000


def first_pass(P, sign, stop, ret, take):
    """sign -1 short (stop / return above, take below), +1 long (mirror). Returns (kind, idx) of the first barrier hit on the print array."""
    if sign < 0:
        hs, hr, ht = P >= stop, P >= ret, P <= take
    else:
        hs, hr, ht = P <= stop, P <= ret, P >= take
    n = len(P)
    i = [int(np.argmax(h)) if h.any() else n for h in (hs, hr, ht)]
    j = min(i)
    if j == n:
        return "none", n - 1
    if i[0] == j or (i[1] == j and hs[j]):
        return "stop", j
    return ("return", j) if i[1] == j else ("take", j)


def bps_net(sign, p0, kind, pexit, natr):
    """net bps of one re-entry: gross of the leg + fees + slips; take = LOWER bound 0,5 NATR (half at take 1, rest at breakeven), G3."""
    if kind == "take":
        g = 0.5 * natr * 1e4
        return g - FEE - 2 * SLIP
    g = sign * (pexit - p0) / p0 * 1e4            # short (sign -1): a fall (pexit < p0) is a gain; long mirrored
    return g - FEE - 2 * SLIP


def run_case(T, P, ext, ref_trig, sign, natr, ret_line, X=None):
    """trigger = first print beyond ref_trig (below for short, above for long) after ext within W; fill = first print >= trig + 4 ms, price x (1 -/+ 1 bp)."""
    m = (T > ext) & (T <= ext + W)
    t, p = T[m], P[m].astype(np.float64)
    if len(p) == 0:
        return None
    hit = (p < ref_trig) if sign < 0 else (p > ref_trig)
    if not hit.any():
        return dict(kind="notrig")
    k = int(np.argmax(hit))
    f = np.searchsorted(t, t[k] + 4, "left")
    if f >= len(p):
        return dict(kind="nofill")
    p0 = p[f] * (1 + sign * 1e-4)
    end = np.searchsorted(t, t[f] + W, "right")
    pp = p[f + 1:end] if f + 1 < end else p[f:f + 1]
    stop = p0 * (1 - sign * 0.025)
    kind, j = first_pass(pp, sign, stop, ret_line, p0 * (1 + sign * natr))
    pe = pp[j] * (1 - sign * 1e-4) if kind in ("stop", "return") else pp[j]
    net = bps_net(sign, p0, kind, pe, natr)
    return dict(kind=kind, p0=p0, pe=pe, net=net, trig_ms=int(t[k]), hold=int(t[min(f + 1 + j, len(t) - 1)] - t[f]), cool=bool(t[k] - ext < 300_000))


def t0_ms(root, w):
    d = json.load(open(f"{root}/{w}/run-env.json"))["env"]["P42_T0"]
    return int(dt.datetime.strptime(d, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def tally(rs, months, label):
    """of 100 table + money lines (lower bound, E) for a list of case dicts."""
    f = [r for r in rs if r and r["kind"] in ("take", "return", "stop", "none")]
    c = collections.Counter(r["kind"] for r in f)
    n = len(f) or 1
    out = dict(label=label, cases=len(rs), notrig=sum(1 for r in rs if r and r["kind"] == "notrig"), nofill=sum(1 for r in rs if r and r["kind"] == "nofill"), filled=len(f),
               of100={k: round(100 * c[k] / n, 1) for k in ("take", "return", "stop", "none")}, n=dict(c), cool=sum(1 for r in f if r.get("cool")))
    for k in ("take", "return", "stop", "none"):
        x = [r["net"] for r in f if r["kind"] == k]
        out["bps_" + k] = (len(x), round(sum(x) / len(x), 1) if x else 0.0, round(sum(x) / 1e4 / months * 100, 3))
    tot = sum(r["net"] for r in f)
    out["pp_E_lower"] = round(tot / 1e4 / months * 100, 3)
    out["pp_E_plus_delta_2bps"] = round((tot - 4.0 * len(f)) / 1e4 / months * 100, 3)      # 2 legs x 2 bps (TK-989 range 1-5 a leg)
    out["pp_delta_1_5"] = (round((tot - 2.0 * len(f)) / 1e4 / months * 100, 3), round((tot - 10.0 * len(f)) / 1e4 / months * 100, 3))
    return out


def g2_gate(paths, store):
    """G2: the SAME barrier model on the ORIGINAL first entries (stored fill Pe at te, L, natr; return line L x 1,002 only after the touch) vs the engine counts, by line / year."""
    res = {}
    for line in ("K0N", "K5N"):
        for yr in ("2025", "2026"):
            eng, mod = collections.Counter(), collections.Counter()
            for r in paths.values():
                m = (r.get("money") or {}).get(line)
                if r.get("block") != "T" or not m or m.get("fc") != 1 or r["day"][:4] != yr or not r.get("natr"):
                    continue
                te, pe, L, natr = m["te"], float(m["Pe"]), float(r["L"]), float(r["natr"])
                eng["take" if m["takes"] >= 1 else ("stop" if m["kind"] == "stop" else "return")] += 1
                T, P, V, B, ok = store.span(r["sym"], te, te + 3 * 3_600_000)
                if len(P) == 0:
                    continue
                P = P.astype(np.float64)
                stop, take = pe * 1.025, pe * (1 - natr)
                armed = int(np.argmax(P <= L)) if (P <= L).any() else len(P)
                hr = np.zeros(len(P), bool); hr[armed:] = P[armed:] >= L * 1.002
                hs, ht = P >= stop, P <= take
                i = [int(np.argmax(h)) if h.any() else len(P) for h in (hs, hr, ht)]
                j = min(i)
                mod["none" if j == len(P) else ("stop" if i[0] == j else ("return" if i[1] == j else "take"))] += 1
            res[(line, yr)] = dict(engine=dict(eng), model=dict(mod), within10={k: (abs(mod[k] - eng[k]) <= 0.1 * max(1, eng[k])) for k in ("take", "return", "stop")})
    return res


def main():
    from tk990.tape import Store
    store = Store()
    D = json.load(open("/data/tk992/out/count.json"))
    rows = [r for r in D["rows"] if "bad" not in r and r["depth"] is not None and r["depth"] > r["tol"] and r["n_ticks"] > 0]
    paths = {}
    for i in (0, 1):
        for l in open(f"/data/tk990/out/paths-{i}.jsonl"):
            r = json.loads(l); paths[(r["w"], r["sym"], r["sig"])] = r
    roots = {"K0N": "/data/tk960/b2/run", "K5N": "/data/tk960/b3/run"}
    months = 15.78
    out = dict(g2={}, cases={})
    cases = collections.defaultdict(lambda: collections.defaultdict(list))
    nonatr = collections.Counter()
    fat = []
    for r in rows:
        pr = paths.get((r["w"], r["sym"], r["sig_abs"]))
        natr = (pr or {}).get("natr")
        if not natr:
            nonatr[r["line"]] += 1; continue
        ext = r["abs_ext"]
        T, P, V, B, ok = store.span(r["sym"], ext, ext + 2 * W + 1)
        if len(P) == 0:
            continue
        P = P.astype(np.float64)
        E = r["L"] - r["depth"]
        X = float(P[0]); Dbps = (X - E) / X * 1e4
        for kind, ref, sign, ret in (("orig", E, -1, E * 1.002), ("mirror", X * (1 + Dbps / 1e4), +1, X * (1 + Dbps / 1e4) * 0.998)):
            res = run_case(T, P, ext, ref, sign, natr, ret)
            cases[(r["line"], r["yr"], kind)][0].append(res)
            if kind == "orig" and res and res["kind"] in ("take", "return", "stop", "none") and pr and pr.get("block") == "T" and pr.get("cls") != "D" and (pr.get("mfe_b") or {}).get("60", 0) >= 670:
                fat.append((r["line"], r["sym"], r["mo"], round(Dbps, 1), res["kind"], round(res["net"], 1)))
    for (line, yr, kind), v in sorted(cases.items()):
        mo = months * (0.31 if yr == "2025" else 0.68)       # 2025: 4,96 of 15,78; 2026: 10,76
        out["cases"][f"{line}|{yr}|{kind}"] = tally(v[0], 4.96 if yr == "2025" else 10.76, f"{line} {yr} {kind}")
    out["no_natr"] = dict(nonatr)
    out["fat_one_by_one_K0N"] = [f for f in fat if f[0] == "K0N"]
    out["g2"] = {f"{k[0]}|{k[1]}": v for k, v in g2_gate(paths, store).items()}
    json.dump(out, open("/data/tk992/out/second_break.json", "w"), default=str)
    for k, v in out["cases"].items():
        print(k, "cases", v["cases"], "filled", v["filled"], "notrig", v["notrig"], "cool", v["cool"], "of100", v["of100"], "ppE", v["pp_E_lower"], "ppE+D", v["pp_E_plus_delta_2bps"], "D1/5", v["pp_delta_1_5"])
        print("    bps (n, mean, pp):", {kk: v["bps_" + kk] for kk in ("take", "return", "stop", "none")})
    print("G2:", json.dumps(out["g2"]))
    print("no natr:", out["no_natr"], "fat K0N:", len(out["fat_one_by_one_K0N"]))


def selftest():
    P = np.array([100, 99.9, 100.2, 98.0, 103.0])
    assert first_pass(np.array([100., 100.3, 100.6, 99.0]), -1, 102.5, 100.5, 99.0) == ("return", 2)
    assert first_pass(np.array([100., 99.0, 103.0]), -1, 102.5, 100.5, 99.0) == ("take", 1)
    assert first_pass(np.array([100., 103.0, 99.0]), -1, 102.5, 100.5, 99.0) == ("stop", 1)
    assert first_pass(np.array([100., 100.4, 99.5]), -1, 102.5, 100.5, 99.0)[0] == "none"
    assert first_pass(np.array([100., 101.0, 99.0]), +1, 97.5, 99.8, 101.0) == ("take", 1)
    assert bps_net(-1, 100.0, "return", 100.5, 0.005) < 0 and bps_net(-1, 100.0, "return", 99.0, 0.005) > 0 and bps_net(+1, 100.0, "return", 99.5, 0.005) < 0
    print("selftest ok")


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        selftest(); sys.exit(0)
    main()
