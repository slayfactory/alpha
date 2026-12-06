#!/usr/bin/env python3
"""TK-855 paper bot P-42 (srv, unit `p42-fwdbot`; no orders, no keys). Every 5 min:
1. tree `ROOT/tree` = links to the newest forward tree (`/data/p42-tk803/w-*/n2/tree`: archive zips and klines) + own files of the days after it;
2. today's aggTrades — the Binance collector's trade shards (`/data/collect/binance/data/<day>/trade*.tsv.zst`), decoded incrementally (offset of the
   decompressed stream + codec state saved), rows with transact_time < the cycle's minute → `<SYM>-aggTrades-<day>.csv` (the engine's live-day source);
3. 1m bars of the days after the forward tree — Binance REST `fapi/v1/klines`, closed minutes only → `klines/<SYM>/<day>.csv`; `breakout convert`;
4. the same engine (`breakout tick`, line f190 of `/data/tk855/keep/variants.txt`, graph 0221, `P42_WATCH=1 P42_LEVELS=1`, `--keep-orders`);
5. page data `/data/pages/ml/data/bot/bot.json` (tk855_mock2.py: closed trades since 25.11, the open position, watched levels, 1m bars, levels).
One engine on srv at a time: the bot's convert + tick run under the shared lock `/data/p42-engine.lock` (flock; `tk803_day.sh`, `tk855_g1.sh` wait on it);
a cycle is skipped while the lock is held or another `breakout tick` runs. The collector's lost ids are not backfilled (the next-day archive zip replaces the day).
Day rollover: on a new UTC day the previous day is first finished up to 24:00 (its collector shards, until 10 min after midnight), then today.
The archive files of a day (aggTrades zips, klines `<day>.csv`) replace the bot's own files of that day.

  python3 tk855_fwdbot.py loop | cycle
"""
from __future__ import annotations

import datetime
import fcntl
import glob
import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

ROOT = os.environ.get("BOT_ROOT", "/data/tk855/bot")
FWD = "/data/p42-tk803"
COL = os.environ.get("BOT_COL", "/data/collect/binance/data")
CODE = os.path.dirname(os.path.abspath(__file__))
BIN = os.environ.get("BOT_BIN", "/data/tk855/bin/alpha-live.417ab984")
# TK-899: archive days come from the engine's tick store (the forward zips are packed into it and replaced by stubs of the same size and mtime,
# tools/p42/tk899/fwd_pack.py); read-only here (cap 3 GB < the store), the live day's collector .csv has no store file and is parsed as before
TICKS = ["--tick-store", os.environ.get("BOT_TICKS", "/data/p42-tk599/tick-store"), "--tick-store-cap-gb", "3", "--tick-store-min-free-gb", "5"]
VARIANTS, GRAPH = os.environ.get("BOT_VARIANTS", "/data/tk855/keep/variants.txt"), "/data/p42-review/fx300rk-jw33-0221/graph.json"
T0, LO = "2026-11-05", "2026-11-25"
OUT = os.environ.get("BOT_OUT", "/data/pages/ml/data/bot/bot.json")
OUT_LINE = os.path.join(os.path.dirname(OUT), "bot-c.json")      # TK-885 / TK-889: the page data of the line base + night + overheated (variant `f190c`), written only when the variants file has it
HB = os.path.join(os.path.dirname(OUT), "status.json")      # heartbeat for the page: {"hb": ms, "last": ok | skipped | failed, "last_ms": ms}
LOCK = "/data/p42-engine.lock"      # shared with tk803_day.sh / tk855_g1.sh: one engine at a time
DAY = 86_400_000
AGG_HDR = "agg_trade_id,price,quantity,first_trade_id,last_trade_id,transact_time,is_buyer_maker\n"
KL_HDR = "open_time,open,high,low,close,volume,close_time,quote_volume,count,taker_buy_volume,taker_buy_quote_volume,ignore\n"


def log(*a):
    print(datetime.datetime.now(datetime.timezone.utc).strftime("%H:%M:%S"), *a, flush=True)


def day_of(ms):
    return datetime.datetime.fromtimestamp(ms / 1000, datetime.timezone.utc).strftime("%Y-%m-%d")


def day_ms(d):
    return int(datetime.datetime.fromisoformat(d).replace(tzinfo=datetime.timezone.utc).timestamp() * 1000)


def fwd_tree():
    """Newest forward tree with a universe: (n2/tree, symbols, its last archive day)."""
    for w in sorted(glob.glob(FWD + "/w-*"), reverse=True):
        u = os.path.join(w, "universe", "symbols-crypto.txt")
        if os.path.exists(u) and os.path.isdir(os.path.join(w, "n2", "tree")):
            return os.path.join(w, "n2", "tree"), open(u).read().strip().split(","), os.path.basename(w)[2:]
    raise SystemExit("no forward tree")


def link_tree(src, syms):
    """ROOT/tree/{aggtrades,klines}/<SYM>/ — links to the forward tree's files; an archive file replaces the bot's own file of that day
    (klines: the same name `<day>.csv`; aggTrades: the zip replaces `<SYM>-aggTrades-<day>.csv`)."""
    for kind in ("aggtrades", "klines"):
        for s in syms:
            a, b = os.path.join(src, kind, s), os.path.join(ROOT, "tree", kind, s)
            os.makedirs(b, exist_ok=True)
            if not os.path.isdir(a):
                continue
            for f in os.listdir(a):
                t = os.path.join(b, f)
                if os.path.lexists(t) and not os.path.islink(t):      # own REST klines of a day the archive now has
                    os.remove(t)
                if not os.path.lexists(t):
                    os.symlink(os.path.realpath(os.path.join(a, f)), t)
                    # the archive zip of a day replaces the bot's own .csv of that day
                    if f.endswith(".zip") and os.path.exists(t[:-4] + ".csv"):
                        os.remove(t[:-4] + ".csv")


def follow(day, cut, syms, sink=None):
    """Append the collector's aggTrades of `day` with transact_time < cut to the tree's .csv files (incremental): the websocket rows of the trade shards and (TK-885,
    the data fix of TK-883) the REST backfill rows `rt` of `backfill-*.tsv.zst` (the prints the websocket lost; same row format as the archive). `sink(sym)` — a writer instead of the .csv (checks)."""
    st_p = os.path.join(ROOT, "state", f"follow-{day}.json")
    st = json.load(open(st_p)) if os.path.exists(st_p) else {"files": {}, "last": {}}
    if st.get("done"):
        return 0
    want, d0, n = set(syms), day_ms(day), 0
    outs = {}

    def out(s):
        if sink:
            return sink(s)
        if s not in outs:
            p = os.path.join(ROOT, "tree", "aggtrades", s, f"{s}-aggTrades-{day}.csv")
            new = not os.path.exists(p)
            outs[s] = open(p, "a")
            if new:
                outs[s].write(AGG_HDR)
        return outs[s]

    for shard in sorted(glob.glob(os.path.join(COL, day, "trade*.tsv.zst"))):
        fs = st["files"].setdefault(os.path.basename(shard), {"off": 0, "ns": 0, "a": {}, "l": {}})
        proc = subprocess.Popen(["zstd", "-dcq", shard], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        skip, off, ns, la, ll = fs["off"], fs["off"], fs["ns"], fs["a"], fs["l"]
        while skip > 0:      # the consumed part of the stream
            skip -= len(proc.stdout.read(min(skip, 1 << 24)) or b"x" * skip)
        for raw in proc.stdout:
            if not raw.endswith(b"\n"):      # the shard's unfinished tail — next cycle
                break
            ln = raw.decode()
            f = ln.rstrip("\n").split("\t", 2) if ln[0] == "r" else ln.rstrip("\n").split("\t")
            ns2 = ns + int(f[1])
            if f[0] == "t":
                s = f[4]
                E = ns2 // 1_000_000 - int(f[2])
                T = E - int(f[3])
                if T >= cut:      # this row and the rest — next cycle (state before it)
                    break
                a = la.get(s, 0) + int(f[5])
                first = ll.get(s, 0) + int(f[9])
                la[s], ll[s] = a + 1, first + int(f[8]) + 1
                if s in want and T >= d0 and a > st["last"].get(s, -1):
                    out(s).write(f"{a},{f[6]},{f[7]},{first},{first + int(f[8])},{T},{'true' if f[10] == '1' else 'false'}\n")
                    st["last"][s] = a
                    n += 1
            ns = ns2
            off += len(raw)
        proc.kill()
        proc.wait()
        fs.update(off=off, ns=ns, a=la, l=ll)
    n += backfill(day, cut, want, d0, st, out)
    for o in outs.values():
        o.close()
    if time.time() * 1000 >= d0 + DAY + 600_000:      # a past day, 10 min after its end: the collector has closed its shards — never read again
        st["done"] = True
    tmp = st_p + ".tmp"
    json.dump(st, open(tmp, "w"))
    os.replace(tmp, st_p)
    return n


def rt_row(raw):
    """TK-889 (verifier nit, TK-885): the fields of a backfill row `rt<TAB>…`, or None when the row is malformed (fewer than 10 fields, a non-numeric agg id / T) — skipped, so a bad
    row cannot raise in the middle of `follow()` after the websocket rows were written and before the state is saved (the next cycle would append them again)."""
    f = raw.decode(errors="replace").rstrip("\n").split("\t")
    return f if len(f) >= 10 and f[3].isdigit() and f[4].isdigit() else None


def rt_line(f):
    """CSV row of a backfill row `rt<TAB>recv_ms<TAB>SYM<TAB>agg_id<TAB>T<TAB>price<TAB>qty<TAB>first<TAB>last<TAB>maker 0/1...` — the engine's day-file format (`AGG_HDR`)."""
    return f"{f[3]},{f[5]},{f[6]},{f[7]},{f[8]},{f[4]},{'true' if f[9] == '1' else 'false'}\n"


def backfill(day, cut, want, d0, st, out):
    """TK-885 (TK-883: the collector loses 0,4–4,8 % of the prints of a day, REST backfill closes ~62 % of them, `follow()` did not read it): append the `rt` rows of the day's
    backfill files with `d0 <= T < min(cut, d0 + 1 day)`; a row with T >= cut waits (state `bf.<file>.pend`) and goes in a later cycle, as a websocket row would. A lost id
    is by definition not in the websocket stream (0 duplicates on 30.11–04.12, TK-883), so no id bookkeeping; the engine sorts a day file that is not in time order."""
    n, bf = 0, st.setdefault("bf", {})
    for shard in sorted(glob.glob(os.path.join(COL, day, "backfill-*.tsv.zst"))):
        fs = bf.setdefault(os.path.basename(shard), {"off": 0, "pend": []})
        rows, fs["pend"] = fs["pend"], []
        proc = subprocess.Popen(["zstd", "-dcq", shard], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        skip, off = fs["off"], fs["off"]
        while skip > 0:
            skip -= len(proc.stdout.read(min(skip, 1 << 24)) or b"x" * skip)
        for raw in proc.stdout:
            if not raw.endswith(b"\n"):      # the unfinished tail of a growing file — next cycle
                break
            off += len(raw)
            if raw[:3] == b"rt" + b"\t":
                f = rt_row(raw)
                if f:
                    rows.append(f)
        proc.kill()
        proc.wait()
        fs["off"] = off
        for f in rows:
            T = int(f[4])
            if f[2] not in want or T < d0 or T >= d0 + DAY:
                continue
            if T >= cut:
                fs["pend"].append(f)
                continue
            out(f[2]).write(rt_line(f))
            n += 1
    return n


WEIGHT = [0]


def get(url):
    while True:
        try:
            with urllib.request.urlopen(url, timeout=20) as r:
                WEIGHT[0] = int(r.headers.get("X-MBX-USED-WEIGHT-1M", "0"))
                if WEIGHT[0] > 1200:      # ≤ 50 % of the IP limit (the collector backfills over the same IP)
                    time.sleep(15)
                return json.load(r)
        except urllib.error.HTTPError as e:      # 4xx — no such symbol / bad request: not retried (418/429 — the IP limit: wait)
            log("rest", url.split("?")[1][:60], e)
            if e.code not in (418, 429) and e.code < 500:
                return []
            time.sleep(30)
        except Exception as e:  # noqa: BLE001
            log("rest", url.split("?")[1][:60], e)
            time.sleep(10)


def klines(sym, day, cut):
    """Closed 1m bars of `day` before `cut` → klines/<SYM>/<day>.csv (appended)."""
    p = os.path.join(ROOT, "tree", "klines", sym, f"{day}.csv")
    if os.path.islink(p):      # archive day
        return 0
    start = day_ms(day)
    if os.path.exists(p):
        last = open(p).read().rstrip("\n").rsplit("\n", 1)[-1].split(",")[0]
        start = int(last) + 60_000 if last.isdigit() else start
    end = min(day_ms(day) + DAY, cut)
    rows = []
    while start + 60_000 <= end:
        lim = 99 if (end - start) // 60_000 < 99 else 1000
        b = get(f"https://fapi.binance.com/fapi/v1/klines?symbol={urllib.parse.quote(sym)}&interval=1m&startTime={start}&endTime={end - 1}&limit={lim}")
        b = [x for x in b if x[6] < end]
        if not b:
            break
        rows += b
        start = b[-1][0] + 60_000
    if rows:
        new = not os.path.exists(p)
        with open(p, "a") as f:
            if new:
                f.write(KL_HDR)
            f.writelines(",".join(str(v) for v in x) + "\n" for x in rows)
    return len(rows)


def busy():
    r = subprocess.run(["pgrep", "-f", "breakout tick"], capture_output=True, text=True)
    return bool(r.stdout.strip())


def engine_lock():
    """The shared engine lock, non-blocking: the open file (held until closed) or None when another engine holds it."""
    f = open(LOCK, "a")
    try:
        fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
        return f
    except OSError:
        f.close()
        return None


def beat(last=None):
    """Heartbeat (cycle start and end); `last` = the outcome of the cycle that just ended (kept from the previous one on a start beat)."""
    st = {}
    try:
        st = json.load(open(HB))
    except (OSError, ValueError):
        pass
    now = int(time.time() * 1000)
    st["hb"] = now
    if last:
        st["last"], st["last_ms"] = last, now
    os.makedirs(os.path.dirname(HB), exist_ok=True)
    with open(HB + ".tmp", "w") as f:
        json.dump(st, f)
    os.replace(HB + ".tmp", HB)


def cycle():
    beat()
    now = int(time.time() * 1000)
    cut = now - now % 60_000
    src, syms, last_arch = fwd_tree()
    link_tree(src, syms)
    days = [day_of(m) for m in range(day_ms(last_arch) + DAY, cut, DAY)]
    t = time.time()
    today, prev = day_of(cut), day_of(cut - DAY)
    if prev > last_arch:      # finish the previous day up to 24:00 first (no-op once done; an archive day is never followed)
        n = follow(prev, min(cut, day_ms(today)), syms)
        if n:
            log(f"trades {prev} +{n} (previous day)")
    n = follow(today, cut, syms)
    log(f"trades +{n} ({time.time() - t:.0f} s)")
    t = time.time()
    with ThreadPoolExecutor(8) as ex:
        nb = sum(ex.map(lambda a: klines(*a), [(s, d, cut) for d in days for s in syms]))
    log(f"bars +{nb} days {days} ({time.time() - t:.0f} s, weight {WEIGHT[0]})")
    lk = engine_lock()
    if lk is None or busy():
        log("another engine runs — cycle skipped")
        if lk:
            lk.close()
        beat("skipped")
        return
    try:
        ok = engine(cut, syms)
    finally:
        lk.close()
    beat("ok" if ok else "failed")


def engine(cut, syms):
    t = time.time()
    env = dict(os.environ, P42_T0=T0, P42_SIDES="short", P42_WATCH="1", P42_LEVELS="1")      # convert needs P42_T0 too (else a short default window)
    subprocess.run([BIN, "breakout", "convert", "--src", f"{ROOT}/tree/klines", "--out", f"{ROOT}/cache", "--threads", "2"], check=True, env=env,
                   stdout=open(f"{ROOT}/convert.log", "w"), stderr=subprocess.STDOUT)
    run = f"{ROOT}/run.new"
    subprocess.run(["rm", "-rf", run], check=True)
    r = subprocess.run([BIN, "breakout", "tick", "--cache", f"{ROOT}/cache", "--trades", f"{ROOT}/tree/aggtrades", "--variants", VARIANTS,
                        "--out", run, "--symbols", ",".join(syms), "--threads", "2", "--cap-gb", "6", "--graph", GRAPH, "--keep-orders", "--ftab", "@hot"] + TICKS,
                       env=env, stdout=open(f"{ROOT}/run.log", "w"), stderr=subprocess.STDOUT)
    if r.returncode:
        log("engine failed — see run.log")
        return False
    subprocess.run(["rm", "-rf", f"{ROOT}/run.old"])
    if os.path.exists(f"{ROOT}/run"):
        os.rename(f"{ROOT}/run", f"{ROOT}/run.old")
    os.rename(run, f"{ROOT}/run")
    log(f"engine ({time.time() - t:.0f} s)")
    t = time.time()
    snap = datetime.datetime.fromtimestamp(cut / 1000, datetime.timezone.utc).strftime("%Y-%m-%d %H:%M:%S")
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT + ".tmp", "w") as f:      # BOT_COINS — the number of coins the bot follows (the page's «Монет»)
        subprocess.run([sys.executable, f"{CODE}/tk855_mock2.py", f"{ROOT}/run/f190", f"{ROOT}/run/f190", ROOT, T0, LO, snap, "8"], stdout=f, check=True,
                       env=dict(os.environ, BOT_COINS=str(len(syms))))
    os.replace(OUT + ".tmp", OUT)
    if os.path.isdir(f"{ROOT}/run/f190c"):      # TK-889 (В-257): the line base + night + overheated (`fa=h3n fo=hi fv=0.5 fu=1`), size ×1 — no `zm` (S1 ×1,5 is not approved); its own МПП / МПУ cache
        with open(OUT_LINE + ".tmp", "w") as f:
            subprocess.run([sys.executable, f"{CODE}/tk855_mock2.py", f"{ROOT}/run/f190c", f"{ROOT}/run/f190c", ROOT, T0, LO, snap, "8"], stdout=f, check=True,
                           env=dict(os.environ, BOT_COINS=str(len(syms)), BOT_EXT="mpp-mpu-c.json"))
        os.replace(OUT_LINE + ".tmp", OUT_LINE)
    log(f"page data {snap} ({time.time() - t:.0f} s)")
    return True


def main(cmd):
    os.makedirs(os.path.join(ROOT, "state"), exist_ok=True)
    if cmd == "cycle":
        return cycle()
    while True:
        t = time.time()
        try:
            cycle()
        except Exception as e:  # noqa: BLE001
            log("cycle failed:", repr(e))
            try:
                beat("failed")
            except OSError:
                pass
        time.sleep(max(10, 300 - (time.time() - t)))


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "loop")
