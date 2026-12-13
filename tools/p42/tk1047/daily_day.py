#!/usr/bin/env python3
"""TK-1047: append the finished Binance archive days to the engine's inputs, no collectors (owner 13.12: «Зачем запускать коллектор? За вчера можно подгрузить»).

  python3 daily_day.py [--day YYYY-MM-DD] [--dry] [--root /data/p42-daily]     (srv; the unit `p42-daily-day.service`, timer `p42-daily-day.timer`)

Per day D (default: every day after `<root>/win/LAST_DAY` up to yesterday UTC, in order; stops at the first day that is not published yet):
  1. publish probe (BTCUSDT aggTrades + 1m klines of D on data.binance.vision) -> `NOTYET` if absent; then the full listing of D (tk621_list.py);
     D counts as published when c539 contracts with aggTrades >= 99 % of yesterday's store contracts AND each of them has its 1m klines (tk794 gate: a missing
     klines day loses a trade silently) -> otherwise `NOTYET`.
  2. download (tk621_dl.py, shared dir /data/p42-tk616/fwd/dl, resumable, sha256 vs .CHECKSUM) of both kinds for those contracts; the klines zips are deleted after
     their csv exists (В-258: the csv is the kept form).
  3. under the engine lock /data/p42-engine.lock (waits <= 30 min; refuses beside a foreign `breakout tick`): fwd_pack.py --go --from D --min-free-gb 5
     (trades -> `.tk` in the tick store, the zip -> 0-B stub), links of D into the window tree, `breakout convert` of the whole window -> `.b42` per contract,
     the bar check of D, an atomic swap of `<root>/win/cache`.
     Before the lock (TK-1049): the funding rows of every window contract up to D from the public funding-rate endpoint (`funding_fill.py`, rows appended to the
     `funding.csv` of the window links; status `FAIL funding` when fewer than 99 % of the day's contracts have a row of D) — so the convert carries them.
  4. one csv line per attempt in `<root>/days.csv`: date, contracts, rows, status (+ bars contracts / rows, free GB, run UTC). Status OK is the real outcome of every step.
Idempotent: a day <= LAST_DAY is skipped (no network at all). `--day D` after LAST_DAY + 1 fills every skipped day first (in order). `--rebuild`: funding to LAST_DAY +
the convert / bar check / swap of the window cache under the lock, no day added (status line `REBUILD_OK`). Window: `<root>/win` = T0 2026-11-05 (as the n2 windows), cache grid 80 days -> the last day 2027-01-23."""
import argparse, csv, datetime as dt, fcntl, json, os, shutil, struct, subprocess, sys, time, urllib.parse, urllib.request
import xml.etree.ElementTree as ET

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import funding_fill

HERE = os.path.dirname(os.path.abspath(__file__))
S3 = "https://s3-ap-northeast-1.amazonaws.com/data.binance.vision"
NS = {"s": "http://s3.amazonaws.com/doc/2006-03-01/"}
T0 = os.environ.get("P42_T0", "2026-11-05")
GRID_DAYS = 80
LOCK = "/data/p42-engine.lock"
DL = os.environ.get("DL", "/data/p42-tk616/fwd/dl")
STORE = os.environ.get("STORE", "/data/p42-tk599/tick-store")
CODE621 = os.environ.get("CODE621", "/data/p42-tk710/code/tools/p42")           # tk621_list.py, tk621_dl.py (copy of master TK-710)
PACK = os.environ.get("PACK", os.path.join(HERE, "fwd_pack.py"))              # tools/p42/tk899/fwd_pack.py copied next to this file on srv
BIN = os.environ.get("BIN", "/data/p42-tk616/alpha-mk.396989e9")              # the `convert` binary of the n1/n2 caches
SEED = "/data/tk1000/w"                                                         # the TK-1000 window (T0 05.11 .. 10.12): tree, universe, funding links
MIN_FREE_GB = float(os.environ.get("MIN_FREE_GB", "8"))
FIELDS = ["date", "contracts", "rows", "status", "bar_contracts", "bar_rows", "free_gb", "run_utc"]


def now():
    return dt.datetime.now(dt.timezone.utc)


def d_of(s):
    return dt.date.fromisoformat(s)


class Day:
    def __init__(self, a, day):
        self.a, self.day, self.r = a, day, a.root
        self.n_contracts = self.rows = self.bar_c = self.bar_rows = self.fund_rows = 0

    def say(self, m):
        line = "%s %s %s" % (now().strftime("%FT%TZ"), self.day, m)
        print(line, flush=True)
        with open(os.path.join(self.r, "run.log"), "a") as f:
            f.write(line + "\n")

    def log(self, status):
        if status.startswith("DRY"):                       # a dry check is not a day line
            self.say("status " + status)
            return status
        new = not os.path.exists(os.path.join(self.r, "days.csv"))
        free = shutil.disk_usage("/data").free / 1e9
        with open(os.path.join(self.r, "days.csv"), "a", newline="") as f:
            w = csv.writer(f)
            if new:
                w.writerow(FIELDS)
            w.writerow([self.day, self.n_contracts, self.rows, status, self.bar_c, self.bar_rows, "%.1f" % free, now().strftime("%FT%TZ")])
        self.say("status %s (contracts %d, rows %d, bars %d/%d)" % (status, self.n_contracts, self.rows, self.bar_c, self.bar_rows))
        return status


def published_probe(day):
    for kind, sub, nm in (("aggTrades", "", "aggTrades"), ("klines", "1m/", "1m")):
        pre = "data/futures/um/daily/%s/BTCUSDT/%sBTCUSDT-%s-%s.zip" % (kind, sub, nm, day)
        q = urllib.parse.urlencode({"list-type": "2", "prefix": pre})
        with urllib.request.urlopen("%s?%s" % (S3, q), timeout=60) as r:
            if not ET.fromstring(r.read()).findall("s:Contents", NS):
                return False
    return True


def tk_rows(sym, day):
    try:
        with open("%s/%s/%s-%s.tk" % (STORE, sym, sym, day), "rb") as f:
            h = f.read(96)
        return struct.unpack_from("<Q", h, 32)[0] if h[:4] == b"TK42" else None
    except OSError:
        return None


def foreign_engine():
    out = subprocess.run(["pgrep", "-af", "breakout tick"], capture_output=True, text=True).stdout.splitlines()
    return [l for l in out if "pgrep" not in l and "/data/tk855/bot/" not in l]


def bar_check(cache, syms, day):
    """Bars of `day` per contract in the `.b42` files (8-byte header, then o,h,l,c,qv i64 x 80 days x 1440): contracts with bars on the day, minute rows."""
    import numpy as np
    di = (d_of(day) - d_of(T0)).days
    n, tot = 0, 0
    for s in syms:
        p = os.path.join(cache, s + ".b42")
        if not os.path.exists(p):
            continue
        o = np.fromfile(p, dtype="<i8", count=GRID_DAYS * 1440, offset=8)
        c = int(np.count_nonzero(o[di * 1440:(di + 1) * 1440]))
        n += c > 0
        tot += c
    return n, tot


def acquire_lock():
    """The engine lock `/data/p42-engine.lock` (waits <= 30 min) -> (file, None) or (None, `BUSY ...` status)."""
    lk = open(LOCK, "a")
    t = time.time()
    while True:
        try:
            fcntl.flock(lk, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return lk, None
        except OSError:
            if time.time() - t > 1800:
                lk.close()
                return None, "BUSY (engine lock held > 30 min; retried by the timer)"
            time.sleep(5)


def release_lock(lk):
    fcntl.flock(lk, fcntl.LOCK_UN)
    lk.close()


def rebuild_cache(D, W, day, agg):
    """Whole-window `breakout convert` into `cache.next`, the bar check of `day`, the atomic swap of `cache`. Under the engine lock. None = done, else the FAIL status."""
    r = os.path.dirname(W)
    nxt, cur, prevc = (os.path.join(W, x) for x in ("cache.next", "cache", "cache.prev"))
    if os.path.exists(nxt):
        shutil.rmtree(nxt)
    env = dict(os.environ, P42_T0=T0)
    cv = subprocess.run([BIN, "breakout", "convert", "--src", os.path.join(W, "tree", "klines"), "--out", nxt, "--threads", "4"], capture_output=True, text=True, env=env)
    open(os.path.join(r, "convert.log"), "a").write("== %s\n%s%s\n" % (day, cv.stdout, cv.stderr))
    if cv.returncode:
        return "FAIL convert: " + (cv.stderr.strip().splitlines() or ["?"])[-1][:200]
    syms = sorted(open(os.path.join(W, "universe", "symbols-crypto.txt")).read().strip().split(","))
    D.bar_c, D.bar_rows = bar_check(nxt, syms, day)
    inwin = len(set(syms) & agg)
    if D.bar_c * 100 < inwin * 99:
        return "FAIL bars (contracts with bars on the day %d of %d in the window universe)" % (D.bar_c, inwin)
    if os.path.exists(prevc):
        shutil.rmtree(prevc)
    if os.path.exists(cur):
        os.rename(cur, prevc)
    os.rename(nxt, cur)
    if os.path.exists(prevc):
        shutil.rmtree(prevc)
    return None


def fund_step(D, W, day, agg):
    """TK-1049: funding rows of every window contract up to `day` (public endpoint, appended to the linked funding.csv). None = done, else the FAIL status."""
    try:
        st = funding_fill.fill(W, T0, day, say=D.say)
    except Exception as e:  # noqa: BLE001 - any fetch / write error: no OK for the day
        return "FAIL funding: %s" % str(e)[:200]
    syms = set(open(os.path.join(W, "universe", "symbols-crypto.txt")).read().strip().split(","))
    inwin = len(syms & agg)
    D.fund_rows = st["rows_added"]
    D.say("funding: +%d rows, %d extended, %d created, %d contracts without a row, %d with a row of the day" % (
        st["rows_added"], st["extended"], st["created"], len(st["no_rows"]), st["last_day_contracts"]))
    if st["last_day_contracts"] * 100 < inwin * 99:
        return "FAIL funding (contracts with a funding row of the day %d of %d in the window universe)" % (st["last_day_contracts"], inwin)
    return None


def run_day(a, day):
    r = a.root
    D = Day(a, day)
    W = os.path.join(r, "win")
    free = lambda: shutil.disk_usage("/data").free / 1e9
    D.say("start (free %.1f GB)" % free())
    di = (d_of(day) - d_of(T0)).days
    if di >= GRID_DAYS:
        return D.log("GRID_FULL (window T0 %s has %d days; shift P42_T0 / DAYS_TOTAL)" % (T0, GRID_DAYS))
    if not published_probe(day):
        return D.log("NOTYET (BTCUSDT files of the day are not on data.binance.vision)")
    ld = os.path.join(r, "list", day)
    os.makedirs(ld, exist_ok=True)
    rc = subprocess.run(["python3", CODE621 + "/tk621_list.py", ld, day, day], capture_output=True, text=True)
    if rc.returncode:
        return D.log("FAIL list: " + rc.stderr.strip()[-200:])
    c539 = set(open(os.path.join(r, "universe", "symbols-crypto-c539.txt")).read().strip().split(","))
    rows = [l.rstrip("\n").split("\t") for l in open(os.path.join(ld, "files.tsv"))]
    agg = {x[1] for x in rows if x[0] == "aggTrades" and x[2] == day} & c539
    kl = {x[1] for x in rows if x[0] == "klines" and x[2] == day}
    prev = (d_of(day) - dt.timedelta(days=1)).isoformat()
    np_ = sum(tk_rows(s, prev) is not None for s in c539)
    D.n_contracts = len(agg)
    if not agg or len(agg) * 100 < np_ * 99:
        return D.log("NOTYET (aggTrades listed %d of c539, yesterday's store %d)" % (len(agg), np_))
    if agg - kl:
        return D.log("NOTYET (klines not published for %d contracts, e.g. %s)" % (len(agg - kl), sorted(agg - kl)[:3]))
    if a.dry:
        return D.log("DRY (published: %d contracts)" % len(agg))
    if free() < MIN_FREE_GB:
        return D.log("FAIL disk (free %.1f GB < %.1f)" % (free(), MIN_FREE_GB))
    miss = os.path.join(ld, "missing.tsv")
    with open(miss, "w") as f:
        f.writelines("\t".join(x) + "\n" for x in rows if x[2] == day and x[1] in agg and x[0] in ("aggTrades", "klines"))
    mt = os.path.join(DL, "log", "miss.tsv")
    if os.path.exists(mt):
        os.remove(mt)
    rc = subprocess.run(["python3", CODE621 + "/tk621_dl.py", ld, DL, "16"], capture_output=True, text=True)
    if rc.returncode or (os.path.exists(mt) and os.path.getsize(mt)):
        return D.log("FAIL download (rc %d, %s)" % (rc.returncode, mt))
    for s in agg:                                                            # В-258: the klines csv is the kept form
        for z in ("%s/klines/%s/%s-1m-%s.zip" % (DL, s, s, day), "%s/klines/%s/%s-1m-%s.zip.sha256" % (DL, s, s, day)):
            if os.path.exists(z) and os.path.exists("%s/klines-csv/%s/%s.csv" % (DL, s, day)):
                os.remove(z)
    err = fund_step(D, W, day, agg)
    if err:
        return D.log(err)
    lk, err = acquire_lock()
    if err:
        return D.log(err)
    try:
        if foreign_engine():
            return D.log("BUSY (a foreign `breakout tick` runs outside the lock)")
        pk = subprocess.run(["python3", PACK, "--go", "--from", day, "--min-free-gb", "5"], capture_output=True, text=True)
        open(os.path.join(r, "pack.log"), "a").write("== %s\n%s%s\n" % (day, pk.stdout, pk.stderr))
        have = {s: tk_rows(s, day) for s in agg}
        bad = sorted(s for s, v in have.items() if v is None)
        if pk.returncode or bad:
            return D.log("FAIL pack (rc %d, no .tk for %d contracts, e.g. %s)" % (pk.returncode, len(bad), bad[:3]))
        D.rows = sum(have.values())
        zero = [s for s, v in have.items() if v == 0]
        # window tree: links of D (klines csv, aggTrades zip stub), then the whole-window convert
        for s in sorted(agg):
            for sub, src, name in (("klines", "%s/klines-csv/%s/%s.csv" % (DL, s, day), day + ".csv"),
                                   ("aggtrades", "%s/aggtrades/%s/%s-aggTrades-%s.zip" % (DL, s, s, day), "%s-aggTrades-%s.zip" % (s, day))):
                d = os.path.join(W, "tree", sub, s)
                os.makedirs(d, exist_ok=True)
                dst = os.path.join(d, name)
                if os.path.lexists(dst):
                    os.remove(dst)
                os.symlink(os.path.realpath(src), dst)
        err = rebuild_cache(D, W, day, agg)
        if err:
            return D.log(err)
        open(os.path.join(W, "LAST_DAY"), "w").write(day + "\n")
    finally:
        release_lock(lk)
    return D.log("OK" + (" (zero-row files: %d)" % len(zero) if zero else "") + " (funding rows +%d)" % D.fund_rows)


def rebuild_only(a, last):
    """`--rebuild`: funding up to LAST_DAY, then the whole-window convert / bar check / swap under the engine lock (e.g. after the funding rows were extended)."""
    W = os.path.join(a.root, "win")
    D = Day(a, last)
    syms = set(open(os.path.join(W, "universe", "symbols-crypto.txt")).read().strip().split(","))
    err = fund_step(D, W, last, syms)
    if not err:
        lk, err = acquire_lock()
        if not err:
            try:
                if foreign_engine():
                    err = "BUSY (a foreign `breakout tick` runs outside the lock)"
                else:
                    err = rebuild_cache(D, W, last, syms)
            finally:
                release_lock(lk)
    D.log(err or "REBUILD_OK")
    return 0 if not err or err.startswith("BUSY") else 1


def bootstrap(r):
    """First run: the window root = the TK-1000 window (tree links, universe, cache to 10.12); the old window itself is not touched."""
    W = os.path.join(r, "win")
    if os.path.exists(os.path.join(W, "LAST_DAY")):
        return
    os.makedirs(os.path.join(W, "universe"), exist_ok=True)
    os.makedirs(os.path.join(r, "universe"), exist_ok=True)
    for f in ("symbols-crypto.txt",):
        shutil.copy(os.path.join(SEED, "universe", f), os.path.join(W, "universe", f))
    shutil.copy(os.path.join(SEED, "universe", "symbols-crypto-c539.txt"), os.path.join(r, "universe", "symbols-crypto-c539.txt"))
    if not os.path.exists(os.path.join(W, "tree")):
        subprocess.run(["cp", "-a", os.path.join(SEED, "n2", "tree"), os.path.join(W, "tree")], check=True)   # symlinks stay symlinks
    if not os.path.exists(os.path.join(W, "cache")):
        os.makedirs(os.path.join(W, "cache"))
        for f in os.listdir(os.path.join(SEED, "n2", "cache")):
            os.link(os.path.join(SEED, "n2", "cache", f), os.path.join(W, "cache", f))                          # hard links: same inodes, no copy; the first swap drops them
    open(os.path.join(W, "LAST_DAY"), "w").write("2026-12-10\n")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default="/data/p42-daily")
    ap.add_argument("--day", default="")
    ap.add_argument("--dry", action="store_true")
    ap.add_argument("--rebuild", action="store_true", help="funding to LAST_DAY + convert / bar check / swap of the window cache, no day added")
    a = ap.parse_args()
    os.makedirs(a.root, exist_ok=True)
    bootstrap(a.root)
    last = open(os.path.join(a.root, "win", "LAST_DAY")).read().strip()
    yest = (now().date() - dt.timedelta(days=1)).isoformat()
    if a.rebuild:
        return rebuild_only(a, last)
    # default: every day after LAST_DAY up to yesterday; `--day D` is the same range cut at D (a day past LAST_DAY + 1 first fills the skipped days, in order)
    upto = a.day or yest
    days = [(d_of(last) + dt.timedelta(days=i)).isoformat() for i in range(1, (d_of(upto) - d_of(last)).days + 1)]
    if not days:
        print("nothing to do: LAST_DAY %s, %s %s" % (last, "--day" if a.day else "yesterday", upto))
        return 0
    if a.day and len(days) > 1:
        print("--day %s is past LAST_DAY %s + 1: filling the skipped days first: %s" % (a.day, last, ",".join(days[:-1])), flush=True)
    for day in days:
        st = run_day(a, day)
        if not st.startswith(("OK", "DRY")):
            return 0 if st.startswith(("NOTYET", "BUSY")) else 1          # NOTYET / BUSY: the timer retries; a real failure turns the unit red
    return 0


if __name__ == "__main__":
    sys.exit(main())
