# Glue: TK-1125 H-643, srv: cuts the walk's input to the sticks' lots whose limit at the stop did not take at its arrival -
# the rows of `walkin/<range>/p*/fills.tsv` whose key is a stick row of the lots' tables with an exit other than the market's.
# Computes nothing. usage: pick.py <tables dir> <walkin/range dir> <range's table name>
import pathlib, subprocess, sys

tables, walkin, name = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), sys.argv[3]
keys = {}
for flight, cell in ((3, "8703"), (4, "8704"), (6, "8706"), (8, "8708")):
    path = tables / f"lots-{name}-{flight}ms.tsv.zst"
    text = subprocess.run(["zstd", "-dc", str(path)], check=True, capture_output=True, text=True).stdout
    head, want = None, set()
    for line in text.splitlines():
        if line.startswith("#"):
            continue
        f = line.split("\t")
        if head is None:
            head = {h: i for i, h in enumerate(f)}
            continue
        if f[head["stream"]] == "v4":
            continue
        if (f[head["t_out"]], f[head["net"]]) != (f[head["t_market"]], f[head["net_market"]]):
            want.add((int(f[head["grid"]]), f[head["coin"]], int(f[head["sd"]]), int(f[head["fill"]])))
    keys[cell] = want
    print(f"{name} {flight} ms: {len(want)} stick lots to walk")
for p in (0, 500, 250, 750):
    path = walkin / f"p{p}" / "fills.tsv"
    lines = path.read_text().splitlines()
    head = {h: i for i, h in enumerate(lines[0].split("\t"))}
    out = [lines[0]]
    for line in lines[1:]:
        f = line.split("\t")
        key = (p, f[head["coin"]], 1 if int(f[head["sd"]]) > 0 else -1, int(f[head["t_in_ms"]]))
        if key in keys.get(f[head["cell"]], ()):
            out.append(line)
    path.write_text("\n".join(out) + "\n")
    print(f"p{p}: {len(lines) - 1} -> {len(out) - 1}")
