# Glue: TK-1125 new-day chain, the walk of the new lots only. A lot's walk reads its own fill, the books and the tape up to its exit,
# so a lot that left a day before the first new one has the row the run before wrote. Selects and renames, computes nothing.
# usage: walk_splice.py split <pass dir> <prev pass dir> <before ms>   -> <pass>/new/p<g>/{fills,macd-shape}.tsv (what to walk)
#        walk_splice.py merge <pass dir> <prev pass dir> <table> [cells]  <- <pass>/new/<table>, <prev>/<table>; writes <pass>/<table>
#                       <table> = walk.tsv | walk-site.tsv | quotes-oct.tsv (cells: the comma list the walk was asked for)
import os, sys

GRIDS = ["0", "500", "250", "750"]


def rows(path):
    with open(path, encoding="utf-8") as fh:
        head = fh.readline().rstrip("\n").split("\t")
        return head, [ln.rstrip("\n").split("\t") for ln in fh]


def fill_key(r, at):
    # every field the walk reads, but the episode's and the position's numbers (counts that move from day to day)
    return (r[at["cell"]], r[at["phase"]], r[at["coin"]], r[at["sd"]], r[at["rung"]], int(r[at["t_in_ms"]]), float(r[at["p_in"]]),
            int(r[at["t_out_ms"]]), float(r[at["p_out"]]), r[at["how"]], float(r[at["net_bps"]]), float(r[at["net_usd"]]))


def fills_of(d, sub, g):
    head, body = rows(f"{d}/{sub}/p{g}/fills.tsv")
    return head, {n: i for i, n in enumerate(head)}, body


def ident(r, at):
    return (r[at["cell"]], r[at["phase"]], r[at["job"]], r[at["coin"]], r[at["pos"]], r[at["lot"]], r[at["t_in_ms"]])


def plan(d, prev, before):
    """[(grid, fill row, at, prev row or None)] in the walk's own order: grid by grid, row by row."""
    out = []
    for g in GRIDS:
        _, at, body = fills_of(d, "in", g)
        _, pat, pbody = fills_of(prev, "in", g)
        old = {}
        for r in pbody:
            old.setdefault(fill_key(r, pat), []).append(r)
        for r in body:
            k = fill_key(r, at)
            same = old.get(k)
            was = same.pop(0) if same and int(r[at["t_out_ms"]]) < before else None
            out.append((g, r, at, None if was is None else (was, pat)))
    return out


def split(d, prev, before):
    p = plan(d, prev, before)
    for g in GRIDS:
        head, at, _ = fills_of(d, "in", g)
        new = [r for gg, r, _, was in p if gg == g and was is None]
        os.makedirs(f"{d}/new/p{g}", exist_ok=True)
        with open(f"{d}/new/p{g}/fills.tsv", "w", encoding="utf-8", newline="\n") as fh:
            fh.write("".join("\t".join(r) + "\n" for r in [head] + new))
        shead, sbody = rows(f"{d}/in/p{g}/macd-shape.tsv")
        sat = {n: i for i, n in enumerate(shead)}
        want = {(r[at["cell"]], r[at["phase"]], r[at["job"]], r[at["coin"]], r[at["pos"]], r[at["lot"]]) for r in new}
        kept = [r for r in sbody if tuple(r[sat[n]] for n in ("cell", "phase", "job", "coin", "pos", "lot")) in want]
        with open(f"{d}/new/p{g}/macd-shape.tsv", "w", encoding="utf-8", newline="\n") as fh:
            fh.write("".join("\t".join(r) + "\n" for r in [shead] + kept))
    old = sum(was is not None for *_, was in p)
    print(f"walk: {len(p)} lots, {old} as the run before walked them, {len(p) - old} to walk")


def merge(d, prev, table, cells):
    p = plan(d, prev, int(os.environ["BEFORE"]))
    if cells:
        p = [x for x in p if x[1][x[2]["cell"]] in cells]
    head, new = rows(f"{d}/new/{table}")
    phead, old = rows(f"{prev}/{table}")
    if head != phead:
        sys.exit(f"STOP: {table}: the columns of the run before differ")
    at = {n: i for i, n in enumerate(head)}
    quotes = "kind" in at
    by = {}
    for src, body in ((0, new), (1, old)):
        for r in body:
            by.setdefault((src, r[at["kind"]] if quotes else "", ident(r, at)), []).append(r)
    kinds = []
    if quotes:
        for r in new + old:
            if r[at["kind"]] not in kinds:
                kinds.append(r[at["kind"]])
        kinds.sort(key=lambda k: (k != "exit", int(k[1:]) if k != "exit" else 0))
    out, missing = [head], 0
    for kind in kinds or [""]:
        used = {}
        for g, r, fat, was in p:
            src, row, rat = (0, r, fat) if was is None else (1, was[0], was[1])
            k = (src, kind, ident(row, rat))
            n = used.get(k, 0)
            have = by.get(k, [])
            if n >= len(have):
                missing += not quotes
                continue
            used[k] = n + 1
            line = list(have[n])
            if src:
                for name in ("job", "pos", "lot"):
                    line[at[name]] = r[fat[name]]
                if "file" in at:
                    line[at["file"]] = str(GRIDS.index(g))
            out.append(line)
    if missing:
        sys.exit(f"STOP: {table}: {missing} lots with no walked row")
    with open(f"{d}/{table}", "w", encoding="utf-8", newline="\n") as fh:
        fh.write("".join("\t".join(r) + "\n" for r in out))
    print(f"{table}: {len(out) - 1} rows")


if __name__ == "__main__":
    what, d, prev = sys.argv[1:4]
    if what == "split":
        split(d, prev, int(sys.argv[4]))
    else:
        merge(d, prev, sys.argv[4], set(sys.argv[5].split(",")) if len(sys.argv) > 5 else None)
