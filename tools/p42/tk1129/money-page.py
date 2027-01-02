#!/usr/bin/env python3
# Glue: writes kb/task/TK-1129/money-by-ms.md from money-page.tpl.md, every number of it read from money-by-ms/*.tsv (alpha-rows'
# and `xdoor money-count`'s output); with --check compares the page on disk with what the rows give. Counts nothing of its own
# but the differences of two cells.
import csv
import pathlib
import re
import sys

root = pathlib.Path(__file__).resolve().parents[3]
task = root / "kb/task/TK-1129"
sets, counts = {}, {}


def load(name):
    if name not in sets:
        path = task / "money-by-ms" / ("rows.tsv" if name == "k" else f"rows-{name}.tsv")
        with open(path, encoding="utf-8") as f:
            sets[name] = {(x["arm"], x["span"], x["side"], x["month"]): x for x in csv.DictReader(f, delimiter="\t")}
    return sets[name]


def row(name, arm, span="year", side="all", month="-"):
    return load(name)[(arm, span, side, month)]


def cell(x, field=""):
    got = {
        "fall": f"{float(x['fall_pct']):.2f}",
        "rr": f"{float(x['risk_reward']):.2f}",
        "usd": f"{float(x['usd']):.0f}",
        "lots": f"{float(x['lots']):.0f}",
    }
    return got[field] if field else " / ".join(got.values())


def share(key, span):
    if not counts:
        with open(task / "money-by-ms/count.tsv", encoding="utf-8") as f:
            for line in f:
                *k, sp, n = line.rstrip("\n").split("\t")
                counts[("\t".join(k), sp)] = int(n)
    # `key` = send or lot, then the streams: the crowded share in %
    head, streams = key.split("/")
    of = lambda c: sum(counts.get((f"{head}\t{s}\t{c}", span), 0) for s in streams.split("+"))
    return f"{100 * of('crowded') / (of('crowded') + of('calm')):.0f}"


def fill(m):
    parts = m.group(1).split(";")
    if parts[0] == "diff":  # diff;set;arm;base-set;base-arm[;span[;usd|lots]]
        span = parts[5] if len(parts) > 5 else "year"
        f = parts[6] if len(parts) > 6 else "usd"
        d = round(float(row(parts[1], parts[2], span)[f])) - round(float(row(parts[3], parts[4], span)[f]))
        return f"{d:+d}"
    if parts[0] == "share":
        return share(parts[1], parts[2] if len(parts) > 2 else "year")
    name, arm = parts[0], parts[1]
    span, side, month, field = (parts[2:] + ["", "", "", ""])[:4]
    return cell(row(name, arm, span or "year", side or "all", month or "-"), field)


def main():
    text = (root / "tools/p42/tk1129/money-page.tpl.md").read_text(encoding="utf-8")
    page = re.sub(r"\{\{([^{}]+)\}\}", fill, text)
    out = task / "money-by-ms.md"
    if "--check" in sys.argv:
        old = out.read_text(encoding="utf-8")
        bad = [i + 1 for i, (a, b) in enumerate(zip(old.splitlines(), page.splitlines())) if a != b]
        if bad or len(old.splitlines()) != len(page.splitlines()):
            sys.exit(f"money-by-ms.md differs from the rows at lines {bad[:20]}")
        print(f"money-by-ms.md: {len(page.splitlines())} lines, every number from the rows")
    else:
        out.write_text(page, encoding="utf-8", newline="\n")
        print(f"written: {len(page.splitlines())} lines")


if __name__ == "__main__":
    main()
