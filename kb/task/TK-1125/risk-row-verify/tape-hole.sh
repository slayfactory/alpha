# TK-1125 verifier: the reader when the tape lacks a day, and when a book hour is gone. On the sandbox range (29 - 31 October). usage: tape-hole.sh
set -eu
P=/data/tk1125/risk-row-verify/nd; O=$P/2026-10-29_2026-10-31; R=$P/risk-row/2026-10-29_2026-10-31; TS=/data/p42-tk599/tick-store; X=/data/tk1125/risk-row-verify/hole
mkdir -p "$X"; runs() { for p in 0 500 250 750; do printf '%s ' "$1/p$p"; done; }
go() { # <out> <tape> <store>
  mkdir -p "$X/$1"; "$P/risk-row/alpha-look" risk-set --stage row --runs $(runs $O/sn) --walk $O/walk-news.tsv --life-runs $(runs $R/x) --life-walk $R/walk-life.tsv --days $O/list/days.tsv --ticks $O/list/ctx/*/ticks.tsv --tape "$2" --store "$3" --stored-only --from 2026-10-29 --to 2026-10-31 --threads 2 --out "$X/$1" > "$X/$1.log" 2>&1 && c=0 || c=$?
  echo "== $1: exit $c"; [ $c = 0 ] || { tail -2 "$X/$1.log"; return 0; }
  cat "$X/$1/row-gate.txt"; awk -F'\t' '$3=="all" && ($4=="LS" || $4=="LST"){print $2, $4, $5, "$, fall", $7, "minus", $10}' "$X/$1/row.tsv"; }
go whole $TS $R/warm-store
# the tape without 30 October
mkdir -p "$X/tape"; cut -f5 $R/walk-life.tsv $O/walk-news.tsv | sort -u | while read -r c; do [ -d "$TS/$c" ] || continue; mkdir -p "$X/tape/$c"; for d in 28 29 31; do [ ! -f "$TS/$c/$c-2026-10-$d.tk" ] || ln -sf "$TS/$c/$c-2026-10-$d.tk" "$X/tape/$c/"; done; done
go no-tape-of-30-october "$X/tape" $R/warm-store
# one book hour gone, then marked as absent at the vendor
cp -a $R/warm-store "$X/store"; f=$(awk -F'\t' 'NR==2{print $1}' $R/sends.tsv); h=$(ls "$X/store/$f"/*.bk | sed -n 1p); echo "hour $f ${h##*/}"
rm "$h"; go hour-gone $TS "$X/store"; : > "${h%.bk}.missing"; go hour-marked-missing $TS "$X/store"
