#!/usr/bin/env python3
"""TK-955 critic: full-replay equality check (validate955 full) on a random sample of stored coin-hours across both years —
22 coins (11 with 2025 hours, 11 with 2026 hours), 2 random hours each, seed 955; warm-up (hour of seg0 .. hour) ≤ 3 raw hours.
Raw hours -> RAW/<sym>/ (deleted per coin). One process. stdout = the validate955 full lines per coin."""
import sys, os, glob, random, shutil, subprocess, collections
sys.path[:0] = ["/data/tk955/code/tk930", "/data/tk955/code/tk955"]
import chft, pack955
OUT, RAW, H = "/data/tk955/win", os.environ.get("TK955_RAW", "/data/tk955/sraw2"), 3_600_000
rng = random.Random(955)
files = collections.defaultdict(list)
for p in glob.glob(f"{OUT}/h/*/*.tk955"):
    files[p.split("/")[-2]].append(os.path.basename(p)[:-6])
pick = []
for yr in ("2025", "2026"):
    coins = sorted(s for s, hs in files.items() if any(h.startswith(yr) for h in hs) and s not in {c for c, _ in pick})
    for s in rng.sample(coins, 11):
        hs = [h for h in sorted(files[s]) if h.startswith(yr)]
        ok = []
        for h in rng.sample(hs, len(hs)):
            meta, _ = pack955.read(f"{OUT}/h/{s}/{h}.tk955")
            if meta["h"] - meta["seg0"] // H * H <= 2 * H:
                ok.append((h, meta["h"], meta["seg0"]))
            if len(ok) == 2:
                break
        pick.append((s, ok))
if os.environ.get("TK955_REPLACE"):  # replacements for coins that cannot run (BTCUSDT: OOM at 16 GB): N more 2026 coins, seed 9551
    rep_rng, taken = random.Random(9551), {c for c, _ in pick}
    for s in rep_rng.sample(sorted(c for c, hs in files.items() if c not in taken and any(h.startswith("2026") for h in hs)), int(os.environ["TK955_REPLACE"])):
        hs = [h for h in sorted(files[s]) if h.startswith("2026")]
        ok = []
        for h in rep_rng.sample(hs, len(hs)):
            meta, _ = pack955.read(f"{OUT}/h/{s}/{h}.tk955")
            if meta["h"] - meta["seg0"] // H * H <= 2 * H:
                ok.append((h, meta["h"], meta["seg0"]))
            if len(ok) == 2:
                break
        pick.append((s, ok))
print("SAMPLE", sum(len(x) for _, x in pick), "coin-hours,", len(pick), "coins:", [(s, [h for h, _, _ in ok]) for s, ok in pick], flush=True)
DONE = set(sys.argv[1:])  # coins already checked in an earlier run (resume)
for s, ok in pick:
    if s in DONE:
        continue
    os.makedirs(f"{RAW}/{s}", exist_ok=True)
    need = sorted({hh for _, h, seg0 in ok for hh in range(seg0 // H * H, h + H, H)})
    miss = set()
    for hh in need:
        import datetime as dt
        x = dt.datetime.fromtimestamp(hh / 1000, dt.timezone.utc)
        st, _ = chft.fetch(s, x.date().isoformat(), x.hour, "orderbook", f"{RAW}/{s}/{x.date().isoformat()}-{x.hour:02d}-orderbook.pq")
        if st == "404":
            miss.add(hh)
        else:
            assert st == "ok", (s, hh, st)
    skip = [h for h, hh_, seg0 in ok if any(seg0 // H * H <= m <= hh_ for m in miss)]
    if skip:
        print("SKIP", s, skip, "(a CHFT book hour of its replay is missing: 404)", flush=True)
    ok = [x for x in ok if x[0] not in skip]
    if not ok:
        shutil.rmtree(f"{RAW}/{s}", ignore_errors=True)
        continue
    r = subprocess.run([sys.executable, "-W", "ignore", "/data/tk955/code/tk955/validate955.py", "full", OUT, RAW, s] + [h for h, _, _ in ok], capture_output=True, text=True)
    print(r.stdout.strip(), r.stderr.strip()[-500:], flush=True)
    shutil.rmtree(f"{RAW}/{s}", ignore_errors=True)
print("DONE", flush=True)
