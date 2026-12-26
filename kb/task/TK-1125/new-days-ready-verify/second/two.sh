set -u; cd /dev/shm/vq-ks; . ./get.sh; h=$(( $4 / 3600000 )); f=()
for k in 2 1 0; do x=$(( (h - k) * 3600 )); f+=("$(get $(date -u -d @$x +%F) $(date -u -d @$x +%H) "$1")"); done
./target/release/wb "$1" "$2" "$3" "$4" "${f[@]}" > out-$1-$4 2>&1; for x in "${f[@]}"; do [ "$x" = - ] || rm -f "$x"; done
