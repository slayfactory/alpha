#!/usr/bin/env python3
"""TK-1116: ONE screen pass over every level set of the re-run — `breakout grid --cells` per window, windows and level-set shards in parallel, one summary table, the pick list.

  screen_pass.py --bin <alpha binary> --levels <levels.txt> --out <dir> [--items items.tsv] [--windows y08,n1,… | all] [--cells base | neigh | axes | all]
                 [--procs 4] [--threads 2] [--shards 1 | --split block] [--cap-gb 2] [--inv main | evar | long] [--side short | long] [--e-axis …] [--natr-axis …] [--t1h-axis …] [--t24-axis …]
                 [--axes-ids id1,id2] [--resume]
TK-1116 full pass: `--inv` takes the side and the axes of the run from `screen_lib.INVOCATIONS` (main / evar / long); the explicit flags override. `--axes-ids` = level sets that get the `axes` cell list
while the rest get `--cells` (the base lines of the 398: every value of every axis of the run, one at a time). `--split block` makes a task of (window, block grid384 / tf15 / values / long) instead of a round-robin shard,
heavy tasks first; `--resume` skips a task whose `done.json` exists (an interrupted pass). `plan.json` in <dir> holds the run's axes, side, sets and expected cells (`screen_coverage.py` reads it).

Inputs: the levels file (`screen_levels.py`: `<id> <level keys> [filter keys]`), `items.tsv` (id, item, role; role base / value / old / old_no).
Cells (`--cells`): `base` = the lane base cell (e 0.25, e2 0.05, natr_min 0.4, t1h 0.6, t24 20, fw 30 fx 240) — ONE cell a level set; `neigh` = the base cell + its 4 e and 3 e2 neighbours (8);
`axes` = the base cell + every value of the e, e2, natr_min, t1h, t24 axes one at a time (17 cells); `all` = no list, the full 19 200 cells a set (the old pass). A set with the fresh-level keys (`fh`) takes the window variant 0 (the engine refuses `fh` with `fw > 0`).
Work: a task = (window, shard of level sets, round-robin); `--procs` tasks at once, each `breakout grid --threads <T>` (procs × threads ≈ cores); the caller holds the engine lock and the unit's MemoryMax.
Output (in <dir>): `<window>/s<k>/` (levels, cells list, `grid.log`, `cells.bin`, `axes.json`) · `screen-cells.tsv` (one row per set × window × cell × segment) · `screen-values.tsv` (per set × cell over the windows) ·
`screen-picks.tsv` (the pick list) · `screen-timing.tsv` (per set × window: rows s, cells s, total s, outcomes) · `screen-walls.tsv` (per task wall) — and the pass wall on stdout.

PICK RULE (written before any screen was read; the turbo-critic plan `kb/task/TK-1116/rerun-speed-plan.md` lever C: «the pick rule is written before the screen is read and takes, per item: the base value, the best by sum,
the steadiest by drawdown and by worst segment, and the value the old record itself named; an old «no» that the screen turns into a «yes» is always picked»). Over the pick cell (default the base cell), all windows:
  P1 the base value (role base) · P2 the best Σ net over the windows · P3 the smallest worst drawdown (max over windows and segments of the segment's drawdown) ·
  P4 the highest worst-segment Σ net (min over all window segments) · P5 the value the old record named (role old) ·
  P6 an old «no» (role old_no) whose screen reading is a «yes»: Σ net over the windows above the base value's AND at least as many windows with Σ net > 0 as the base value has.
Ties go to the first id in file order. A value picked by none of P1–P6 has a summary and no table. Net is the engine's `net` column (units as in `breakout tick`'s `short-trades.csv`); the screen is a selection aid,
a pick is not a verdict. `neigh` cells are summarised on their own rows, only the pick cell enters the rule.
"""
import argparse
import concurrent.futures as cf
import json
import os
import re
import resource
import subprocess
import sys
import time
from datetime import date

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import grid_gate as gg  # noqa: E402
import screen_lib as sl  # noqa: E402

LINE = re.compile(r"набор (\S+) \(№(\d+)\): записей (\d+) → слотов (\d+), исходов посчитано (\d+), клеток (\d+); "
                  r"строки ([\d.]+) с, таблица ([\d.]+) с, клетки ([\d.]+) с, итого ([\d.]+) с")


def busy_jiffies():
    """System busy CPU seconds, all cores (/proc/stat: user + nice + system + irq + softirq + steal)."""
    v = [int(x) for x in open("/proc/stat").readline().split()[1:]]
    return (sum(v[:3]) + v[5] + v[6] + (v[7] if len(v) > 7 else 0)) / os.sysconf("SC_CLK_TCK")


def read_levels(path):
    sets = []
    for ln in open(path):
        p = ln.split()
        if p and not p[0].startswith("#"):
            sets.append((p[0], ln.strip()))
    return sets


def task_run(a, plan, w, name, sets, env_w, segs):
    d = f"{a.out}/{w}/{name}"
    os.makedirs(d, exist_ok=True)
    if a.resume and os.path.exists(f"{d}/done.json"):
        j = json.load(open(f"{d}/done.json"))
        return w, name, j["rc"], j["wall"], d
    open(f"{d}/levels.txt", "w").write("".join(ln + "\n" for _, ln in sets))
    cmd_cells = ""
    if a.cells != "all":
        open(f"{d}/cells.txt", "w").write(sl.cells_text(sets, plan["axes_ids"], plan["axes_obj"], a.cells))
        cmd_cells = f"--cells {d}/cells.txt"
    segargs = " ".join(f"--seg {x}:{y}" for x, y in segs)
    env = f"P42_T0={env_w['t0']} P42_SIDES={plan['side']}"
    sideargs = "--side long" if plan["side"] == "long" else ""
    cmd = (f"{env} {a.bin} breakout grid --cache {env_w['cache']} --trades {env_w['trades']} --symbols '{env_w['syms']}' --threads {a.threads} --cap-gb {a.cap_gb} "
           f"--tick-store {env_w['ticks']} --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph {gg.GRAPH} --ftab @hot --levels {d}/levels.txt {segargs} "
           f"{plan['axes_cli']} {sideargs} {cmd_cells} --out {d}/out > {d}/grid.log 2>&1")
    t = time.time()
    rc = subprocess.run(cmd, shell=True).returncode
    wall = time.time() - t
    if rc == 0:
        json.dump(dict(rc=rc, wall=wall), open(f"{d}/done.json", "w"))
    return w, name, rc, wall, d


def decode(d, nseg):
    ax = json.load(open(f"{d}/out/axes.json"))
    return ax["levels"], gg.decode_cells(f"{d}/out/cells.bin", nseg, len(ax["levels"]))


def pick(rows, items, cell, base_id):
    """rows: {set id: [per window: [(n, nt, sum, peak, trough, dd, sq) per seg]]} of the pick cell; returns {id: [reasons]}."""
    summ = {}
    for sid, wins in rows.items():
        segs = [s for w in wins for s in w]
        summ[sid] = dict(
            n=sum(s[0] for s in segs), sm=sum(s[2] for s in segs),
            posw=sum(1 for w in wins if sum(s[2] for s in w) > 0),
            worst_dd=max(s[5] for s in segs), worst_seg=min(s[2] for s in segs))
    by_item = {}
    for sid, (item, role) in items.items():
        if sid in summ:
            by_item.setdefault(item, []).append(sid)
    out = {}
    for item, ids in by_item.items():
        def add(sid, why):
            out.setdefault(sid, []).append(f"{why}")
        base = [s for s in ids if items[s][1] == "base"]
        if base:
            add(base[0], "P1 base")
        add(max(ids, key=lambda s: (summ[s]["sm"], -ids.index(s))), "P2 best sum")
        add(min(ids, key=lambda s: (summ[s]["worst_dd"], ids.index(s))), "P3 smallest worst drawdown")
        add(max(ids, key=lambda s: (summ[s]["worst_seg"], -ids.index(s))), "P4 highest worst segment")
        for s in ids:
            if items[s][1] == "old":
                add(s, "P5 old record's value")
        for s in ids:
            if items[s][1] == "old_no" and base and summ[s]["sm"] > summ[base[0]]["sm"] and summ[s]["posw"] >= summ[base[0]]["posw"]:
                add(s, "P6 old no, screen yes")
    return out, summ


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True)
    ap.add_argument("--levels", required=True)
    ap.add_argument("--items")
    ap.add_argument("--out", required=True)
    ap.add_argument("--windows", default="all")
    ap.add_argument("--cells", default="base", choices=["base", "neigh", "axes", "all"])
    ap.add_argument("--procs", type=int, default=4)
    ap.add_argument("--threads", type=int, default=2)
    ap.add_argument("--shards", type=int, default=1)
    ap.add_argument("--split", default="shard", choices=["shard", "block"])
    ap.add_argument("--cap-gb", type=int, default=2)
    ap.add_argument("--inv", choices=sorted(sl.INVOCATIONS))
    ap.add_argument("--side", choices=["short", "long"])
    ap.add_argument("--e-axis")
    ap.add_argument("--natr-axis")
    ap.add_argument("--t1h-axis")
    ap.add_argument("--t24-axis")
    ap.add_argument("--axes-ids")
    ap.add_argument("--resume", action="store_true")
    ap.add_argument("--pick-cell")
    a = ap.parse_args()
    wins = list(gg.OWN) if a.windows == "all" else a.windows.split(",")
    sets = read_levels(a.levels)
    items = {}
    if a.items:
        for ln in open(a.items):
            p = ln.rstrip("\n").split("\t")
            if len(p) == 3:
                items[p[0]] = (p[1], p[2])
    for sid, _ in sets:
        items.setdefault(sid, ("all", "value"))
    plan = sl.plan_of(a.inv, a.side, a.e_axis, a.natr_axis, a.t1h_axis, a.t24_axis, a.axes_ids, sets)
    if a.split == "block":
        groups = {}
        for sid, ln in sets:
            groups.setdefault(sl.block_of(ln, items[sid][0], plan["side"]), []).append((sid, ln))
        shards = list(groups.items())
    else:
        shards = [(f"s{k}", sets[k::a.shards]) for k in range(a.shards)]
    os.makedirs(a.out, exist_ok=True)
    envs = {w: gg.win_env(w) for w in wins}
    segs = {w: gg.seg_days(w, envs[w]["t0"]) for w in wins}
    days = {w: (date.fromisoformat(gg.OWN[w][1]) - date.fromisoformat(gg.OWN[w][0])).days + 1 for w in wins}
    tasks = [(w, nm, sh) for w in wins for nm, sh in shards if sh]
    tasks = sl.order_tasks(tasks, days)
    pick_ix = tuple(int(x) for x in a.pick_cell.split(",")) if a.pick_cell else plan["axes_obj"].base_cell()
    exp_all = sl.expected_cells(sets, plan["axes_ids"], plan["axes_obj"], a.cells if a.cells != "all" else "base")
    json.dump(dict(inv=a.inv, side=plan["side"], axes=plan["axes_obj"].as_json(), axes_cli=plan["axes_cli"], cells_mode=a.cells, axes_ids=sorted(plan["axes_ids"]), windows=wins,
                   sets=[sid for sid, _ in sets], blocks={nm: [sid for sid, _ in sh] for nm, sh in shards}, base_cell=list(pick_ix),
                   expected_cells={sid: [list(c) for c in cs] for sid, cs in exp_all.items()} if a.cells != "all" else None),
              open(f"{a.out}/plan.json", "w"))
    t0 = time.time()
    j0, c0 = busy_jiffies(), resource.getrusage(resource.RUSAGE_CHILDREN)
    done = []
    with cf.ThreadPoolExecutor(a.procs) as ex:
        futs = [ex.submit(task_run, a, plan, w, nm, sh, envs[w], segs[w]) for w, nm, sh in tasks]
        for f in cf.as_completed(futs):
            r = f.result()
            done.append(r)
            print(f"task {r[0]} {r[1]} rc={r[2]} wall {r[3]:.1f}s", flush=True)
    wall = time.time() - t0
    j1, c1 = busy_jiffies(), resource.getrusage(resource.RUSAGE_CHILDREN)
    ours = (c1.ru_utime + c1.ru_stime) - (c0.ru_utime + c0.ru_stime)
    foreign = max(0.0, (j1 - j0) - ours) / max(ours, 1e-9) * 100.0   # CPU of everything else on the box over ours; over 6 % = CONTAMINATED
    bad = [r for r in done if r[2] != 0]
    maxrss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss / 1048576
    with open(f"{a.out}/screen-walls.tsv", "w") as f:
        f.write("window\tblock\trc\twall_s\n" + "".join(f"{w}\t{nm}\t{rc}\t{t:.1f}\n" for w, nm, rc, t, _ in sorted(done)))
    if bad:
        print("FAILED tasks:", [(r[0], r[1]) for r in bad])   # the tables below are still written from the tasks that finished (rc 1 at the end)
    # timing lines and cells of the finished tasks
    axo = plan["axes_obj"]
    cells_f = open(f"{a.out}/screen-cells.tsv", "w")
    cells_f.write("window\tset\te\te2\tnatr\tt1h\tt24\twin\tseg\tn\tnt\tsum\tpeak\ttrough\tdd\tsq\te_v\te2_v\tnatr_v\tt1h_v\tt24_v\n")
    tim_f = open(f"{a.out}/screen-timing.tsv", "w")
    tim_f.write("window\tblock\tset\trecords\tslots\toutcomes\tcells\trows_s\tcells_s\ttotal_s\n")
    rows = {}
    for w, nm, rc, t, d in sorted(done):
        if rc != 0:
            continue
        for ln in open(f"{d}/grid.log", errors="replace"):
            m = LINE.search(ln)
            if m:
                g = m.groups()
                tim_f.write(f"{w}\t{nm}\t{g[0]}\t{g[2]}\t{g[3]}\t{g[4]}\t{g[5]}\t{g[6]}\t{g[8]}\t{g[9]}\n")
        ids, cb = decode(d, len(segs[w]))
        for (ls, ix), sg in cb.items():
            sid = ids[ls]
            vals = "\t".join(f"{v:g}" for v in axo.values(ix))
            for si, s in enumerate(sg):
                cells_f.write(f"{w}\t{sid}\t" + "\t".join(map(str, ix)) + f"\t{si}\t{s[0]}\t{s[1]}\t" + "\t".join(f"{x:.6f}" for x in s[2:]) + f"\t{vals}\n")
            if ix == pick_ix:
                rows.setdefault(sid, {})[w] = sg
    cells_f.close()
    tim_f.close()
    full = {sid: [rows[sid][w] for w in wins if w in rows[sid]] for sid in rows}
    picks, summ = pick(full, items, pick_ix, None)
    with open(f"{a.out}/screen-values.tsv", "w") as f:
        f.write("set\titem\trole\twindows\tn\tsum\twindows_pos\tworst_seg_sum\tworst_dd\tpicked\n")
        for sid, _ in sets:
            if sid in summ:
                s = summ[sid]
                f.write(f"{sid}\t{items[sid][0]}\t{items[sid][1]}\t{len(full[sid])}\t{s['n']}\t{s['sm']:.4f}\t{s['posw']}\t{s['worst_seg']:.4f}\t{s['worst_dd']:.4f}\t{'; '.join(picks.get(sid, []))}\n")
    with open(f"{a.out}/screen-picks.tsv", "w") as f:
        f.write("item\tset\treasons\n" + "".join(f"{items[s][0]}\t{s}\t{'; '.join(r)}\n" for s, r in picks.items()))
    ncell = {"base": 1, "neigh": 8, "axes": "1+axes"}.get(a.cells, 19200)
    print(f"SCREEN PASS: inv {a.inv or '-'} side {plan['side']}, windows {len(wins)}, level sets {len(sets)}, cells/set {ncell}, split {a.split}, "
          f"tasks {len(tasks)} (procs {a.procs} × threads {a.threads}, cap-gb {a.cap_gb}), wall {wall:.1f} s, our CPU {ours:.0f} s, foreign CPU {foreign:.1f} % of ours, "
          f"largest process RSS {maxrss:.2f} GiB, failed tasks {len(bad)}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
