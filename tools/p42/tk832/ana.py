"""TK-832: tables from events.jsonl (scan.py). Rules fixed before the count:
- periods А = 01.01–24.09.2026, Б = 25.09–24.11.2026 (entry day UTC);
- primary filter natr >= 0.4 % (R2 natr_min) at the first break; 'all' as a side column;
- groups: C1 first break of every setup (entry at level), C2 chance (same symbol, +1440 min, entry at close),
  L  = re-break of the swept level after a sweep, X = break of the sweep extreme after a sweep;
  case б: extreme not beyond the oldest member (oldest*(1-tol)); case в: extreme beyond every member (far*(1-tol));
  case а: sweep extreme is a confirmed 30m pivot low (the sweep made the last level);
- depth bins beyond the whole setup (в): NATR 0–0.5, 0.5–1, 1–2, 2–4, >4; % 0–0.25, 0.25–0.5, 0.5–1, 1–2, >2;
  time beyond (all sweeps): 1–5, 6–15, 16–60 min;
- metric: share of entries where X*(1-NATR) is hit before X*(1+NATR) within H (15/60/240 min, 'neither' = 0);
  mean MFE / MAE in NATR at H; Δ to C1 (table mech) and to C2 chance (table mech_c2, TK832_TAB=mech_c2) of the same period and filter; 95 % CI: bootstrap over days (2000, seed 832).
"""
import json, sys, os, sqlite3, datetime as dt
import numpy as np

B0 = (dt.date(2026, 9, 25) - dt.date(1970, 1, 1)).days
TOL = 0.0005
HS = (15, 60, 240)
rng = np.random.default_rng(832)


def rows(path):
    for line in open(path):
        yield json.loads(line)


def boot(days, vals, ref_days, ref_vals, reps=2000):
    """Δ of means (group − ref), bootstrap over days drawn from the union of days."""
    ud = np.unique(np.r_[days, ref_days]); idx = {d: i for i, d in enumerate(ud)}
    g = np.array([idx[d] for d in days]); r = np.array([idx[d] for d in ref_days])
    gs = np.bincount(g, vals, len(ud)); gn = np.bincount(g, None, len(ud))
    rs = np.bincount(r, ref_vals, len(ud)); rn = np.bincount(r, None, len(ud))
    out = []
    for _ in range(reps):
        w = np.bincount(rng.integers(0, len(ud), len(ud)), None, len(ud))
        a = (w * gn).sum(); b = (w * rn).sum()
        if a > 0 and b > 0:
            out.append((w * gs).sum() / a - (w * rs).sum() / b)
    return np.percentile(out, [2.5, 97.5]) if out else (np.nan, np.nan)


def main():
    ev = list(rows(sys.argv[1]))
    db = sqlite3.connect(sys.argv[2])
    T = os.environ.get("TK832_TAB", "mech"); REF = "C2" if T == "mech_c2" else "C1"
    db.execute(f"drop table if exists {T}"); db.execute("drop table if exists counts")
    db.execute(f"create table {T}(per text, filt text, grp text, h int, n int, days int, p_cont real, d_c1 real, lo real, hi real, mfe real, mae real)")
    db.execute("create table counts(per text, filt text, what text, n int)")
    for per in ("А", "Б"):
        for filt in ("natr>=0.4", "all"):
            E = [e for e in ev if ((e["day"] < B0) == (per == "А")) and (filt == "all" or e["natr"] >= 0.004)]
            S = [e for e in E if e["sweep"] == 1]
            cnt = {"setups_first_break": len(E), "sweeps": len(S), "rebreak_L": sum("L" in e for e in S), "rebreak_X": sum("X" in e for e in S),
                   "case_б": sum(e["ext"] >= e["oldest"] * (1 - TOL) for e in S), "case_в": sum(e["ext"] < e["far"] * (1 - TOL) for e in S),
                   "case_а": sum(e["ext_piv"] for e in S), "nmem>=3": sum(e["nmem"] >= 3 for e in E)}
            for k, v in cnt.items():
                db.execute("insert into counts values(?,?,?,?)", (per, filt, k, v))
            groups = {"C1": [(e, e["c1"]) for e in E], "C2": [(e, e["c2"]) for e in E]}
            for key in ("L", "X"):
                groups[key + "·все"] = [(e, e[key]) for e in S if key in e]
                groups[key + "·б"] = [(e, e[key]) for e in S if key in e and e["ext"] >= e["oldest"] * (1 - TOL)]
                groups[key + "·б·n≥3"] = [(e, e[key]) for e in S if key in e and e["ext"] >= e["oldest"] * (1 - TOL) and e["nmem"] >= 3]
                groups[key + "·в"] = [(e, e[key]) for e in S if key in e and e["ext"] < e["far"] * (1 - TOL)]
                groups[key + "·а"] = [(e, e[key]) for e in S if key in e and e["ext_piv"] == 1]
                for lo_, hi_ in ((0, .5), (.5, 1), (1, 2), (2, 4), (4, 1e9)):
                    groups[f"{key}·в·NATR {lo_}–{hi_ if hi_ < 1e9 else '∞'}"] = [(e, e[key]) for e in S if key in e and e["ext"] < e["far"] * (1 - TOL) and lo_ < e["dep_far"] / e["natr"] <= hi_]
                for lo_, hi_ in ((0, .25), (.25, .5), (.5, 1), (1, 2), (2, 1e9)):
                    groups[f"{key}·в·% {lo_}–{hi_ if hi_ < 1e9 else '∞'}"] = [(e, e[key]) for e in S if key in e and e["ext"] < e["far"] * (1 - TOL) and lo_ < e["dep_far"] * 100 <= hi_]
                for lo_, hi_ in ((0, 5), (5, 15), (15, 60)):
                    groups[f"{key}·за сетапом мин {lo_ + 1}–{hi_}"] = [(e, e[key]) for e in S if key in e and lo_ < e["tb"] <= hi_]
            for hi, H in enumerate(HS):
                c1 = [(e["day"], o[3 * hi]) for e, o in groups[REF] if o[3 * hi] is not None and not np.isnan(o[3 * hi])]
                c1d = np.array([d for d, _ in c1]); c1v = np.array([float(v == 1) for _, v in c1])
                for g, lst in groups.items():
                    L = [(e["day"], o[3 * hi], o[3 * hi + 1], o[3 * hi + 2]) for e, o in lst if o[3 * hi] is not None and not np.isnan(o[3 * hi])]
                    if not L:
                        db.execute(f"insert into {T} values(?,?,?,?,?,?,?,?,?,?,?,?)", (per, filt, g, H, 0, 0, None, None, None, None, None, None)); continue
                    d = np.array([x[0] for x in L]); v = np.array([float(x[1] == 1) for x in L])
                    lo, hi_ = boot(d, v, c1d, c1v) if g != REF and len(L) >= 5 else (np.nan, np.nan)
                    db.execute(f"insert into {T} values(?,?,?,?,?,?,?,?,?,?,?,?)", (per, filt, g, H, len(L), len(np.unique(d)), v.mean(), v.mean() - c1v.mean(), lo, hi_,
                                                                                np.mean([x[2] for x in L]), np.mean([x[3] for x in L])))
    db.commit()


if __name__ == "__main__":
    main()
