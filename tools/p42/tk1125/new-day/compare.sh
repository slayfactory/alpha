#!/bin/bash
# Glue: TK-1125 new-day chain, two runs of the same days side by side: every table and every file of the staged page's data, byte for
# byte; each difference named. Not compared: logs and the walk's printed summaries (they speak of the lots walked, not of the table).
# usage (srv): compare.sh <run dir> <the other run dir>
export LC_ALL=C
A=${1:?run}; B=${2:?other run}; n=0; bad=0
list() { (cd $1 && find range/list range/ctx-db pass/list1.tsv pass/crossed1/crossed.tsv pass/crossed2/crossed.tsv pass/new pass/all/sn pass/all/in pass/all/walk.tsv pass/all/walk-site.tsv pass/all/quotes-oct.tsv pass/all/exits.tsv site-new size read plain exp/page -type f ! -name '*.log' 2>/dev/null | sort); }
list $A > /tmp/cmp.a.$$; list $B > /tmp/cmp.b.$$
echo "files: $(wc -l < /tmp/cmp.a.$$) | $(wc -l < /tmp/cmp.b.$$); only here: $(comm -23 /tmp/cmp.a.$$ /tmp/cmp.b.$$ | wc -l), only there: $(comm -13 /tmp/cmp.a.$$ /tmp/cmp.b.$$ | wc -l)"
comm -3 /tmp/cmp.a.$$ /tmp/cmp.b.$$ | head -20
while IFS= read -r f; do
  n=$((n+1))
  cmp -s "$A/$f" "$B/$f" && continue
  # a gzip's header holds no time here, but its bytes may differ with equal text
  case $f in *.gz) [ "$(zcat "$A/$f" | md5sum)" = "$(zcat "$B/$f" | md5sum)" ] && { echo "gzip bytes only: $f"; continue; } ;; esac
  bad=$((bad+1)); echo "DIFFER $f"
done < <(comm -12 /tmp/cmp.a.$$ /tmp/cmp.b.$$) > /tmp/cmp.d.$$
# in this shell the counts of the loop
echo "common: $(comm -12 /tmp/cmp.a.$$ /tmp/cmp.b.$$ | wc -l), differ: $(grep -c '^DIFFER' /tmp/cmp.d.$$), gzip bytes only: $(grep -c '^gzip' /tmp/cmp.d.$$)"
head -60 /tmp/cmp.d.$$
rm -f /tmp/cmp.a.$$ /tmp/cmp.b.$$ /tmp/cmp.d.$$
