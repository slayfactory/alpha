#!/usr/bin/env python3
"""TK-927: keep the Binance best bid / ask (collector `b` rows) around every paper-bot signal / trade / level touch BEFORE prune deletes the day
(owner 07.12: «стакан за минуту до сделки до + 1 минуту после. максимум 1% глубины дальше не надо само собой»).

Our collector records Binance bookTicker only (best bid / ask price + size, every change; shards book00…17) — no depth inside 1 %.
The depth bands (±0,2 / ±1 % of the mid, ≈ 30 s) stay public in the Binance archive (bookDepth), so the only thing that would be lost
is this L1 stream: it is kept here, a few kB per event.

Events (bot run dirs `<BOT>/<variant>/` with short-trades.csv, T0 = P42_T0 of `<BOT>/run-env.json`, times = T0 + *_ms):
  sig   — every signal: trades (sig_ms) and rejected entries (short-entryrej.csv), window [t − 60 s, t + 60 s];
  exit  — trade exit (exit_ms), [t − 60 s, t + 60 s];
  touch — touch pivots of traded levels (short-setup.csv role touch, extremum minute m), [m − 60 s, m + 120 s].
Store `<KEEP>/<day>/<sym>-<ev>-<t>.json` = {sym, ev, t, lo, hi, L, variant, rows: [[T ms, bid, bsz, ask, asz], ...]} (strings as the exchange sent them;
the first row = the state in force at lo; equal consecutive states dropped), `<KEEP>/<day>.done` once the day is final (day < yesterday UTC: the bot
no longer adds events to it). A closed day (day < today UTC) is re-read only when it has an event not kept yet.
  python3 keep_book.py [--root R] [--bot B] [--keep K] [--jobs 3] [--today YYYY-MM-DD]
"""
import argparse
import csv
import datetime as dt
import glob
import json
import os
import subprocess
from concurrent.futures import ThreadPoolExecutor

ROOT = "/data/collect/binance/data"
BOT = "/data/tk855/bot/run"
KEEP = "/data/book-keep"
PRE, POST = 60_000, 60_000
MARGIN = 600_000  # rows up to 10 min before a window are read for the state in force at its start (a quote older than that: the window starts at its first change)
AWK = r'''BEGIN{FS="\t"; t=0; n=split(S,a,";"); for(i=1;i<=n;i++){split(a[i],x,","); w[x[1]]=w[x[1]] " " (x[2]-M) "," x[3]}}
NR==1{print "#BASE\t" $2; b0=$2+0}
NR>1{t+=$2; if (E > 0 && (b0 + t) / 1e6 > E) exit}
$1=="b" && ($5 in w){T=(b0+t)/1e6-$3-$4; k=split(w[$5],y," "); for(j=1;j<=k;j++){split(y[j],z,","); if (T>=z[1]-1 && T<=z[2]+1){print t "\t" $3 "\t" $4 "\t" $5 "\t" $7 "\t" $8 "\t" $9 "\t" $10; break}}}'''


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def bot_events(bot):
    """[(sym, ev, t, lo, hi, L, variant)] of every bot run dir; a dir being rewritten (short read) raises — the caller retries next hour."""
    t0 = ms(json.load(open(os.path.join(bot, "run-env.json")))["env"]["P42_T0"])
    out = {}
    for d in sorted(glob.glob(os.path.join(bot, "*", "short-trades.csv"))):
        d = os.path.dirname(d)
        var = os.path.basename(d)
        lv, tch = {}, []
        sp = os.path.join(d, "short-setup.csv")
        if os.path.exists(sp):
            for r in csv.DictReader(open(sp)):
                if r["role"] == "level":
                    lv[(r["sym"], r["sig_ms"])] = int(r["px_e8"]) / 1e8
                elif r["role"] == "touch":
                    for f in r["reason"].split(";"):
                        if f.startswith("extremum_ms="):
                            tch.append((r["sym"], t0 + int(f.split("=")[1]), int(r["px_e8"]) / 1e8))
        for r in csv.DictReader(open(os.path.join(d, "short-trades.csv"))):
            L = lv.get((r["sym"], r["sig_ms"]), "")
            for ev, k in (("sig", "sig_ms"), ("exit", "exit_ms")):
                t = t0 + int(r[k])
                out.setdefault((r["sym"], ev, t), (t - PRE, t + POST, L, var))
        rp = os.path.join(d, "short-entryrej.csv")
        if os.path.exists(rp):
            for r in csv.DictReader(open(rp)):
                t = t0 + int(r["sig_ms"])
                out.setdefault((r["sym"], "sig", t), (t - PRE, t + POST, "", var))
        for s, m, L in tch:
            out.setdefault((s, "touch", m), (m - PRE, m + 60_000 + POST, L, var))
    return [(k[0], k[1], k[2]) + v for k, v in sorted(out.items())]


def name(e):
    return f"{e[0]}-{e[1]}-{e[2]}.json"


def read_day(dd, items, jobs):
    """{(sym, lo): {'rows': [...], 'before': row}} for the windows of one collector day (streaming; only the windows are held)."""
    by = {}
    for s, lo, hi in items:
        by.setdefault(s, []).append((lo, hi))
    end = str(max(hi for _, _, hi in items) + 600_000)

    def one(f):
        part = {(s, lo): {"rows": [], "before": None} for s, lo, _ in items}
        pr = subprocess.Popen('zstd -dc --long=27 "$F" | LC_ALL=C awk -v S="$S" -v E="$E" -v M="$M" "$A"', shell=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                              text=True, bufsize=1 << 20, env={**os.environ, "F": f, "S": ";".join(f"{s},{lo},{hi}" for s, lo, hi in items), "E": end, "A": AWK, "M": str(MARGIN)})
        base = None
        for line in pr.stdout:
            c = line.rstrip("\n").split("\t")
            if c[0] == "#BASE":
                base = int(c[1])
                continue
            if base is None or len(c) < 8:
                continue
            T = (base + int(c[0])) // 1_000_000 - int(c[1] or 0) - int(c[2] or 0)
            for lo, hi in by[c[3]]:
                if T > hi:
                    continue
                x = part[(c[3], lo)]
                r = [T, c[4], c[5], c[6], c[7]]
                if T < lo:
                    if x["before"] is None or T >= x["before"][0]:
                        x["before"] = r
                else:
                    x["rows"].append(r)
        if pr.wait() not in (0, None) and base is None:
            raise RuntimeError(f"cannot read {f}")
        return part

    acc = {(s, lo): {"rows": [], "before": None} for s, lo, _ in items}
    with ThreadPoolExecutor(jobs) as ex:
        for part in ex.map(one, sorted(glob.glob(os.path.join(dd, "book*.tsv.zst")))):
            for k, x in part.items():
                acc[k]["rows"] += x["rows"]
                b = x["before"]
                if b is not None and (acc[k]["before"] is None or b[0] >= acc[k]["before"][0]):
                    acc[k]["before"] = b
    return acc


def rows_of(x, lo):
    keep, prev = [], None
    if x["before"] is not None:
        keep.append([lo] + x["before"][1:])
        prev = x["before"][1:]
    for r in sorted(x["rows"], key=lambda r: r[0]):
        if r[1:] != prev:
            keep.append(r)
            prev = r[1:]
    return keep


def run(root, bot, keep, jobs, today):
    yesterday = (dt.date.fromisoformat(today) - dt.timedelta(days=1)).isoformat()
    evs = bot_events(bot)
    days = sorted(d for d in os.listdir(root) if len(d) == 10 and d[4] == "-" and os.path.isdir(os.path.join(root, d)) and d < today)
    for d in days:
        if os.path.exists(os.path.join(keep, d + ".done")):
            continue
        mine = [e for e in evs if day_of(e[3]) == d or day_of(e[4]) == d]
        todo = [e for e in mine if not os.path.exists(os.path.join(keep, day_of(e[2]), name(e))) and day_of(e[4]) < today]  # today's file is still open
        if todo:
            # an event window that crosses midnight needs both days: read every day it touches that is still on disk
            got = {}
            for dd in sorted({day_of(e[3]) for e in todo} | {day_of(e[4]) for e in todo}):
                p = os.path.join(root, dd)
                if os.path.isdir(p):
                    part = read_day(p, [(e[0], e[3], e[4]) for e in todo], jobs)
                    for k, x in part.items():
                        g = got.setdefault(k, {"rows": [], "before": None})
                        g["rows"] += x["rows"]
                        if x["before"] is not None and (g["before"] is None or x["before"][0] >= g["before"][0]):
                            g["before"] = x["before"]
            n_rows = 0
            for e in todo:
                rows = rows_of(got[(e[0], e[3])], e[3])
                od = os.path.join(keep, day_of(e[2]))
                os.makedirs(od, exist_ok=True)
                tmp = os.path.join(od, name(e) + ".tmp")
                with open(tmp, "w") as f:
                    json.dump(dict(sym=e[0], ev=e[1], t=e[2], lo=e[3], hi=e[4], L=e[5], variant=e[6], rows=rows), f, separators=(",", ":"))
                os.replace(tmp, os.path.join(od, name(e)))
                n_rows += len(rows)
            print(f"{d}: kept {len(todo)} events ({n_rows} rows), {len(mine) - len(todo)} already kept", flush=True)
        if d < yesterday and all(day_of(e[4]) < today for e in mine):
            open(os.path.join(keep, d + ".done"), "w").write(f"{len(mine)} events\n")
            print(f"{d}: done ({len(mine)} events)", flush=True)


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=ROOT)
    ap.add_argument("--bot", default=BOT)
    ap.add_argument("--keep", default=KEEP)
    ap.add_argument("--jobs", type=int, default=3)
    ap.add_argument("--today", default=dt.datetime.now(dt.timezone.utc).date().isoformat())
    a = ap.parse_args(argv)
    os.makedirs(a.keep, exist_ok=True)
    run(a.root, a.bot, a.keep, a.jobs, a.today)


if __name__ == "__main__":
    main()
