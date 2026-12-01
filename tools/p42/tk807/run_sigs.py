"""TK-807: dump of ALL R2 breakout signals (short side) per window — engine `breakout tick`, P42_SIGSX_ONLY (no portfolio), R2 keys as TK-800/815.
srv, stdlib. Output: <out>/<window>/... short-sigsx.csv (columns: sym, level, sig_ms from window T0, dist_e8, level_px_e8, born, end, first_bar, natr_e8, members).
  BIN=<binary> python3 run_sigs.py <out> [window,window,...]"""
import os, sys, time
sys.path.insert(0, "/data/p42-tk800")
import tk800_run as T  # noqa: E402

BIN = os.environ["BIN"]
out = sys.argv[1]
wins = sys.argv[2].split(",") if len(sys.argv) > 2 else list(T.WIN)
os.environ["P42_SIGSX"] = "0:999"
os.environ["P42_SIGSX_ONLY"] = "1"
for w in wins:
    t = time.time()
    T.engine(BIN, out, w, [("R2", T.R2)], threads=6)
    print(w, round(time.time() - t), "s", flush=True)
