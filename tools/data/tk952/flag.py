#!/usr/bin/env python3
"""TK-952: flag TK-930 kept windows (the data of TK-930/935/937/938/940/950) that sit on defective CHFT data.

Per event (meta.jsonl, status ok): the sampled coin-hours of part 2 (out2.jsonl; trades are sampled at their hour and the hour before,
touches are not sampled) -> book class of its hours, CHFT trade ids missing vs Vision inside [t − 120 s, t + 60 s] (missing runs of
part 2), and the repeat factor of its trade rows (windows.csv).
usage: flag.py <meta.jsonl> <out2.jsonl> <windows.csv> <out csv>
"""
import csv
import datetime as dt
import json
import sys


def main(meta, out2, wins, outp):
    H = {}
    for ln in open(out2):
        r = json.loads(ln)
        H[(r["sym"], f"{r['day']}-{r['h']:02d}")] = r
    W = {(r["sym"], r["t"]): r for r in csv.DictReader(open(wins))}
    rows = []
    for ln in open(meta):
        m = json.loads(ln)
        if m.get("status") != "ok" or "t" not in m:
            continue
        t = int(m["t"])
        hrs = [H.get((m["sym"], h)) for h in m["hours"]]
        th = dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m-%d-%H")
        sampled = H.get((m["sym"], th)) is not None  # the event's own hour was sampled (part 2 samples trade hours only)
        miss = 0
        brk = 0
        for h in hrs:
            if not h:
                continue
            brk += h.get("brk", 0)
            for _, n, t0, t1 in ((h.get("trades") or {}).get("chft_missing_spans") or []):
                if t1 >= t - 120_000 and t0 <= t + 60_000:
                    miss += n
        w = W.get((m["sym"], str(m["t"])), {})
        rows.append(dict(sym=m["sym"], ev=m["ev"], src=m["src"], out=m["out"], day=m["day"], t=t, sampled=sampled, hours_breaks=brk,
                         trades_missing_in_window=miss, repeat=w.get("repeat", ""), zero_rows=w.get("zero", "")))
    with open(outp, "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=list(rows[0]))
        wr.writeheader()
        wr.writerows(rows)
    tr = [r for r in rows if r["ev"] == "trade"]
    print("events", len(rows), "trades", len(tr), "trades sampled", sum(r["sampled"] for r in tr),
          "trades with missing ids in window", sum(1 for r in tr if r["trades_missing_in_window"] > 0),
          "repeat>1.5", sum(1 for r in rows if r["repeat"] and float(r["repeat"]) > 1.5))


if __name__ == "__main__":
    main(*sys.argv[1:])
