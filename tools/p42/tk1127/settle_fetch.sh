#!/usr/bin/env bash
# TK-1127 / H-578: glue for `alpha-look settle` - fetches what the reader's *.want files name. Public data only.
#   settle_fetch.sh files   <files.tsv> <dir>    zip path <TAB> csv name -> <dir>/<name>
#   settle_fetch.sh funding <funding.tsv> <dir>  symbol <TAB> from_ms <TAB> to_ms -> <dir>/<symbol>-funding.json
#   settle_fetch.sh volume  <volume.want> <dir>  klines zip -> <dir>/<name>, cut to (open_time, quote_volume) before the disk
#   settle_fetch.sh exists  <exists.want> <out>  zip path <TAB> HTTP code of a HEAD <TAB> bytes
# `funzip` unpacks the one file of a zip from the pipe: no zip is written to disk.
set -euo pipefail
base=https://data.binance.vision
mode=$1 want=$2 out=$3
export base out
case $mode in
  files)
    mkdir -p "$out"
    xargs -P 8 -n 2 bash -c 'set -o pipefail; curl -sfS --retry 3 "$base/$0" | funzip > "${out:?}/${1:?}"' < "$want" ;;
  volume)
    mkdir -p "$out"
    # a day with no file is a contract that was gone
    xargs -P 8 -n 2 bash -c 'set -o pipefail; t=$(curl -sf --retry 3 "$base/$0" | funzip | cut -d, -f1,8) && printf "%s\n" "$t" > "${out:?}/${1:?}" || true' < "$want" ;;
  exists)
    xargs -P 8 -n 1 sh -c 'printf "%s\t%s\n" "$0" "$(curl -sI --retry 3 "$base/$0" | tr -d "\r" | awk "/^HTTP/{c=\$2} tolower(\$1)==\"content-length:\"{n=\$2} END{printf \"%s\\t%d\", c, n}")"' < "$want" > "$out" ;;
  funding)
    mkdir -p "$out"
    while IFS=$'\t' read -r sym from to; do
      curl -sfS --retry 3 -o "$out/$sym-funding.json" "https://fapi.binance.com/fapi/v1/fundingRate?symbol=$sym&startTime=$from&endTime=$to&limit=1000"
    done < "$want" ;;
  *) echo "mode?" >&2; exit 2 ;;
esac
