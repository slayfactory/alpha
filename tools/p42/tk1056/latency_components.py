"""TK-1056 v4: what is measurable of the engine's order latency from stored srv material (no order was ever sent by the engine).
(1) /data/netwatch/<day>.jsonl series 'binance': TCP-connect RTT srv -> fstream.binance.com:443 (AWS), 1 probe a second, 13.11-14.12.
(2) /data/collect/binance/data/stats-trade*.jsonl: per 10-s window p50 / p99 of the lag exchange event time -> srv kernel receive stamp, 9 trade shards, 12.11-09.12.
Run on srv (stdlib only): systemd-run --wait --pipe /data/tk592/venv/bin/python latency_components.py"""
import datetime
import glob
import json
from collections import defaultdict


def q(a, p):
    a = sorted(a)
    return a[min(len(a) - 1, int(p * len(a)))]


rtt, n_all = [], 0
days = sorted(glob.glob("/data/netwatch/20*.jsonl"))
for f in days:
    for ln in open(f):
        try:
            r = json.loads(ln)
        except ValueError:
            continue
        if r.get("n") != "binance":
            continue
        n_all += 1
        if r.get("rtt") is not None:
            rtt.append(r["rtt"])
print(f"RTT srv -> binance fstream (TCP connect, 1/s): files {days[0][-16:-6]} .. {days[-1][-16:-6]}, probes {n_all}, answered {len(rtt)} ({100 * (1 - len(rtt) / n_all):.2f} % null)")
print("  ms p50 %.1f p90 %.1f p99 %.1f p99.9 %.1f" % tuple(q(rtt, x) for x in (.5, .9, .99, .999)))
P50, P99, TS = [], [], []
for f in sorted(glob.glob("/data/collect/binance/data/stats-trade*.jsonl")):
    for ln in open(f):
        try:
            r = json.loads(ln)
        except ValueError:
            continue
        if r.get("lag_p50_ms") is None or r.get("lag_p99_ms") is None:
            continue
        P50.append(r["lag_p50_ms"]); P99.append(r["lag_p99_ms"]); TS.append(r["ts_ms"])
d = lambda t: datetime.datetime.fromtimestamp(t / 1000, datetime.timezone.utc).strftime("%Y-%m-%d")
print(f"collector trade lag (exchange event time -> srv receive), 10-s windows {len(P50)}, {d(min(TS))} .. {d(max(TS))}")
print("  window p50 across windows: p10 %.1f p50 %.1f p90 %.1f p99 %.1f ms" % tuple(q(P50, x) for x in (.1, .5, .9, .99)))
print("  window p99 across windows: p10 %.1f p50 %.1f p90 %.1f p99 %.1f ms" % tuple(q(P99, x) for x in (.1, .5, .9, .99)))
print("  share of windows with p50 > 300 ms %.3f, p99 > 300 ms %.3f, p99 > 1000 ms %.3f" % (sum(x > 300 for x in P50) / len(P50), sum(x > 300 for x in P99) / len(P99), sum(x > 1000 for x in P99) / len(P99)))
M = defaultdict(lambda: ([], []))
for a, b, t in zip(P50, P99, TS):
    M[d(t)[:7]][0].append(a); M[d(t)[:7]][1].append(b)
for k in sorted(M):
    print(f"  {k}: windows {len(M[k][0])}, p50 med {q(M[k][0], .5):.0f} p90 {q(M[k][0], .9):.0f}, p99 med {q(M[k][1], .5):.0f} p90 {q(M[k][1], .9):.0f}")
