#!/usr/bin/env python3
"""TK-986 item 6 + 8 report: monthly means per sampled day of the event counts of ev_counts.py (market-wide, c539 coins with a readable day), and the 1-s-bar blind spots.

  python3 ev_counts_report.py <ev_counts.csv> <out md>
"""
import collections
import csv
import sys


def main():
    rows = list(csv.DictReader(open(sys.argv[1])))
    cols = [c for c in rows[0] if c not in ("sym", "date")]
    day = collections.defaultdict(collections.Counter)
    ncd = collections.Counter()
    for r in rows:
        for c in cols:
            day[r["date"]][c] += int(r[c])
        if r["sym"] != "BTCUSDT_3sigma":
            ncd[r["date"]] += 1
    mon = collections.defaultdict(list)
    for d in sorted(day):
        mon[d[:7]].append(d)
    out = ["| month | sampled days | coins / day | stop-hunt wicks / day (up + down) | break starts / day | failed share of evaluable | sweeps (>= 3 same-ms rows, >= 20 bps) / day | same-ms >= 3-row groups / day | absorption windows / day (share of evaluable) | BTC >= 3 sigma minutes / day |",
           "|---|---|---|---|---|---|---|---|---|---|"]
    out2 = ["| month | seconds with both taker sides | rows in such seconds | seconds with range >= 10 bps | of those: path hidden (|last - first| < half the range) | rows sharing their ms with another row |", "|---|---|---|---|---|---|"]
    for m in sorted(mon):
        ds = mon[m]; n = len(ds)
        a = lambda c: sum(day[d][c] for d in ds) / n  # noqa: E731
        fs = sum(day[d]["fail_up"] + day[d]["fail_dn"] for d in ds); ev = sum(day[d]["brk_up_eval"] + day[d]["brk_dn_eval"] for d in ds)
        out.append(f"| {m} | {n} | {sum(ncd[d] for d in ds) / n:.0f} | {a('wick_up') + a('wick_dn'):.0f} | {a('brk_up') + a('brk_dn'):.0f} | {fs / max(ev, 1):.3f} | {a('sweep_buy') + a('sweep_sell'):.1f} | {a('grp3_buy') + a('grp3_sell'):.0f} | {a('abs_win'):.0f} ({a('abs_win') / max(a('abs_eval'), 1):.3f}) | {a('btc_up') + a('btc_dn'):.1f} |")
        out2.append(f"| {m} | {a('sec_mixed') / max(a('sec_rows'), 1):.3f} | {a('rows_mixed') / max(a('rows'), 1):.3f} | {a('sec_rng10') / max(a('sec_rows'), 1):.4f} | {a('sec_rng10_hid') / max(a('sec_rng10'), 1):.3f} | {a('rows_multi') / max(a('rows'), 1):.3f} |")
    c = day["2025-10-10"]
    out += ["", "Cascade day 2025-10-10: " + ", ".join(f"{k} {c[k]}" for k in ("wick_up", "wick_dn", "brk_up", "brk_dn", "sweep_buy", "sweep_sell", "abs_win", "btc_up", "btc_dn")) + f"; coins {ncd['2025-10-10']}", ""]
    open(sys.argv[2], "w").write("\n".join(out + [""] + out2) + "\n")
    print("\n".join(out + [""] + out2))


if __name__ == "__main__":
    main()
