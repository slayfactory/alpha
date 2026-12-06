#!/usr/bin/env python3
"""TK-916 (copy of TK-901): finish one downloaded batch after `store-fill` (В-258: no raw copies kept).
  python3 tk916_batch.py <plan_batch_dir> <work_dir> --store <tick-store> --final <root>
1. check — every listing row of the batch (missing.tsv): zip present (in <work> or already moved to <root>), size = listing, published sha256
   (sidecar written by tk916_dl.py after the .CHECKSUM match); aggTrades: `.tk` in the store with a header equal to the zip size + mtime
   (`store.rs` offsets 8 / 16 / 24, as srv-zip-stub.py `tk_ok`). Any problem → exit 1, nothing is stubbed.
2. manifest — <root>/manifest/<id>.jsonl {kind, sym, day, bytes, mtime_ns, sha256, etag} (sha256 + ETag at download time, TK-898 risk 7).
3. stub — aggTrades zip → sparse file of the same size and mtime to the ns (0 blocks), `.tk` header re-checked on the stub.
4. move — aggTrades stubs → <root>/aggtrades/<SYM>/, klines zips → <root>/klines/<SYM>/ (rename, mtime kept); sidecars deleted.
Writes <plan_batch_dir>/check.json. Idempotent (a restart after a partial move finds the files in <root>)."""
import argparse
import json
import os
import struct
import sys
import time

MAGIC = b"TK42"


def tk_ok(store, coin, day, st):
    try:
        with open(os.path.join(store, coin, "%s-%s.tk" % (coin, day)), "rb") as f:
            h = f.read(28)
    except OSError:
        return False
    if len(h) < 28 or h[:4] != MAGIC:
        return False
    size, sec = struct.unpack_from("<QQ", h, 8)
    ns = struct.unpack_from("<I", h, 24)[0]
    return size == st.st_size and sec == st.st_mtime_ns // 10**9 and ns == st.st_mtime_ns % 10**9


def is_stub(st):
    return st.st_size > 0 and st.st_blocks == 0


def make_stub(p, size, mtime_ns, mode):
    tmp = p + ".stubtmp"
    with open(tmp, "wb") as f:
        f.truncate(size)
    os.utime(tmp, ns=(mtime_ns, mtime_ns))
    os.chmod(tmp, mode)
    st = os.lstat(tmp)
    if st.st_size != size or st.st_mtime_ns != mtime_ns:
        os.remove(tmp)
        raise SystemExit("stub %s: size or mtime differ" % p)
    os.replace(tmp, p)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("plan")
    ap.add_argument("work")
    ap.add_argument("--store", required=True)
    ap.add_argument("--final", required=True)
    a = ap.parse_args()
    bid = os.path.basename(a.plan.rstrip("/"))
    rows = [l.rstrip("\n").split("\t") for l in open(a.plan + "/missing.tsv", encoding="utf-8")]
    items, bad = [], {}
    for kind, s, d, size, etag in rows:
        sub, name = ("aggtrades", f"{s}-aggTrades-{d}.zip") if kind == "aggTrades" else ("klines", f"{s}-1m-{d}.zip")
        w, f = f"{a.work}/{sub}/{s}/{name}", f"{a.final}/{sub}/{s}/{name}"
        if os.path.exists(w):
            p, moved = w, False
        elif os.path.exists(f):
            p, moved = f, True
        else:
            bad.setdefault("no_zip", []).append((kind, s, d))
            continue
        st = os.lstat(p)
        if st.st_size != int(size):
            bad.setdefault("size", []).append((kind, s, d, st.st_size, size))
            continue
        sha = None
        if not moved:
            try:
                sha = open(w + ".sha256").read().split()[0]
            except (OSError, IndexError):
                bad.setdefault("no_sha256", []).append((kind, s, d))
                continue
        if kind == "aggTrades" and not tk_ok(a.store, s, d, st):
            bad.setdefault("no_tk", []).append((s, d))
            continue
        items.append((kind, s, d, int(size), etag, p, f, moved, st, sha))
    R = {"batch": bid, "rows": len(rows), "ok": len(items), "problems": {k: len(v) for k, v in bad.items()},
         "examples": {k: v[:5] for k, v in bad.items()},
         "agg": sum(1 for i in items if i[0] == "aggTrades"), "klines": sum(1 for i in items if i[0] != "aggTrades"),
         "agg_bytes": sum(i[3] for i in items if i[0] == "aggTrades"), "kl_bytes": sum(i[3] for i in items if i[0] != "aggTrades")}
    if bad:
        R["status"] = "FAIL"
        json.dump(R, open(a.plan + "/check.json", "w"), indent=1)
        print(json.dumps(R))
        return 1
    os.makedirs(a.final + "/manifest", exist_ok=True)
    man = a.final + "/manifest/%s.jsonl" % bid
    have = set()
    if os.path.exists(man):
        have = {(r["kind"], r["sym"], r["day"]) for r in map(json.loads, open(man, encoding="utf-8"))}
    stubs = moved_n = 0
    with open(man, "a", encoding="utf-8") as mf:
        for kind, s, d, size, etag, p, f, moved, st, sha in items:
            if moved:
                continue
            if (kind, s, d) not in have:
                mf.write(json.dumps({"kind": kind, "sym": s, "day": d, "bytes": size, "mtime_ns": st.st_mtime_ns, "sha256": sha, "etag": etag}) + "\n")
            if kind == "aggTrades" and not is_stub(st):
                make_stub(p, size, st.st_mtime_ns, st.st_mode & 0o777)
                st2 = os.lstat(p)
                if not (is_stub(st2) and tk_ok(a.store, s, d, st2)):
                    raise SystemExit("stub check failed %s" % p)
                stubs += 1
        mf.flush()
        os.fsync(mf.fileno())
    for kind, s, d, size, etag, p, f, moved, st, sha in items:
        if moved:
            continue
        os.makedirs(os.path.dirname(f), exist_ok=True)
        os.rename(p, f)
        if os.path.exists(p + ".sha256"):
            os.remove(p + ".sha256")
        moved_n += 1
    R.update(status="OK", stubs=stubs, moved=moved_n, ts=time.strftime("%FT%TZ", time.gmtime()))
    json.dump(R, open(a.plan + "/check.json", "w"), indent=1)
    print(json.dumps(R))
    return 0


if __name__ == "__main__":
    sys.exit(main())
