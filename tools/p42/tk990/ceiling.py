#!/usr/bin/env python3
"""TK-990 step 1: the hindsight ceiling (prereg § 3) from paths-*.jsonl, block T, per line and sub-period.
  python3 ceiling.py <out dir> [--tbps N]
left_i = notional_i x (MFE_e_i(H) - realised gross bps_i) / 1e4 ($), fc = 1 trades of the line; pp a month = sum left / 2500 / months x 100 (months = days / 30.4375).
With --tbps (the Chronicle amendment value): the part from FAT trades (MFE_b60 >= T_bps, fat read from the same record) and the row `perfect classifier + fixed far take`
(prereg § 10 item 5): per fat trade, take at depth T_bps beyond the level L is filled at its price when the peak reached it: gain_bps = (Pe - L x (1 - T_bps/1e4)) / Pe x 1e4 - realised gross bps
(a take that was not reached within 60 min after the break contributes 0 and is counted)."""
import collections
import datetime as dt
import glob
import json
import sys

SUB = {"T": ("2025-07-01", "2026-11-13"), "T25": ("2025-07-01", "2025-12-31"), "AugDec25": ("2025-08-01", "2025-12-31"), "T26": ("2026-01-01", "2026-11-13")}
H = ("5", "15", "30", "60")


def months(a, b):
    return ((dt.date.fromisoformat(b) - dt.date.fromisoformat(a)).days + 1) / 30.4375


def main(d, tbps=None):
    rs = [json.loads(l) for f in sorted(glob.glob(f"{d}/paths-*.jsonl")) for l in open(f)]
    T = [r for r in rs if r.get("block") == "T" and not r.get("unread") and not r.get("cut")]
    out = {}
    for line in ("K0N", "K5N"):
        for sub, (a, b) in SUB.items():
            rows = [(r, r["money"][line]) for r in T if line in r["money"] and r["money"][line]["fc"] == 1 and a <= r["day"] <= b]
            mo = months(a, b)
            cell = dict(n=len(rows), months=round(mo, 2), real_pp=round(sum(m["pnl"] for _, m in rows) / 2500 / mo * 100, 2))
            for h in H:
                left = [(r, m, m["notional"] * (r["mfe_e"][line][h] - m["gross_bps"]) / 1e4) for r, m in rows]
                cell[f"left{h}_pp"] = round(sum(x[2] for x in left) / 2500 / mo * 100, 2)
                if tbps:
                    fat = [x for x in left if (x[0].get("mfe_b") or {}).get("60", -1) >= tbps]
                    cell[f"left{h}_fat_pp"] = round(sum(x[2] for x in fat) / 2500 / mo * 100, 2)
                    cell["n_fat"] = len(fat)
            if tbps:
                g = n_hit = 0.0
                for r, m in rows:
                    if (r.get("mfe_b") or {}).get("60", -1) >= tbps:
                        n_hit += 1
                        gain = (m["Pe"] - r["L"] * (1 - tbps / 1e4)) / m["Pe"] * 1e4 - m["gross_bps"]
                        g += m["notional"] * gain / 1e4
                cell["farTake_pp"] = round(g / 2500 / mo * 100, 2)
                cell["farTake_n"] = int(n_hit)
                # fat traded: MAE_pre >= the stop distance (250 bps) before the peak; ended as a stop
                fat = [(r, m) for r, m in rows if (r.get("mfe_b") or {}).get("60", -1) >= tbps]
                cell["fat_mae_ge250"] = sum(1 for r, m in fat if (r["mae_pre"]["60"] or 0) >= 250)
                cell["fat_stop"] = sum(1 for r, m in fat if m["cl"] == "stop")
            out[f"{line}|{sub}"] = cell
    json.dump(out, open(f"{d}/ceiling{'-t' + str(int(tbps)) if tbps else ''}.json", "w"), indent=1)
    for k, v in out.items():
        print(k, json.dumps(v, separators=(",", ":")))


if __name__ == "__main__":
    tb = float(sys.argv[sys.argv.index("--tbps") + 1]) if "--tbps" in sys.argv else None
    main(sys.argv[1], tb)
