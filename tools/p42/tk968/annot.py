#!/usr/bin/env python3
"""TK-968 Fable 968-B (critic fable-all-adjudication @ 223157b15): carry the TK-955 window format into info.jsonl.
exact = cov.exact (a provider snapshot at or before the window start and no gap after it); wu_min = warm-up age at the signal, minutes since
the replay start or the last chain break (gap) before the signal. Join on (sym, t); in place.
    python3 annot.py /data/tk955/win/meta.jsonl /data/tk968/full2/info.jsonl"""
import collections
import json
import sys


def main(meta, info):
    M = {}
    for l in open(meta):
        r = json.loads(l)
        c = r.get("cov") or {}
        w0 = r["w0"]
        st = w0 + c.get("replay_start_rel_w0", 0)
        for g in c.get("gaps_rel_ms") or []:
            if w0 + g <= r["t"]:
                st = max(st, w0 + g)
        M[(r["sym"], r["t"])] = dict(exact=bool(c.get("exact")), wu_min=round((r["t"] - st) / 60_000, 2))
    rows, cnt = [], collections.Counter()
    for l in open(info):
        r = json.loads(l)
        m = M.get((r.get("sym"), r.get("t")))
        if m and "err" not in r:
            r.update(m)
            cnt[(r.get("yr") or r.get("day", "")[:4], m["exact"])] += 1
        elif "err" not in r:
            cnt["unmatched"] += 1
        rows.append(json.dumps(r, default=float))
    open(info, "w").write("\n".join(rows) + "\n")
    print("annotated", dict(cnt), flush=True)
    if cnt["unmatched"]:
        raise SystemExit(f"{cnt['unmatched']} setups without TK-955 meta")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
