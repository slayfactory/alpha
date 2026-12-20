#!/usr/bin/env bash
# TK-1125 retune spec v3 (G4, G8): the calendar-month table of the live control `ctrl-live-onepos` for EACH of the 8 parts (2 bases x 4 phases)
# instead of the one shown part r0-ph0: re-run `alpha-wick equity --fills-part <label>` on the stored B / A / C slices, then `alpha-wick calmonth`.
# Glue only (the computing code is `alpha-wick`, Rust). Run under the engine lock as an own systemd unit on srv.
#   BW=<alpha-wick with calmonth> bash calparts.sh
set -u
BW=${BW:-/data/tk1125/month-c/bin/alpha-wick.v3}; O=${O:-/data/tk1125/retune-v3/cal}
CELLS=/data/tk1125/month-c/cells2.tsv
RUNS_B=/data/tk1125/equity/runs-onepos-B.tsv; RUNS_A=/data/tk1125/equity/runs-onepos-A.tsv; RUNS_C=/data/tk1125/month-c/run/runs.tsv
mkdir -p $O
for ph in 0 250 500 750; do for label in r0-ph$ph W10s10-ph$ph; do
  for s in B A C; do
    eval R=\$RUNS_$s
    grep -P "^$label\t" $R > $O/runs-$s-$label.tsv
    $BW equity --runs $O/runs-$s-$label.tsv --cells ctrl-live-onepos --out $O/$s-$label --cells-file $CELLS --fills-part $label > $O/eq-$s-$label.json 2> $O/eq-$s-$label.err || echo "equity $s $label rc=$?"
  done
  $BW calmonth --group B=$O/B-$label --group A=$O/A-$label --group C=$O/C-$label --out $O/cal-$label > $O/cal-$label.json 2> $O/cal-$label.err || echo "calmonth $label rc=$?"
done; done
