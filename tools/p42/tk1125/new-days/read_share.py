# Glue: TK-1125 § 5 (2): the archive's contract-days (`sym<tab>YYYY-MM-DD`) against the rows of the engine's `days.tsv` (the days it
# really read). Prints two rows of coverage.tsv and writes the days not read. Counts names only, no price.
import datetime
import sys

archive, days, missing = sys.argv[1:4]
epoch = datetime.date(1970, 1, 1)
with open(archive) as f:
    asked = {(s, d) for s, d in (line.split() for line in f)}
with open(days) as f:
    head = f.readline().rstrip("\n").split("\t")
    i, j = head.index("sym"), head.index("day")
    read = {(c[i], str(epoch + datetime.timedelta(int(c[j])))) for c in (line.rstrip("\n").split("\t") for line in f)}
lost = sorted(asked - read)
with open(missing, "w") as f:
    f.writelines(f"{s}\t{d}\n" for s, d in lost)
share = 1 - len(lost) / len(asked) if asked else 0.0
print(f"engine_read_share\t{share:.5f}")
print(f"engine_read_verdict\t{'pass' if asked and share >= 0.99 else 'STOP'}")
