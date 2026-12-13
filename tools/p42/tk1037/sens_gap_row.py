"""TK-1037: sensitivity of the stage-A cells to the one gap-through retest (LIGHTUSDT_1759976536032: the first band print is already above L x 1,005, so TK-1029 counts it as failed at t_in).
Re-reads every FAILED cell with that row counted as held (32 failed instead of 33). Reuses stage_a (load, flags, shuffle_counts); same seed and 10 000 shuffles. usage: sens_gap_row.py <retests.csv> <sensors_retest.csv> <out.json>"""
import csv, datetime, json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stage_a as A

ROW = "LIGHTUSDT_1759976536032"


def main(retests_csv, s_ret, out_json):
    R = {f'{r["sym"]}_{r["ent"]}': dict(r, month=datetime.datetime.fromtimestamp(int(r["t_in"]) / 1000, datetime.timezone.utc).strftime("%Y-%m") if r["t_in"] else "") for r in csv.DictReader(open(retests_csv))}
    rows = A.load(s_ret, R)
    N = len(rows); months = np.array([o["month"] for o in rows])
    F = A.flags(rows)
    y0 = np.array([1 if o["cls"] == "failed" else 0 for o in rows])
    y1 = y0.copy(); y1[[o["id"] for o in rows].index(ROW)] = 0
    assert y0.sum() == 33 and y1.sum() == 32
    rng = np.random.default_rng(A.SEED)
    out = []
    for fl, side in (("T2", "dn"), ("T3", "up"), ("T4", "dn"), ("T5", "up"), ("T6", "dn"), ("T7", "up")):
        pop = np.array([True] * N) if fl != "T7" else np.array([o["liq_ok"] for o in rows])
        f = F[fl] & pop; ix = np.nonzero(pop)[0]
        res = {"flag": fl, "n": int(f.sum())}
        for nm, y in (("as_TK1029_33", y0), ("row_held_32", y1)):
            Xb = A.shuffle_counts(f[ix], y[ix], months[ix], np.random.default_rng(A.SEED), A.B)
            x = int(y[f].sum())
            res[nm] = dict(x=x, expected=round(float(y[pop].sum() * f.sum() / pop.sum()), 2), p_up=round((1 + int((Xb >= x).sum())) / (1 + A.B), 4), p_dn=round((1 + int((Xb <= x).sum())) / (1 + A.B), 4))
        out.append(res); print(json.dumps(res), flush=True)
    json.dump(out, open(out_json, "w"), indent=1)


if __name__ == "__main__":
    main(*sys.argv[1:4])
