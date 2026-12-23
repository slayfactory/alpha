# Glue: TK-1125 H-528, `book hold` tsv tables -> the note's markdown tables. $1 = the dir with <prefix>-{rows,orders,lots}.tsv,
# $2 = prefix, $3 = the set ("fine" or "all"). Copies cells, rounds, computes nothing.
import csv
import sys

d, pre, st = sys.argv[1], sys.argv[2], sys.argv[3]


def read(name):
    with open(f"{d}/{pre}-{name}.tsv", encoding="utf-8") as f:
        return [r for r in csv.DictReader(f, delimiter="\t") if r["set"] == st]


def f(v, p=0):
    return v if v in ("", "-") else f"{float(v):.{p}f}"


rows = read("rows")
side = {(r["side"], r["kind"], r["d_ms"]): r for r in rows}
lots = {(r["kind"], r["d_ms"]): r for r in read("lots") if r["side"] == "all"}
orders = {(r["kind"], r["d_ms"]): r for r in read("orders")}
keys = [(r["kind"], r["d_ms"]) for r in rows if r["side"] == "all"]

print("| cell | $ | % | band $ | diff to 4 ms live [band] | dd $ | $ at live dd | Sharpe | trades | won | +/- | worst $ | MFE R | MAE R | long $ | short $ | Oct / Nov / Dec $ |")
print("|" + "---|" * 17)
for k in keys:
    r = side[("all", *k)]
    print(
        f"| {k[0]} {k[1]} | {f(r['usd'])} | {f(r['pct'])} | {f(r['usd_lo'])} .. {f(r['usd_hi'])} | {f(r['d_vs_0'])} [{f(r['d_lo'])} .. {f(r['d_hi'])}] "
        f"| {f(r['dd_usd'])} | {f(r['usd_at_dd_of_0'])} | {f(r['sharpe'], 1)} | {f(r['trades'])} | {f(r['won'], 3)} | {f(r['plus_over_minus'], 2)} "
        f"| {f(r['worst_usd'], 1)} | {f(r['mfe_r'], 2)} | {f(r['mae_r'], 2)} | {f(side[('long', *k)]['usd'])} | {f(side[('short', *k)]['usd'])} "
        f"| {f(r['oct_usd'])} / {f(r['nov_usd'])} / {f(r['dec_usd'])} |"
    )
print()
print("| cell | lots | kept | new | lost | kept R (at 4 ms) | new R | lost R | signals | in book | refused | not sent | filled share | wait p50 / p90 ms | peak was last |")
print("|" + "---|" * 15)
for k in keys:
    x, o = lots[k], orders.get(k)
    tail = "| - | - | - | - | - | - | - |"
    if o:
        tail = (
            f"| {f(o['orders'])} | {f(o['in_book'])} | {f(o['refused_at_arrival'])} | {f(o['not_sent'])} | {f(o['filled_share'], 3)} "
            f"| {f(o['wait_p50'])} / {f(o['wait_p90'])} | {f(o['peak_was_last_share'], 3)} |"
        )
    print(f"| {k[0]} {k[1]} | {f(x['taken'])} | {f(x['kept'])} | {f(x['new'])} | {f(x['lost'])} | {f(x['kept_r'])} ({f(x['kept_r_at_0'])}) | {f(x['new_r'])} | {f(x['lost_r'])} " + tail)
