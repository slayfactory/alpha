"""TK-965: summary of the data completeness table (stream/completeness.csv + book_top_hist.json) and sizes.
Usage (srv): python3 tk965_summary.py /data/tk965/stream /data/tk965/raw"""
import json
import os
import sys

import pandas as pd


def du(p):
    return sum(os.path.getsize(os.path.join(r, f)) for r, _, fs in os.walk(p) for f in fs)


out, raw = sys.argv[1], sys.argv[2]
c = pd.read_csv(f"{out}/completeness.csv")
nh = c["hour"].nunique()
print("hours", nh)
for t, g in c[c.type != "book_check"].groupby("type", sort=False):
    miss = (g.rows == 0).sum()
    gg = g[g.rows > 0]
    print(f"{t:14s} rows {int(g.rows.sum()):>12,} missing_hours {miss:>3} hours_with_gap>5s {(gg.gaps5s > 0).sum():>3} max_gap_s {gg.max_gap_s.max():>8} "
          f"size {du(f'{raw}/chft/{t}') / 1e9:.2f} GB")
b = c[c.type == "book_check"]
s = b[["rows", "snapshots", "chain_breaks", "crossed_msgs", "trade_groups", "top_equal", "top_impossible", "top_deeper"]].clip(lower=0).sum()
print("book msgs {:,} snapshots {} chain_breaks {} crossed_msgs {} | trade groups {:,}: top equal {:.1%}, deeper {:.1%}, better-than-top {:.1%}".format(
    int(s.rows), int(s.snapshots), int(s.chain_breaks), int(s.crossed_msgs), int(s.trade_groups), s.top_equal / s.trade_groups,
    s.top_deeper / s.trade_groups, s.top_impossible / s.trade_groups))
print("hours with chain breaks:", b[b.chain_breaks > 0][["hour", "chain_breaks"]].values.tolist()[:20])
print("hours with crossed:", b[b.crossed_msgs > 0][["hour", "crossed_msgs"]].values.tolist()[:20])
print(json.load(open(f"{out}/book_top_hist.json")))
print("stream size {:.2f} GB, vision {:.2f} GB, rest {:.4f} GB".format(du(out) / 1e9, du(f"{raw}/vision") / 1e9, du(f"{raw}/rest") / 1e9))
