#!/usr/bin/env python3
"""TK-885: the listing of the candidate line f190c from a replay run (`run_replay.sh`): every f190c trade with its size factor (`zm` of `ftab-live.csv`, 1,5 for the 3-day-rise set S1) and the $ at the bot's
1 500 $ position (`position.py` SCALE, as the page: engine net x zm x SCALE), next to f190; plus the f190 rows of the bot's own run that the replay reproduces.
  python3 line_list.py <replay out dir> <bot run dir (/data/tk855/bot/run)> [t0 2026-11-05]
"""
import csv
import datetime
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from position import SCALE  # noqa: E402

TZ = datetime.timezone(datetime.timedelta(hours=4))


def rows(p):
    return list(csv.DictReader(open(p)))


def main(out, bot, t0="2026-11-05"):
    base = int(datetime.datetime.fromisoformat(t0).replace(tzinfo=datetime.timezone.utc).timestamp() * 1000)
    zm = {(r["sym"], r["sig_ms"]): float(r["zm"]) for r in rows(f"{out}/new/ftab-live.csv")}
    f0, fc = rows(f"{out}/new/f190/short-trades.csv"), rows(f"{out}/new/f190c/short-trades.csv")
    bot_rows = rows(f"{bot}/f190/short-trades.csv")
    new_by = {(r["sym"], r["sig_ms"]): r for r in f0}
    same = sum(1 for r in bot_rows if new_by.get((r["sym"], r["sig_ms"])) == r)
    print(f"f190 replay {len(f0)} trades; the bot's own run/f190 {len(bot_rows)} trades, rows identical in the replay {same}; f190c {len(fc)} trades")
    print("| coin | signal GMT+4 | kind | zm | net $ engine | $ at 1 500 $ (x zm) |\n|---|---|---|---|---|---|")
    tot = tot0 = 0.0
    for r in fc:
        k = (r["sym"], r["sig_ms"])
        z = zm.get(k, float("nan"))
        n = float(r["net"])
        tot += n * z * SCALE
        tot0 += n * SCALE
        t = datetime.datetime.fromtimestamp((base + int(r["sig_ms"])) / 1000, TZ).strftime("%d.%m %H:%M")
        print(f"| {r['sym']} | {t} | {r['kind']} | {z:g} | {n:+.4f} | {n * z * SCALE:+.2f} |")
    print(f"\nf190c Σ at 1 500 $: {tot:+.2f} (without sizing {tot0:+.2f}); f190 Σ {sum(float(r['net']) for r in f0) * SCALE:+.2f}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
