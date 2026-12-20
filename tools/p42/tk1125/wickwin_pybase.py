#!/usr/bin/env python3
"""TK-1125 month C windows: the Python base of the window stage (timing only, glue). `levers.stage_run` on 8 shards with the runs cut to the work `alpha-wickwin` does (the base lever: the burst windows (H) and the main
selector's armed windows (T)), then `wick_only.stage_frozen`; the walls go to stdout. The windows of the other selectors and the 44 other levers (`levers.RUNS`, 145 runs) are NOT run, the status -2 of a window another
selector arms is therefore not the stored one (the frozen set does not read it).
usage (srv): PYTHONPATH=/data/tk1125/code-win /data/tk592/venv/bin/python wickwin_pybase.py <attrs.npz> <events.npz> <watch.npz> <out dir> [shards]"""
import multiprocessing as mp
import subprocess
import sys
import time

import levers as lv

attrs, events, watch, outd = sys.argv[1:5]
n = int(sys.argv[5]) if len(sys.argv) > 5 else 8
lv.RUNS = [("H", -1, 0), ("T", lv.MAIN_SEL, 0)]
t0 = time.time()
with mp.Pool(n) as pool:
    pool.map(lv._run_shard, [(attrs, events, watch, f"{outd}/s2", s, n) for s in range(n)])
t1 = time.time()
print(f"WALL levers.stage_run (base lever, H + main selector T, {n} shards) {t1 - t0:.1f} s", flush=True)
subprocess.run([sys.executable, "wick_only.py", "stage_frozen", attrs, events, watch, f"{outd}/s2", f"{outd}/frozen"], check=True)
t2 = time.time()
print(f"WALL wick_only.stage_frozen {t2 - t1:.1f} s; total {t2 - t0:.1f} s", flush=True)
