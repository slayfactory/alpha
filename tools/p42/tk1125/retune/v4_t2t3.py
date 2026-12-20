#!/usr/bin/env python3
"""TK-1125 retune spec v5 (T2, T3). Glue only (reads TSV / directory listings).
  T2: the live controls' net $ per 1 000 $ of MEAN open notional (guard h): from the engine fills of controls_v4.sh (engine fast path, np=1):
      lots = 500 $ from the entry print t_in to the exit print t_out0; mean open notional = sum(500 x duration) / block ms; net $ = sum(500 x net0 / 1e4).
  T3: missing tick days: for every window of the strict contexts (D, wend) the tape days [D - 2 h, wend + 660 s] must exist for the coin.
usage: v4_t2t3.py t2 <controls dir> <out tsv>  |  v4_t2t3.py t3 <ctx dir> <tick root> <out tsv> <YYYY-MM> ..."""
import csv, os, sys, datetime as dt

DAY = 86400000
def t2(src, out):
    blocks = [("Oct", "2026-10-01", "2026-11-01"), ("Nov", "2026-11-01", "2026-12-01"), ("Dec", "2026-12-01", "2026-12-19")]
    parts = [("r0-ph%d" % p, "r3-ph%d" % p, "R3") for p in (0, 250, 500, 750)] + [("W10s10-ph%d" % p, "r2-ph%d" % p, "R2") for p in (0, 250, 500, 750)]
    ms = lambda s: int(dt.datetime.strptime(s, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
    rows = []
    for lab, tag, base in parts:
        tot_net = tot_nt = tot_ms = 0.0
        for blk, d0, d1 in blocks:
            f = os.path.join(src, blk, "entries", "fills-%s.tsv" % tag)
            net = nt = 0.0; n = 0
            for r in csv.reader(open(f, encoding="utf-8"), delimiter="\t"):
                if r[0].startswith("#") or r[0] == "coin": continue
                t_in, t_out, nb = float(r[8]), float(r[18]), float(r[20])
                net += 500.0 * nb / 1e4; nt += 500.0 * max(0.0, t_out - t_in); n += 1
            blk_ms = ms(d1) - ms(d0)
            rows.append((lab, base, blk, n, net, nt / blk_ms, net / (nt / blk_ms / 1000.0)))
            tot_net += net; tot_nt += nt; tot_ms += blk_ms
        rows.append((lab, base, "pooled", 0, tot_net, tot_nt / tot_ms, tot_net / (tot_nt / tot_ms / 1000.0)))
    with open(out, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("part\tbase\tblock\tfills\tnet_usd\tmean_open_notional_usd\tnet_usd_per_1000usd_mean_open\n")
        for r in rows: fh.write("%s\t%s\t%s\t%d\t%.2f\t%.1f\t%.3f\n" % r)

def t3(ctx, root, out, months):
    cache = {}
    def have(sym):
        if sym not in cache:
            try: cache[sym] = set(os.listdir(os.path.join(root, sym)))
            except OSError: cache[sym] = set()
        return cache[sym]
    with open(out, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("month\twindows\tcoins\tcoin_days_needed\tcoin_days_missing\twindows_with_missing\tcoins_without_dir\n")
        for ym in months:
            wins = [r for r in csv.reader(open(os.path.join(ctx, ym, "windows.tsv"), encoding="utf-8"), delimiter="\t")][1:]
            need = set(); wmiss = 0; coins = set(); nodir = set()
            for r in wins:
                sym, D, wend = r[1], int(float(r[2])), int(float(r[3])); coins.add(sym)
                days = range((D - 7200000) // DAY, (wend + 660000) // DAY + 1)
                names = ["%s-%s.tk" % (sym, (dt.date(1970, 1, 1) + dt.timedelta(days=d)).isoformat()) for d in days]
                for nm in names: need.add((sym, nm))
                if any(nm not in have(sym) for nm in names): wmiss += 1
            miss = [(s, nm) for s, nm in need if nm not in have(s)]
            nodir = {s for s in coins if not have(s)}
            fh.write("%s\t%d\t%d\t%d\t%d\t%d\t%d\n" % (ym, len(wins), len(coins), len(need), len(miss), wmiss, len(nodir)))

if __name__ == "__main__":
    if sys.argv[1] == "t2": t2(sys.argv[2], sys.argv[3])
    else: t3(sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5:])
