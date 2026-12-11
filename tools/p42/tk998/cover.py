#!/usr/bin/env python3
"""TK-998 step 0 (data check): does the stored 1-s tape (TK-991 tape75, base exit + 15 min) cover the path of the WIDE-STOP / FAR-TAKE cells' trades up to their exit?

  python3 cover.py /data/tk985/p3/run /data/tk991/tape75 <out.json>     (srv; needs /data/tk985/code-s1b-a3 on the path)

Per cell (line x stop x take): the cell's first-come trades (`ev_tape.load_cell`), matched to the tape by (sym, sig); for each: tape end (ms) vs the cell exit, vs entry + 600 s (the stalled-exit age).
"""
from __future__ import annotations

import json
import sys

sys.path.insert(0, "/data/tk985/code-s1b-a3")
import ev_tape as T  # noqa: E402

STOPS = ("2p5", "4p0", "10p0")
TAKES = ("1", "2")


def cell_name(line: str, s: str, m: str) -> str:
    if s == "2p5" and m == "1":
        return "x_e25_cn" if line == "K0N" else "k5n_e25"
    return f"{'cn' if line == 'K0N' else 'k5'}_s{s}_m{m}"


def main(root: str, tape: str, outp: str):
    metas = {}
    for ln in open(f"{tape}/meta.jsonl", encoding="utf-8"):
        m = json.loads(ln)
        if m.get("n", 0) > 0 and not m.get("iso"):
            metas[m["id"]] = m
    res = {}
    for line in ("K0N", "K5N"):
        for s in STOPS:
            for m in TAKES:
                cn = cell_name(line, s, m)
                rows = T.load_cell(root, cn)
                fc = [r for r in rows if r["fc"]]
                hit = [r for r in fc if f"{r['sym']}-{r['sig']}" in metas]
                cov_exit = cov600 = 0
                for r in hit:
                    mt = metas[f"{r['sym']}-{r['sig']}"]
                    tape_end = (mt["b0"] + mt["n"]) * 1000
                    cov_exit += tape_end >= r["ext"]
                    cov600 += tape_end >= r["ent"] + 600_000
                st = [r for r in fc if r["kind"] == "stop"]
                res[cn] = dict(rows=len(rows), fc=len(fc), tape=len(hit), cover_exit=cov_exit, cover_600=cov600, stops=len(st),
                               stops_tape=sum(1 for r in st if f"{r['sym']}-{r['sig']}" in metas),
                               fc_pnl=sum(r["pnl"] for r in fc) / 25.0)
                print(cn, res[cn])
    json.dump(res, open(outp, "w"))


if __name__ == "__main__":
    main(*sys.argv[1:4])
