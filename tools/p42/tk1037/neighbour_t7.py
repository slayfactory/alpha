"""TK-1037 stage A, neighbour of the one cell that reached «partial» (T7 x FAILED): T7 strict = >= 2 short-liquidation prints in 300 s (protocol §16.2).
Reuses stage_a (load, shuffle_counts, twin_count, year_sides); same population (T7 rows with the liquidation hours present), same seed and shuffle count."""
import csv, json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stage_a as A


def main(retests_csv, s_ret, out_json):
    R = {f'{r["sym"]}_{r["ent"]}': dict(r, month=__import__("datetime").datetime.fromtimestamp(int(r["t_in"]) / 1000, __import__("datetime").timezone.utc).strftime("%Y-%m") if r["t_in"] else "") for r in csv.DictReader(open(retests_csv))}
    rows = A.load(s_ret, R)
    N = len(rows)
    A.y_failed = y = np.array([1 if o["cls"] == "failed" else 0 for o in rows])
    months = np.array([o["month"] for o in rows]); years = np.array([o["per"] for o in rows])
    pop = np.array([o["liq_ok"] for o in rows])
    base_f = A.flags(rows)["T7"] & pop
    assert int(base_f.sum()) == 87 and int(pop.sum()) == 366
    rng = np.random.default_rng(A.SEED)
    out = []
    for name, thr in (("T7 strict (>= 2 prints)", 2),):
        f = np.array([bool(o["liq_ok"] and o["liq"] >= thr) for o in rows])
        n = int(f.sum()); Np = int(pop.sum()); Ky = int(y[pop].sum()); x = int(y[f].sum()); e = Ky * n / Np
        ix = np.nonzero(pop)[0]
        Xb = A.shuffle_counts(f[ix], y[ix], months[ix], rng, A.B)
        p_up = (1 + int((Xb >= x).sum())) / (1 + A.B); p_dn = (1 + int((Xb <= x).sum())) / (1 + A.B)
        tw = A.twin_count(rows, pop, n, y, "ret10_bps", "top", range(N))
        ys = A.year_sides(f, y, pop, years)
        out.append(dict(cell=name, n=n, pop=Np, failed_in_flagged=x, expected=round(e, 1), shuffle_5_50_95=[float(v) for v in np.percentile(Xb, [5, 50, 95])],
                        p_up=round(p_up, 4), p_dn=round(p_dn, 4), twin_ret10=tw, years={k: list(v) for k, v in ys.items()},
                        held_lost=int(n - x), failed_caught=x, same_year_up=all(v[0] == "up" for v in ys.values())))
        print(json.dumps(out[-1], ensure_ascii=False), flush=True)
    json.dump(out, open(out_json, "w"), ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main(*sys.argv[1:4])
