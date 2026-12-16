# A table set of the idea lane (sourced by idea.sh). vf5 = the five windows of the TK-1112 part B / TK-1114 part N proofs: one batch per window (`breakout tick` with P42_XBATCH) of the unfiltered entry
# config `a` (sets/vf5.base.txt = the first line of /data/tk1112/vf/wa/entries1.txt), the native columns of `breakout xcols` beside its superset table.
SET_WINDOWS="y08 m03 wa n1 fwd"
SET_BATCH='/data/tk1112/vf/{w}/b2/batch'      # {w} = the window; the batch directory holds xbatch.json, xmask.bin, super/
SET_BASE_LINE_FILE="$HERE/sets/vf5.base.txt"  # the first line = the unfiltered batch config `a`
SET_SPEC="$HERE/sets/spec_e.txt"              # the screening spec: spec E, 5 184 exit configs x 2 portfolio configs
SET_GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
