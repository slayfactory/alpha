#!/usr/bin/env python3
"""TK-1125 T1 raw-tape read, the per-position tables of README 6.8 (glue; every number comes from `exittape-rows.tsv`).

usage: exittape_detail.py ROWS.tsv OUT.md
Tables: (1) per class of position and month at m = 0 over the 16 parts (rows, `$` cached / tape); (2) the open positions of `r0-ph0` m = 0;
(3) the centre-lifted and gap-exit positions of the phase-750 pair at m = 0, per part; (4) the ten largest single corrections of the 16 parts at m = 0.
"""
import csv
import sys
from collections import defaultdict
from datetime import datetime, timezone


def when(ms):
    return "-" if ms in ("NA", "", None) else datetime.fromtimestamp(int(ms) / 1000, tz=timezone.utc).strftime("%m-%d %H:%M")


def hrs(a, b):
    return (int(b) - int(a)) / 3.6e6


def main(rows_path, out):
    with open(rows_path, encoding="utf-8") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    grp = [r for r in rows if r["groups"] != "ctrl"]
    md = []
    # (1) per class and month, m = 0, all 16 parts
    md.append("| month | class (cache group) | rows (16 parts) | read: filled before the month end | read: open at the month end | Σ cache `$` | Σ tape `$` | Σ correction `$` | of it: rows with a correction over 100 `$` |")
    md.append("|---|---|---|---|---|---|---|---|---|")
    for mon in "AB":
        for cls in ("open", "centre", "centre+gap", "gap", "centre+open"):
            rs = [r for r in grp if r["m"] == "0" and r["part"][0] == mon and r["groups"] == cls]
            if not rs:
                continue
            cache = sum(float(r["cache_usd"]) for r in rs)
            corr = sum(float(r["delta_usd"]) for r in rs)
            md.append("| {} | {} | {} | {} | {} | {:+.2f} | {:+.2f} | {:+.2f} | {} |".format(
                mon, cls, len(rs), sum(r["kind"] == "exit" for r in rs), sum(r["kind"] == "open" for r in rs),
                cache, cache + corr, corr, sum(abs(float(r["delta_usd"])) > 100 for r in rs)))
    md.append("")
    # (2) the open positions of r0-ph0 m = 0
    md.append("| month | coin | side | lots | floor | the cache's last print: mark `$` | raw first print through the floor (UTC; all inside a gap) | tape: exit price / `$` at the live-centre walk, or mark at the month end `$` | outcome | correction `$` | worst mark on the tape `$` |")
    md.append("|---|---|---|---|---|---|---|---|---|---|---|")
    for r in sorted((r for r in grp if r["m"] == "0" and r["part"].endswith("-r0-ph0") and "open" in r["groups"]), key=lambda r: (r["part"][0], r["sym"], int(r["t_close"]))):
        ex = r["kind"] == "exit"
        md.append("| {} | {} | {} | {} | {} | {} | {} | {} | {} | {:+.2f} | {} |".format(
            r["part"][0], r["sym"], "long" if r["side"] == "1" else "short", r["n_open"], r["floor"], r["cache_usd"],
            when(r["raw_t_floor"]) + (f" at {r['raw_p_floor']}" if r["raw_t_floor"] != "NA" else ""),
            (f"{r['real_price']} / {r['real_usd']}" if ex else f"{r['mark_p']} / {r['mark_usd']}"),
            "filled " + when(r["real_t_end"]) if ex else "open at the month end", float(r["delta_usd"]), r["real_mae_usd"]))
    md.append("")
    # (3) the phase-750 pair, centre-lifted and gap exits, m = 0
    for part in ("A-r0-ph750", "B-r0-ph750", "A-W10s10-ph750", "B-W10s10-ph750"):
        md.append(f"**{part}, m = 0** (positions in the groups `centre` / `gap`)")
        md.append("")
        md.append("| coin | side | lots | floor | cache: price, `$`, silent hours | raw first print through the floor (UTC) | tape: filled / `$` | correction `$` | worst mark `$` |")
        md.append("|---|---|---|---|---|---|---|---|---|")
        for r in sorted((r for r in grp if r["m"] == "0" and r["part"] == part and ("centre" in r["groups"] or "gap" in r["groups"])), key=lambda r: -abs(float(r["delta_usd"]))):
            ex = r["kind"] == "exit"
            md.append("| {} | {} | {} | {} | {} / {} / {} h | {} | {} | {:+.2f} | {} |".format(
                r["sym"], "long" if r["side"] == "1" else "short", r["n_open"], r["floor"], r["cache_price"], r["cache_usd"], r["cache_gap_h"],
                when(r["raw_t_floor"]) + (f" at {r['raw_p_floor']}" if r["raw_t_floor"] != "NA" else ""),
                (f"{when(r['real_t_end'])} at {r['real_price']} / {r['real_usd']}" if ex else f"open, mark {r['mark_p']} / {r['mark_usd']}"),
                float(r["delta_usd"]), r["real_mae_usd"]))
        md.append("")
    # (4) the largest single corrections (unique positions at m = 0, first part by label)
    uni = {}
    for r in sorted((r for r in grp if r["m"] == "0"), key=lambda r: r["part"]):
        uni.setdefault((r["part"][0], r["sym"], r["side"], r["t_close"], r["avg_in"], r["n_open"]), r)
    md.append("The ten largest single corrections at m = 0 (unique positions, first part by label):")
    md.append("")
    md.append("| part | coin | groups | cache `$` | tape `$` | correction `$` | cache silent hours | raw first floor print → cache exit (UTC) |")
    md.append("|---|---|---|---|---|---|---|---|")
    for r in sorted(uni.values(), key=lambda r: float(r["delta_usd"]))[:10]:
        tape = float(r["real_usd"]) if r["kind"] == "exit" else float(r["mark_usd"])
        md.append("| {} | {} | {} | {} | {:+.2f} | {:+.2f} | {} | {} → {} |".format(
            r["part"], r["sym"], r["groups"], r["cache_usd"], tape, float(r["delta_usd"]), r["cache_gap_h"], when(r["raw_t_floor"]), when(r["cache_t_end"])))
    md.append("")
    ups = [r for r in uni.values() if float(r["delta_usd"]) > 0.5]
    md.append(f"Positions where the tape is BETTER than the cache by more than 0.5 `$` (m = 0, unique): {len(ups)}, Σ {sum(float(r['delta_usd']) for r in ups):+.2f} `$`; worse by more than 0.5 `$`: {sum(float(r['delta_usd']) < -0.5 for r in uni.values())}, Σ {sum(float(r['delta_usd']) for r in uni.values() if float(r['delta_usd']) < -0.5):+.2f} `$`.")
    with open(out, "w", encoding="utf-8") as f:
        f.write("\n".join(md) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:3])
