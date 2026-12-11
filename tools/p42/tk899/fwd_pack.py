#!/usr/bin/env python3
"""TK-899 A3: pack the forward aggTrades zips (`/data/p42-tk616/fwd/dl/aggtrades`) as the historical windows are packed: the day's trades go to
the engine's tick store (`<store>/<SYM>/<SYM>-<day>.tk`, written by `breakout store-fill`, a pure function of the zip, key = zip size + mtime),
then the zip becomes a sparse stub of the same size and mtime (allocated 0 B) — every reader takes the store first (engine `--tick-store`,
tape.py, tk753_book.py), the downloader skips a file with its `.sha256` and the same size.

  python3 fwd_pack.py [--go] [--from 2026-11-14] [--dl DIR] [--store DIR] [--bin BIN] [--log FILE]

1. real zips (allocated ≥ half the size) of days ≥ --from with no valid store file (key and length) → a link tree → `store-fill` (new files only:
   a store file with another key is never overwritten — such zips stay real);
2. every real zip of days ≥ --from whose store file is valid → stub (truncate to 0, sparse back to the size, mtime restored; checked by stat).
Without --go: counts only. Run under the engine lock /data/p42-engine.lock (a reader must not see the zip between truncate and utime)."""
import argparse, os, shutil, struct, subprocess, sys, time

HEAD_LEN, MAGIC, VERSION = 96, b"TK42", 2


def tk_valid(tk, st):
    """The store file exists, has version 2, the zip's key (size, mtime) and the length its header gives (as `TickStore::valid_rows`)."""
    try:
        with open(tk, "rb") as f:
            h = f.read(HEAD_LEN)
            ln = os.fstat(f.fileno()).st_size
    except OSError:
        return None
    if len(h) < HEAD_LEN or h[:4] != MAGIC:
        return False
    ver, size, ms, mns = struct.unpack_from("<IQqI", h, 4)
    comp_a, comp_q = struct.unpack_from("<I", h, 68)[0], struct.unpack_from("<I", h, 92)[0]
    key_ok = ver == VERSION and (size, ms, mns) == (st.st_size, st.st_mtime_ns // 10**9, st.st_mtime_ns % 10**9)
    return key_ok and ln == HEAD_LEN + comp_a + comp_q


def scan(a):
    real = []
    for sym in sorted(os.listdir(a.dl)):
        d = os.path.join(a.dl, sym)
        if not os.path.isdir(d):
            continue
        for f in sorted(os.listdir(d)):
            if not f.endswith(".zip") or f[-14:-4] < a.frm:
                continue
            p = os.path.join(d, f)
            st = os.stat(p)
            if st.st_size and st.st_blocks * 512 >= st.st_size // 2:
                real.append((sym, f[-14:-4], p, st))
    return real


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--go", action="store_true")
    ap.add_argument("--min-free-gb", default="40", help="store-fill refuses below this free space (TK-1000: 5 at 38 GB free; the daily flow keeps 40)")
    ap.add_argument("--from", dest="frm", default="2026-11-14")
    ap.add_argument("--dl", default="/data/p42-tk616/fwd/dl/aggtrades")
    ap.add_argument("--store", default="/data/p42-tk599/tick-store")
    ap.add_argument("--bin", default="/data/tk855/bin/alpha-live.tk885")
    ap.add_argument("--work", default="/data/p42-tk616/fwd/pack")
    ap.add_argument("--log", default="/data/p42-tk616/fwd/pack/stub.log")
    a = ap.parse_args()
    real = scan(a)
    st_of = {p: tk_valid(os.path.join(a.store, s, f"{s}-{d}.tk"), st) for s, d, p, st in real}
    need = [(s, d, p) for s, d, p, st in real if st_of[p] is None]      # no store file at all
    other = [p for s, d, p, st in real if st_of[p] is False]           # a store file with another key / broken: left real
    print(f"real zips ≥ {a.frm}: {len(real)}, store valid {sum(v is True for v in st_of.values())}, no store file {len(need)}, other key {len(other)}")
    if not a.go:
        return 0
    os.makedirs(a.work, exist_ok=True)
    if need:
        lt = os.path.join(a.work, "fill")
        shutil.rmtree(lt, ignore_errors=True)
        for s, d, p in need:
            os.makedirs(os.path.join(lt, s), exist_ok=True)
            os.symlink(p, os.path.join(lt, s, os.path.basename(p)))
        env = dict(os.environ, P42_T0=min(d for _, d, _ in need))
        r = subprocess.run([a.bin, "breakout", "store-fill", "--trades", lt, "--store", a.store, "--threads", "4", "--min-free-gb", a.min_free_gb,
                            "--report", os.path.join(a.work, "fill-report")], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        print(r.stdout[-600:])
        if r.returncode:
            print("store-fill failed rc", r.returncode)
            return 2
        real = scan(a)
    n = freed = 0
    with open(a.log, "a") as log:
        for s, d, p, st in real:
            if tk_valid(os.path.join(a.store, s, f"{s}-{d}.tk"), st) is not True:
                continue
            alloc = st.st_blocks * 512
            with open(p, "r+b") as f:
                f.truncate(0)
                f.truncate(st.st_size)
            os.utime(p, ns=(st.st_atime_ns, st.st_mtime_ns))
            s2 = os.stat(p)
            if (s2.st_size, s2.st_mtime_ns) != (st.st_size, st.st_mtime_ns):
                print("STUB KEY MISMATCH", p)
                return 3
            log.write(f"{time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())} stub {alloc} {p}\n")
            n += 1
            freed += alloc
    print(f"stubbed {n} zips, freed {freed / 1e9:.2f} GB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
