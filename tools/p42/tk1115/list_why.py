#!/usr/bin/env python3
"""TK-1116 — why the rows of a signal list did or did not trade (printed by `build_set.sh` in list mode, next to «list rows / signals / without a trade»).

  list_why.py <set dir> <config id> <window> [<window> …]

Reads what the engine run of the base line already wrote in `<set>/<w>/engine/<id>/`: `meta.json` (signals, trades, the portfolio's rejections `rej_[consumed, busy, coin_pause, global_pause, cap, no_outcome]`
and the entry mode `ent_w_ms` / `ent_x_bp` in the params string), `short-entryrej.csv` (the entry rule's refusals with the reason: `stale` — no taker print of the side within `ew` ms before sig_ms + lat;
`beyond` — that print is on the wrong side of the level by more than `ex` bps; `zone` — it is above the zone top and the next print is not in the zone either), and `<w>/log` (the table's `walked rows`:
the rows that entered the table, 2 lots each). `no_outcome` of the portfolio is the entry rule's refusals. Writes `<set>/list-why.tsv` (one row a window) and prints the totals; a list of which fewer than half
the rows enter prints a WARN with the reasons, so a list that does not trade says why (the rehearsal of 16.12: 177 of 1 690 and 3 of 1 944 rows entered, nothing printed).
The helper reads files only; it never changes the set and its exit code is 0 (a missing file of a window is counted as «no data» and named).
"""
import csv
import json
import os
import re
import sys

FIELDS = ["window", "rows", "entered_table", "engine_trades", "level_spent", "busy", "pause", "cap", "refused_entry", "stale", "beyond", "zone"]
HALF = 0.5


def _read(path):
    try:
        with open(path, encoding="utf-8") as f:
            return f.read()
    except OSError:
        return None


def window_row(set_dir, cid, w):
    """One window: the counts, or `(None, why)` when a file is missing."""
    log = _read(os.path.join(set_dir, w, "log"))
    eng = os.path.join(set_dir, w, "engine", cid)
    meta = _read(os.path.join(eng, "meta.json"))
    if log is None or meta is None:
        return None, f"{w}: no log or engine/{cid}/meta.json"
    m = re.search(r"walked rows (\d+) against", log)
    if not m:
        return None, f"{w}: no «walked rows» line in the log"
    s = json.loads(meta).get("short") or {}
    rej = s.get("rej_[consumed,busy,coin_pause,global_pause,cap,no_outcome]") or [0] * 6
    why = {"stale": 0, "beyond": 0, "zone": 0}
    er = os.path.join(eng, "short-entryrej.csv")
    if os.path.exists(er):
        with open(er, encoding="utf-8", newline="") as f:
            for r in csv.DictReader(f):
                why[r["why"]] = why.get(r["why"], 0) + 1
    row = {
        "window": w,
        "rows": int(s.get("signals_total", 0)),
        "entered_table": int(m.group(1)),
        "engine_trades": int(s.get("trades", 0)),
        "level_spent": int(rej[0]),
        "busy": int(rej[1]),
        "pause": int(rej[2]) + int(rej[3]),
        "cap": int(rej[4]),
        "refused_entry": int(rej[5]),
        **why,
    }
    return row, None


def entry_keys(set_dir, cid, w):
    """`ew` / `ex` of the base line as the engine ran it (the params string of meta.json): the graph's `ent.tape` block sets them, the variant line need not name them."""
    meta = _read(os.path.join(set_dir, w, "engine", cid, "meta.json"))
    m = re.search(r"ent_w_ms: (\d+), ent_x_bp: (\d+)", meta or "")
    return (int(m.group(1)), int(m.group(2))) if m else None


def summarize(set_dir, cid, windows):
    rows, missing = [], []
    for w in windows:
        r, why = window_row(set_dir, cid, w)
        if r is None:
            missing.append(why)
        else:
            rows.append(r)
    tot = {k: sum(r[k] for r in rows) for k in FIELDS[1:]}
    with open(os.path.join(set_dir, "list-why.tsv"), "w", encoding="utf-8", newline="") as f:
        f.write("\t".join(FIELDS) + "\n")
        for r in rows:
            f.write("\t".join(str(r[k]) for k in FIELDS) + "\n")
    out = []
    n = tot["rows"]
    if n:
        out.append(
            f"list why: rows {n}, enter the table {tot['entered_table']} ({100 * tot['entered_table'] / n:.0f} %), engine trades of the base line {tot['engine_trades']}; "
            f"portfolio refused: level already spent {tot['level_spent']}, coin busy {tot['busy']}, pause {tot['pause']}, cap {tot['cap']}; "
            f"entry rule refused {tot['refused_entry']}: stale {tot['stale']}, beyond {tot['beyond']}, zone {tot['zone']} (per window: list-why.tsv)"
        )
        if tot["entered_table"] < HALF * n:
            ek = entry_keys(set_dir, cid, windows[0]) if windows else None
            ekt = f"ew={ek[0]} ex={ek[1]}" if ek else "ew / ex not read"
            out.append(
                f"build_set: WARN only {tot['entered_table']} of {n} list rows enter ({100 * tot['entered_table'] / n:.0f} %): the entry rule ({ekt}, ez=2 default) wants a taker print of the side within ew ms before "
                f"sig_ms + lat (stale {tot['stale']}), not on the wrong side of lp_e8 (beyond {tot['beyond']}) and not above the zone top (zone {tot['zone']}); a list that moves lp_e8 or sig_ms off "
                f"the real trigger print is mostly refused — the clock of such a list is a lower bound, its answer is not a test of the new level"
            )
    else:
        out.append("list why: no window had its engine files")
    for m in missing:
        out.append(f"build_set: list why: {m}")
    return out


def main(argv):
    if len(argv) < 4:
        print(__doc__.split("\n\n")[0], file=sys.stderr)
        return 2
    for line in summarize(argv[1], argv[2], argv[3:]):
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
