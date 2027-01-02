#!/bin/bash
# Glue (TK-1129), on srv: the rows builds-equal.sh wrote, compared again without the words `ref:` / `ext:`. usage: builds-compare.sh <work>
cd "$1/out" || exit 1
ref=271e21b7977be37c6df2e2ada6ea636491909e45
for sha in */; do
  sha=${sha%/}
  for d in 2026-12-28 2026-04-14; do
    n=$(diff <(sed -E 's/(ref|ext):[0-9.]+ ?//g' "$ref/$d.tsv") <(sed -E 's/(ref|ext):[0-9.]+ ?//g' "$sha/$d.tsv") | grep -c '^[<>]')
    echo "$sha $d rows=$(($(wc -l <"$sha/$d.tsv") - 1)) lines_apart=$n"
  done
done
