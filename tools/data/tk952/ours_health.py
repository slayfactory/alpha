#!/usr/bin/env python3
"""TK-952: our Binance collector's own gaps over a time range — from its minute series and shard event logs (not from its counters
alone: minutes with no series row = the process was not running).
usage: ours_health.py <collector data root> <from ISO> <to ISO> <out json>
"""
import collections
import datetime as dt
import glob
import json
import os
import sys


def ms(s):
    return int(dt.datetime.fromisoformat(s).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def merge(mins):
    out = []
    for m in sorted(mins):
        if out and out[-1][1] == m:
            out[-1][1] = m + 60
        else:
            out.append([m, m + 60])
    return out


def main(root, a, b, outp):
    t0, t1 = ms(a) // 1000, ms(b) // 1000
    seen, bad, lost_ms, lost_ids, gaps, pause = set(), {}, 0, 0, 0, 0
    starts = []
    for ln in open(os.path.join(root, "series-minutes.jsonl")):
        try:
            r = json.loads(ln)
        except ValueError:
            continue
        if "start" in r:
            starts.append(r)
            continue
        t = r.get("t")
        if t is None or not (t0 <= t < t1):
            continue
        if "lost_ms" in r and "lost_ms_late" not in r:
            seen.add(t)
        lm = r.get("lost_ms", 0) + r.get("lost_ms_late", 0)
        li = r.get("lost_ids", 0) + r.get("lost_ids_late", 0)
        g = r.get("gaps", 0) + r.get("gaps_late", 0)
        p = r.get("pause_ms", 0) + r.get("pause_ms_late", 0)
        lost_ms, lost_ids, gaps, pause = lost_ms + lm, lost_ids + li, gaps + g, pause + p
        if lm or li or g or p:
            x = bad.setdefault(t, [0, 0, 0, 0])
            for i, v in enumerate((lm, li, g, p)):
                x[i] += v
    absent = [m for m in range(t0 - t0 % 60, t1, 60) if m not in seen]
    ev = collections.Counter()
    ev_shard = collections.defaultdict(collections.Counter)
    for f in glob.glob(os.path.join(root, "events-*.jsonl")):
        sh = os.path.basename(f)[7:-6]
        for ln in open(f):
            try:
                r = json.loads(ln)
            except ValueError:
                continue
            if t0 * 1000 <= r.get("ts_ms", 0) < t1 * 1000:
                ev[r.get("ev")] += 1
                ev_shard[sh][r.get("ev")] += 1
    res = {
        "range": [a, b], "minutes": (t1 - t0) // 60, "minutes_no_series_row": len(absent),
        "no_series_windows_utc": [[dt.datetime.fromtimestamp(x, dt.timezone.utc).strftime('%Y-%m-%dT%H:%M'), (y - x) // 60] for x, y in merge(absent)],
        "minutes_with_loss": len(bad), "lost_ms_total": lost_ms, "lost_ids_total": lost_ids, "gaps_total": gaps, "pause_ms_total": pause,
        "loss_windows_utc": [[dt.datetime.fromtimestamp(x, dt.timezone.utc).strftime('%Y-%m-%dT%H:%M'), (y - x) // 60] for x, y in merge(bad)][:100],
        "loss_minutes_by_hour_utc": {k: v for k, v in sorted(collections.Counter(
            dt.datetime.fromtimestamp(t, dt.timezone.utc).strftime("%m-%d %H") for t in bad).items())},
        "lost_ms_by_hour_utc": {k: v for k, v in sorted(sum((collections.Counter({dt.datetime.fromtimestamp(t, dt.timezone.utc).strftime("%m-%d %H"): x[0]})
                                                             for t, x in bad.items()), collections.Counter()).items())},
        "events": dict(ev), "events_by_shard": {k: dict(v) for k, v in ev_shard.items()},
        "starts": [s for s in starts if t0 <= s.get("start", 0) // (1000 if s.get("start", 0) > 1e11 else 1) < t1],
    }
    json.dump(res, open(outp, "w"), indent=1)
    print(json.dumps({k: v for k, v in res.items() if k not in ("events_by_shard", "loss_windows_utc")})[:3000])


if __name__ == "__main__":
    main(*sys.argv[1:])
