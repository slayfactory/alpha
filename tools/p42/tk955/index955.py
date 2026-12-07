#!/usr/bin/env python3
"""TK-955: <out>/index.csv — one row per setup (the last meta line per (sym, anchor)) with its file and coverage; a summary to stdout.

  python3 index955.py <tk955 out>
"""
import collections
import csv
import json
import sys

COV = ["gaps_in_window", "gaps_before_w0", "checkpoints_in_window", "unverified_s", "window_s", "verified_from_rel_w0", "exact", "trades_zero_dropped",
       "trades_dup_ids_dropped", "trade_id_holes", "trade_id_max_hole", "out_of_band", "tk952_month"]
COLS = ["sym", "ev", "src", "w", "out", "kind", "pnl", "day", "anchor", "t", "w0", "w1", "L", "L_src", "status", "file", "bytes", "rows", "trades", "liqs",
        "ob_missing", "tr_missing", "liq_absent_hours", "tk952_flagged_hours", "unverified_spans", "crossed_msgs_hours"] + COV


def main(out):
    last = {}
    for ln in open(f"{out}/meta.jsonl"):
        m = json.loads(ln)
        last[(m["sym"], int(m["anchor"]))] = m
    rows = []
    for m in last.values():
        c = m.get("cov", {})
        r = {k: m.get(k, "") for k in COLS[:20]}
        r["crossed_msgs_hours"] = m.get("crossed_msgs_hours", "")
        r.update({k: c.get(k, "") for k in COV})
        r["ob_missing"] = " ".join(c.get("ob_missing", []))
        r["tr_missing"] = " ".join(c.get("tr_missing", []))
        r["liq_absent_hours"] = len(c.get("liq_absent_hours", []))
        r["tk952_flagged_hours"] = sum(1 for f in c.get("tk952", []) if (f.get("brk") or 0) > 0 or (f.get("tr_missing_ids") or 0) > 0)
        r["unverified_spans"] = json.dumps(c.get("unverified_spans_rel_w0", []))
        rows.append(r)
    rows.sort(key=lambda r: (r["sym"], int(r["anchor"])))
    with open(f"{out}/index.csv", "w", newline="") as f:
        wr = csv.DictWriter(f, COLS)
        wr.writeheader()
        wr.writerows(rows)
    st = collections.Counter((r["ev"], r["src"], r["status"]) for r in rows)
    print("setups", len(rows), "·", "; ".join(f"{'/'.join(k)} {v}" for k, v in sorted(st.items())))
    ok = [r for r in rows if r["file"]]
    if ok:
        b = sum(int(r["bytes"]) for r in ok)
        print(f"files {len(ok)} · {b / 1e9:.2f} GB · rows {sum(int(r['rows']) for r in ok):,} · trades {sum(int(r['trades']) for r in ok):,} · liqs {sum(int(r['liqs']) for r in ok):,}")
        print(f"window min: p50 {sorted(float(r['window_s']) for r in ok)[len(ok) // 2] / 60:.1f} · max {max(float(r['window_s']) for r in ok) / 60:.1f}")
        print(f"with chain breaks in window {sum(1 for r in ok if int(r['gaps_in_window'] or 0))} · unverified > 0 s {sum(1 for r in ok if float(r['unverified_s'] or 0) > 0)}"
              f" · ob hour missing {sum(1 for r in ok if r['ob_missing'])} · trades hour missing {sum(1 for r in ok if r['tr_missing'])}"
              f" · zero rows dropped {sum(int(r['trades_zero_dropped'] or 0) for r in ok):,} in {sum(1 for r in ok if int(r['trades_zero_dropped'] or 0))}"
              f" · repeated ids dropped {sum(int(r['trades_dup_ids_dropped'] or 0) for r in ok):,} in {sum(1 for r in ok if int(r['trades_dup_ids_dropped'] or 0))}"
              f" · trade-id holes > 0 {sum(1 for r in ok if int(r['trade_id_holes'] or 0))} · out of band {sum(1 for r in ok if r['out_of_band'] is True)}"
              f" · exact (from a checkpoint) {sum(1 for r in ok if r['exact'] is True)} · TK-952 flagged {sum(1 for r in ok if r['tk952_flagged_hours'])}")


if __name__ == "__main__":
    main(sys.argv[1])
