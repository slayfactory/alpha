import glob, zipfile, io, csv
bad = 0; tot = 0; rows = 0; empty = 0
for f in glob.glob("/data/p42-tk858/oi/*/*.zip"):
    tot += 1
    try:
        with zipfile.ZipFile(f) as z, z.open(z.namelist()[0]) as fh:
            for r in csv.DictReader(io.TextIOWrapper(fh)):
                rows += 1
                if not r["sum_open_interest"]: empty += 1
                float(r["sum_open_interest"])
    except Exception as e:
        bad += 1
print("files", tot, "bad", bad, "rows", rows, "empty", empty)
