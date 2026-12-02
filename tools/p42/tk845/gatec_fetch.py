#!/usr/bin/env python3
"""TK-845 gate c, step 2: fetch the stub zips listed in gatec/need.jsonl from the Storage Box into gatec/zips/<SYM>/ (own dir, nothing outside is touched), sha256-verified.
  python3 gatec_fetch.py /data/p42-tk845 [threads]"""
import concurrent.futures as cf, hashlib, json, os, subprocess, sys, time
root = sys.argv[1]; TH = int(sys.argv[2]) if len(sys.argv) > 2 else 4
recs = [json.loads(l) for l in open(f"{root}/gatec/need.jsonl")]
recs = [r for r in recs if r["stub"]]
t0 = time.time(); done = [0, 0]
def one(r):
    d = f"{root}/gatec/zips/{r['sym']}"; os.makedirs(d, exist_ok=True)
    dst = f"{d}/{r['sym']}-aggTrades-{r['day']}.zip"
    if os.path.exists(dst) and os.path.getsize(dst) == r["bytes"]: return 0
    subprocess.run(["rsync", "-e", "ssh -o BatchMode=yes", "box:" + r["box"], dst + ".part"], check=True)
    h = hashlib.sha256()
    with open(dst + ".part", "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""): h.update(b)
    if h.hexdigest() != r["sha256"]: raise SystemExit("sha256 mismatch " + dst)
    os.replace(dst + ".part", dst)
    return r["bytes"]
with cf.ThreadPoolExecutor(TH) as ex:
    for i, b in enumerate(ex.map(one, recs)):
        done[0] += 1; done[1] += b
        if done[0] % 20 == 0: print(f"{time.time()-t0:.0f}s {done[0]}/{len(recs)} {done[1]/1e6:.0f} MB {done[1]/1e6/(time.time()-t0):.1f} MB/s", flush=True)
print(f"DONE {time.time()-t0:.0f}s {done[1]/1e6:.0f} MB", flush=True)
