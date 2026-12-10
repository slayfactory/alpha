#!/usr/bin/env python3
"""TK-986: L2 stream health per month: cadence, chain breaks, snapshots on one sampled hour per month (book_audit.cadence on the vendor orderbook file).

  python3 book_months.py <dl dir> <out json> <day:HH:SYM> [...]        (srv venv /data/tk931/venv)
"""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import book_audit as ba  # noqa: E402


def main():
    dl, out = sys.argv[1:3]
    res = []
    for c in sys.argv[3:]:
        day, hh, sym = c.split(":")
        B = ba.load_book(dl, day, [hh], sym)
        cd = ba.cadence(B)
        g = cd["msg_gap_E_ms"]
        res.append(dict(case=c, rows=cd["rows"], messages=cd["messages"], snapshot_rows=cd["snapshot_rows"], gap_p50=g.get(50, g.get("50")), gap_p99=g.get(99, g.get("99")), gap_max=g.get(100, g.get("100")),
                        msgs_per_s_p50=cd["messages_per_second_p50_p95_max"].get(50, cd["messages_per_second_p50_p95_max"].get("50")), chain_breaks=cd["chain_breaks"], gap_gt_1s=cd["gap_E_gt_1s"],
                        gap_gt_5s=cd["gap_E_gt_5s"], e_minus_tx_p50=cd["E_minus_TX_ms"].get(50, cd["E_minus_TX_ms"].get("50")), recv_minus_e_p50=cd["recv_minus_E_ms"].get(50, cd["recv_minus_E_ms"].get("50")),
                        recv_minus_e_p99=cd["recv_minus_E_ms"].get(99, cd["recv_minus_E_ms"].get("99")), u_monotone=cd["u_monotone"]))
        print(res[-1], flush=True)
        json.dump(res, open(out, "w"), indent=1, default=str)


if __name__ == "__main__":
    main()
