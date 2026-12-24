# Glue: TK-1125, МПУ / МПП after a moved way out: `book stop-news`'s rows of cell 3404 by the binary that kept the source cell's `mfe_bps` / `mae_bps`
# (`reject/runs.tgz`) against the one that counts them again. W = /dev/shm/tk1125-mpu: stored/ = the tarball, new/ = the output of the new binary over its four engine grids.
import pandas as pd

W = "/dev/shm/tk1125-mpu"
K = ["job", "coin", "pos", "lot", "sd", "t_in_ms"]
tot = dict(rows=0, moved=0, changed=0, changed_not_moved=0, unmoved_bytes_differ=0, other_columns_differ=0)
top = dict(mfe_bps=0.0, mae_bps=0.0)
keep = {}
for p in (0, 500, 250, 750):
    def lines(path, cell):
        with open(path) as f:
            head = f.readline().rstrip("\n").split("\t")
            rows = [l.rstrip("\n").split("\t") for l in f]
        return head, [r for r in rows if r[0] == cell]

    head, old = lines(f"{W}/stored/tk1125-reject-sn/p{p}/fills.tsv", "3404")
    _, new = lines(f"{W}/new/p{p}/fills.tsv", "3404")
    _, src = lines(f"{W}/stored/tk1125-reject-run/p{p}/fills.tsv", "1504")
    assert len(old) == len(new) == len(src)
    ix = {c: head.index(c) for c in head}
    for o, n, s in zip(old, new, src):
        assert [o[ix[c]] for c in K] == [n[ix[c]] for c in K] == [s[ix[c]] for c in K]
        moved = o[ix["t_out_ms"]] != s[ix["t_out_ms"]] or o[ix["p_out"]] != s[ix["p_out"]]
        diff = [c for c in head if o[ix[c]] != n[ix[c]]]
        tot["rows"] += 1
        tot["moved"] += moved
        tot["changed"] += bool(diff)
        tot["changed_not_moved"] += bool(diff) and not moved
        tot["unmoved_bytes_differ"] += (not moved) and o != n
        tot["other_columns_differ"] += bool(set(diff) - {"mfe_bps", "mae_bps"})
        for c in top:
            top[c] = max(top[c], abs(float(n[ix[c]]) - float(o[ix[c]])))
        if p == 0 and diff:
            keep[(o[ix["coin"]], float(o[ix["sd"]]), int(o[ix["t_in_ms"]]))] = (float(n[ix["mfe_bps"]]) - float(o[ix["mfe_bps"]]), float(n[ix["mae_bps"]]) - float(o[ix["mae_bps"]]))
    for part in ("rr-lots", "blow-orders"):
        a, b = (lines(f"{W}/{d}/p{p}/{part}.tsv", "3404")[1] for d in ("stored/tk1125-reject-sn", "new"))
        print(f"grid {p} {part}.tsv 3404 rows equal: {a == b}")
print("four grids", tot, "largest change, bps", {k: round(v, 1) for k, v in top.items()})
L = pd.read_csv("/data/tk1125/one-clock/out/f1/lots.tsv", sep="\t")
L = L[L["phase"] == 0]
size = {(r.coin, float(r.sd), int(r.t_in_ms)): r.size_usd for r in L.itertuples()}
on = [(k, v) for k, v in keep.items() if k in size]
print(f"grid 0: {len(keep)} rows changed, {len(on)} of them on the page (fixed 1x): worst wider {sum(v[1] < 0 for _, v in on)}, best wider {sum(v[0] > 0 for _, v in on)}")
gap = sorted(((max(abs(v[0]), abs(v[1])) * 1e-4 * size[k] / 500 * 100, k, v) for k, v in on), reverse=True)
for pct, (coin, sd, t), v in gap[:3]:
    print(f"  {coin} {'long' if sd > 0 else 'short'} {pd.Timestamp(t + 4 * 3600_000, unit='ms'):%d.%m %H:%M:%S} GMT+4: {'worst' if abs(v[1]) >= abs(v[0]) else 'best'} {pct:.2f} % of 500 $ ({pct * 5:.2f} $, {max(abs(v[0]), abs(v[1])):.0f} bps)")
