#!/usr/bin/env python3
"""TK-822 T1 (PS-1117): r2 trades closed before the cut - full run vs truncated run, as sets of text lines.

  trunc_cmp.py <full-out-root> <trunc-out-root> [variant]
Prints per window: rows compared, missing / extra / changed, sum of net differences ($ on the 1 500 $ position). Exit 1 on any difference.
"""
import sys

DAY = 86_400_000
CUT = {"m03": 35, "wb": 47, "wc": 50}


def rows(path, cut_ms):
    out = {}
    with open(path) as f:
        head = f.readline().rstrip("\n").split(",")
        ix, isym, ilv, isg, inet = (head.index(c) for c in ("exit_ms", "sym", "level", "sig_ms", "net"))
        for line in f:
            p = line.rstrip("\n").split(",")
            if int(p[ix]) < cut_ms:
                out[(p[isym], p[ilv], p[isg])] = (line.rstrip("\n"), float(p[inet]))
    return out


def main():
    full, trunc = sys.argv[1], sys.argv[2]
    var = sys.argv[3] if len(sys.argv) > 3 else "r2"
    bad = 0
    for w, d in CUT.items():
        a = rows(f"{full}/{w}/{var}/short-trades.csv", d * DAY)
        b = rows(f"{trunc}/{w}/{var}/short-trades.csv", d * DAY)
        miss = [k for k in a if k not in b]
        extra = [k for k in b if k not in a]
        chg = [k for k in a if k in b and a[k][0] != b[k][0]]
        dnet = 3 * (sum(v[1] for v in b.values()) - sum(v[1] for v in a.values()))
        bad += len(miss) + len(extra) + len(chg)
        print(f"{w}: compared {len(a)} full / {len(b)} trunc; missing {len(miss)} extra {len(extra)} changed {len(chg)}; d sum net {dnet:+.4f} $")
        for k in (miss + extra + chg)[:6]:
            print("   ", "full ", a.get(k, ("-",))[0][:150])
            print("   ", "trunc", b.get(k, ("-",))[0][:150])
    print("T1", "CLEAN" if bad == 0 else f"DIFF {bad}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
