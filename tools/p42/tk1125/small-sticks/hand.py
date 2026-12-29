# Glue: TK-1125 H-633 (`kb/task/TK-1125/small-sticks.md`), the hand check of ten S lots of SET at 4 ms (five largest wins, five
# largest losses): prints the raw tape around each, to be read against the lot by eye. The prints come from the reader of
# `book second-orders --show` (its other inputs are H-621's stored runs). usage: python3 hand.py <lots.tsv of the tables at 4 ms>
import csv
import subprocess
import sys
from datetime import datetime, timezone

W, H = "/tmp/tk1125-ss", "/tmp/tk1125-po"
BIN, TAPE = W + "/bin/alpha-wickentry", "/data/p42-tk599/tick-store"
RANGES = {
    "2026-02-01_2026-07-31": ("fj", "/data/tk1125/newdays/2026-02-01_2026-07-31", "2026-02-01", "2026-07-31", "list3-4.h.tsv"),
    "2026-10-01_2026-12-18": ("oct", "/data/tk1125/newdays/2026-10-01_2026-12-18-warm", "2026-10-01", "2026-12-18", "list1-4.h.tsv"),
}


def prints(rng, coin, lo, hi):
    name, ctx, frm, to, crossed = RANGES[rng]
    cmd = [BIN, "book", "second-orders", "--raw", f"{H}/{name}/run4b/p0", "--news", f"{H}/{name}/new4/sn/p0",
           "--raw-cell", "9101", "--news-cell", "7101", "--row", "9201:a", "--from", frm, "--to", to,
           "--crossed", f"{H}/{name}/{crossed}", "--ticks", ctx + "/ctx-db", "--tape", TAPE, "--threads", "1",
           "--out", W + "/show", "--show", f"{coin}:{lo}:{hi}"]
    out = subprocess.run(cmd, capture_output=True, text=True, check=True).stdout
    return [(int(t), float(p), float(u)) for t, p, u, _ in (x.split("\t") for x in out.splitlines() if x[:1].isdigit())]


def shown(t0, r):
    return "none" if r is None else f"{r[0] - t0:+d}ms {r[1]:.6g} {r[2]:.0f}$"


with open(sys.argv[1]) as f:
    lots = [x for x in csv.DictReader(f, delimiter="\t") if x["row"] == "SET" and x["stream"] == "S"]
seen, picked = set(), []
for way in (True, False):
    n = 0
    for x in sorted(lots, key=lambda x: float(x["pnl"]), reverse=way):
        key = (x["coin"], x["t_in_ms"])
        if key in seen or n == 5:
            continue
        seen.add(key)
        picked.append(x)
        n += 1

for x in picked:
    sd, p_in, stop = int(x["sd"]), float(x["p_in"]), float(x["stop"])
    t_arrive, t_in, t_out = int(x["t_arrive_ms"]), int(x["t_in_ms"]), int(x["t_out_ms"])
    rows = prints(x["range"], x["coin"], t_in - 900000, max(t_out, t_in) + 300)
    send = t_arrive - 4
    before = [r for r in rows if r[0] <= send]
    # the blow as the engine counts it: the first print 3 % or more from the last print 1 s or more before it (the last one before this
    # send, 60 s apart at least), its size from that reference print to the extreme up to the send
    j, found, quiet = 0, None, None
    for k, r in enumerate(before):
        while j + 1 < len(before) and before[j + 1][0] <= r[0] - 1000:
            j += 1
        if before[j][0] <= r[0] - 1000 and sd * (r[1] / before[j][1] - 1) <= -0.03 and (quiet is None or r[0] - quiet > 60000):
            found, quiet = (j, k), r[0]
    if found is None:
        print(f"{x['coin']} {x['t_in_ms']}: NO BLOW OF 3 % FOUND IN THE 60 s BEFORE THE SEND")
        continue
    j, k = found
    ext = (min if sd > 0 else max)(r[1] for r in before[k:])
    blow = abs(ext / before[j][1] - 1.0) * 100
    bounce = abs(before[-1][1] / ext - 1.0) * 100
    through = next((r for r in rows if r[0] > t_arrive and sd * (p_in - r[1]) > 0), None)
    early = next((r for r in rows if send < r[0] <= t_arrive and sd * (p_in - r[1]) > 0), None)
    last = next((r for r in reversed(rows) if r[0] <= t_out), None)
    print(f"{datetime.fromtimestamp(t_in / 1000, timezone.utc):%d.%m %H:%M} {x['coin']} {'long' if sd > 0 else 'short'} pnl {float(x['pnl']):.2f}$ size {float(x['size']):.0f} "
          f"net {float(x['net']) * 100:.2f}% p_in {p_in:.6g} stop {stop:.6g} ({abs(stop / p_in - 1) * 100:.2f}%)")
    print(f"   send {send} blow print {before[k][0] - send:+d}ms, blow {blow:.2f}% to the extreme {ext:.6g}, back {bounce:.2f}% at the send; "
          f"prints through our price between send and arrival: {shown(t_arrive, early)}")
    print(f"   first print through our price after arrival: {shown(t_arrive, through)}; engine fill {t_in - t_arrive:+d}ms; "
          f"exit {t_out - t_in:+d}ms after the fill, print at it: {shown(t_out, last)}")
