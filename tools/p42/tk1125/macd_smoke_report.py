#!/usr/bin/env python3
"""TK-1125 MACD exit smoke report (runs on srv): the lots of NAORISUSDT (short, entry 19:56:00.292) and TAKEUSDT (long, 19:56:01.365) of 18.12.2026 GMT+4 from fills.tsv (+ macd-shape.tsv when the run has it), and the per-block net of the book.
usage: macd_smoke_report.py <out dir>"""
import csv, sys, datetime as dt
d = sys.argv[1]
GMT4 = dt.timezone(dt.timedelta(hours=4))
def clock(ms):
    t = dt.datetime.fromtimestamp(int(ms) / 1000, GMT4)
    return t.strftime("%H:%M:%S.") + "%03d" % (int(ms) % 1000)
def rows(name):
    try:
        lines = [l for l in open(f"{d}/{name}", newline="") if not l.startswith("#")]
        return list(csv.DictReader(lines, delimiter="\t"))
    except FileNotFoundError:
        return []
shape = {(r["coin"], r["pos"], r["lot"]): r for r in rows("macd-shape.tsv")}
day = dt.datetime(2026, 12, 18, 19, 55, tzinfo=GMT4).timestamp() * 1000
for r in rows("fills.tsv"):
    if r["coin"] in ("NAORISUSDT", "TAKEUSDT") and day <= int(r["t_in_ms"]) < day + 120_000:
        s = shape.get((r["coin"], r["pos"], r["lot"]), {})
        print(r["coin"], "lot", r["lot"], "sd", r["sd"], "in", clock(r["t_in_ms"]), r["p_in"], "out", clock(r["t_out_ms"]), r["p_out"], "how", r["how"], "net_bps %.2f" % float(r["net_bps"]), "net_usd %.3f" % float(r["net_usd"]),
              "| sig", clock(s["mx_t_sig_ms"]) if s.get("mx_t_sig_ms", "0") not in ("", "0") else "-", s.get("mx_sig_close", ""), "kind", s.get("mx_kind", ""))
net = {}
for r in rows("book.tsv"):
    net[(r["cell"], r["block"])] = (r["net"], r["n_pos"], r["n_fills"], r.get("n_end", ""))
print("book by block (net $, positions, lots, end-of-tape lots):", {k[1]: (round(float(v[0]), 2), v[1], v[2], v[3]) for k, v in net.items()}, "total", round(sum(float(v[0]) for v in net.values()), 2))
