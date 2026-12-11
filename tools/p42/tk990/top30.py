#!/usr/bin/env python3
"""TK-990 § 4: the owner's microscope — top 30 of P_L ∪ P_O (block T, confirmed breaks) by MFE_b60 (bps, the primary label), one row each.
  python3 top30.py <out dir>   -> top30.md (+ compact print)
Times GMT+4. `took`: line:kind net_bps/gross_bps hold_s (fc=0 = busy) or `not traded: <reason>` (P_O reason, first true test: night s0004, hot h3 / h3n, entry zone > 25 bps signal distance, coin activity nc24 < 190000, else other)."""
import datetime as dt
import glob
import json
import sys


def hm(ms):
    return dt.datetime.fromtimestamp(ms / 1000 + 4 * 3600, dt.timezone.utc).strftime("%d.%m %H:%M:%S")


def reason(r):
    if r.get("e_s0004") == 1:
        return "night"
    if r.get("e_h3") == 1 or r.get("e_h3n") == 1:
        return "hot hour"
    if (r.get("e_zone_dist_bps") or 0) > 25:
        return "entry zone"
    if (r.get("e_nc24") or 1e12) < 190000:
        return "coin activity"
    return "other"


def took(r):
    if r["po"]:
        return f"not traded: {reason(r)} (cells {','.join(r.get('other_cells') or [r.get('other_cell')])})"
    parts = []
    for ln, m in sorted(r["money"].items()):
        parts.append(f"{ln}{'' if m['fc'] else ' busy'}:{m['kind']} net {m['net_bps']:+.0f}/gross {m['gross_bps']:+.0f} bps ${m['pnl']:+.0f} {m['hold'] / 1000:.0f}s")
    return "; ".join(parts)


def main(d):
    rs = [json.loads(l) for f in sorted(glob.glob(f"{d}/paths-*.jsonl")) for l in open(f)]
    T = [r for r in rs if r.get("block") == "T" and not r.get("unread") and not r.get("cut") and r.get("tc") is not None and r.get("mfe_b")]
    import os
    mc = json.load(open(f"{d}/mincl.json")) if os.path.exists(f"{d}/mincl.json") else {}
    T.sort(key=lambda r: -r["mfe_b"]["60"])
    rows = []
    for k, r in enumerate(T[:30], 1):
        re_first = r.get("t_re") is not None and (r.get("t_far") is None or r["t_re"] < r["t_far"]) and (r.get("t_fail") is None or r["t_re"] < r["t_fail"])
        rows.append(f"| {k} | {r['sym']} | {hm(r['sig'])} | {hm(r['te'])} | {hm(r['tc'])} | {r['L'] / 1e8:g} | {r['e_gap_e_bps']:.0f} | {r['mfe_b']['60']:.0f} | {mc.get(r['id'], 0) or 0:.0f} | {r['mfe_b_natr']['60']:.1f} | "
                    f"{(r['t_peak']['60'] - r['tc']) / 60000:.1f} | {r['mae_pre']['60']:.0f} | {took(r)} | {r['cls']}{' (' + r['sub'] + ')' if r['sub'] else ''} | {'yes' if re_first else 'no'} |")
    hdr = ("| # | coin | signal | entry | break | level | entry dist bps | MFE_b60 bps (tick) | by 1-min closes | NATR | peak min | MAE_pre bps | what we took | class | retest first |\n"
           "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n")
    open(f"{d}/top30.md", "w").write(hdr + "\n".join(rows) + "\n")
    print(hdr + "\n".join(rows))


if __name__ == "__main__":
    main(sys.argv[1])
