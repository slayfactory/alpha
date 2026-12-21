#!/usr/bin/env python3
"""Compare the book rows of a sample run with the reference book by cell id: byte-equal rows (`cell`, `part`, `block` key). Also coin3 rows by (cell, phase). Prints counts."""
import sys, hashlib
def rows(path):
    d = {}
    with open(path, "rb") as f:
        for ln in f:
            if ln.startswith(b"#") or ln.startswith(b"cell\t"):
                continue
            k = ln.split(b"\t", 3)
            d[(k[0], k[1], k[2]) if path.endswith("book.tsv") else (k[0], k[1])] = ln
    return d
sample, ref = sys.argv[1], sys.argv[2]
a, b = rows(sample), rows(ref)
bad = [k for k in a if b.get(k) != a[k]]
print(f"{sample}: {len(a)} rows, missing in ref {sum(1 for k in a if k not in b)}, different {len(bad)}")
h = hashlib.sha256()
for k in sorted(a):
    h.update(a[k])
print("sha256 of the sample's rows (sorted by key):", h.hexdigest())
if bad:
    print("first differing keys:", bad[:5])
sys.exit(1 if bad else 0)
