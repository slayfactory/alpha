"""TK-1037 Gate 0 a (binding before stage B): an independent re-scan of the TK-1029 retest classification on all 615 base rows.

Independent = a different tick reader (`ev_tape.Store.span`, not the TK-1026 `collect.path`) and a different algorithm (one forward pass, exact integer
arithmetic, no float thresholds), taking only (period, sym, ent, ext, level_e8) from `retests.csv` and recomputing break / band entry / class / peak / leave.
Definition = the docstring of `tools/p42/tk1029/retests.py` (break = first print <= L x 0,99 within 60 min of `ent`; band entry `t_in` = first later print
>= L x 0,997 inside the same 60 min; then held = a print <= running peak x 0,997 before any print > L x 1,005, failed = the reverse, open = neither on the path).
The path = `ent` .. max(ent + 25 h, ext + 24 h) for a trade shorter than 6 h, else ent + 25 h (the TK-1029 reader), clipped by the isolation line.
usage: python rescan_1029.py <retests.csv> <out.json>"""
import csv, json, os, sys
import numpy as np
sys.path.insert(0, os.environ.get("EVTAPE", "/data/tk985/code-s1b-a3"))
import ev_tape as T

MIN, H = 60_000, 3_600_000


def scan(t, p, a, L):
    """-> dict(cls, t_break, t_in, p_in, t_peak, p_peak, t_leave, p_leave); one forward pass over the prints (t, p), integer arithmetic only."""
    out = dict(cls="", t_break="", t_in="", p_in="", t_peak="", p_peak="", t_leave="", p_leave="")
    win_end = a + 60 * MIN
    phase, peak, i_peak = 0, 0, -1
    n = len(t)
    for i in range(n):
        ti, pi = int(t[i]), int(p[i])
        if phase == 0:
            if ti > win_end:
                out["cls"] = "nobreak"; return out
            if 1000 * pi <= 990 * L:
                out["t_break"] = ti; phase = 1
        elif phase == 1:
            if ti > win_end:
                out["cls"] = "noreturn"; return out
            if 1000 * pi >= 997 * L:
                out["t_in"], out["p_in"] = ti, pi
                phase, peak, i_peak = 2, pi, i
                if 1000 * pi > 1005 * L:        # the TK-1029 definition scans the path FROM t_in inclusive: a first band print already above the band top = failed at t_in
                    out["cls"], out["t_leave"], out["p_leave"] = "failed", ti, pi
                    break
        else:
            if 1000 * pi > 1005 * L:
                out["cls"], out["t_leave"], out["p_leave"] = "failed", ti, pi
                break
            if 1000 * pi <= 997 * peak:
                out["cls"], out["t_leave"], out["p_leave"] = "held", ti, pi
                break
            if pi > peak:
                peak, i_peak = pi, i
    else:
        out["cls"] = "nobreak" if phase == 0 else ("noreturn" if phase == 1 else "open")
    if phase == 2:
        out["t_peak"], out["p_peak"] = int(t[i_peak]), int(p[i_peak])
    return out


def main(src, out_json):
    rows = list(csv.DictReader(open(src, encoding="utf-8")))
    S = {"2025": T.Store(T.ROOT25, T.ROOT26), "2026": T.Store(T.ROOT26, T.ROOT25)}
    rows.sort(key=lambda r: (r["period"], r["sym"], int(r["ent"])))
    bad, late, cnt, cnt_csv, nodata = [], [], {}, {}, 0
    fields = ("cls", "t_break", "t_in", "p_in", "t_peak", "p_peak", "t_leave", "p_leave")
    for k, r in enumerate(rows):
        a, b, L = int(r["ent"]), int(r["ext"]), int(r["level_e8"])
        end = max(a + 25 * H, b + 24 * H) if (b - a) <= 6 * H else a + 25 * H
        t, p, _v, _bs, okd = S[r["period"]].span(r["sym"], a, end)
        if len(t) == 0:
            nodata += 1
        o = scan(t, p, a, L)
        cnt[o["cls"]] = cnt.get(o["cls"], 0) + 1
        cnt_csv[r["cls"]] = cnt_csv.get(r["cls"], 0) + 1
        # TK-1029 writes t_break / t_in ... only for classes that got a band entry (held / failed / open); for nobreak / noreturn those columns are blank by design
        cmp_fields = fields if r["cls"] in ("held", "failed", "open") else ("cls",)
        diff = [f for f in cmp_fields if str(o[f]) != str(r[f] if r[f] != "" else "")]
        if diff:
            bad.append(dict(id=f'{r["sym"]}_{r["ent"]}', period=r["period"], csv={f: r[f] for f in fields}, rescan={f: str(o[f]) for f in fields}, diff=diff, ent_gap_days_missing=sum(1 for v in okd.values() if not v)))
        if o["t_leave"] != "" and o["t_leave"] - a > 25 * H:
            late.append(dict(id=f'{r["sym"]}_{r["ent"]}', cls=o["cls"], leave_h=round((o["t_leave"] - a) / H, 2)))
        if k % 100 == 0:
            print(k, len(rows), flush=True)
    res = dict(rows=len(rows), nodata=nodata, counts_csv=cnt_csv, counts_rescan=cnt, mismatched_rows=len(bad), mismatches=bad,
               class_changes=sum(1 for x in bad if "cls" in x["diff"]), t_in_changes=sum(1 for x in bad if "t_in" in x["diff"]),
               leave_after_25h=late)
    json.dump(res, open(out_json, "w"), ensure_ascii=False, indent=1)
    print(json.dumps({k: v for k, v in res.items() if k != "mismatches"}, ensure_ascii=False), flush=True)
    print("MISMATCH ROWS", len(bad), flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:3])
