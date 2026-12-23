# TK-1057: the build of `alpha-look` (the study readers, looks/) on a build machine. Not run by itself: tools/p42/build-srv.sh pastes this text into the command it sends
# (srv runner, Sofia). No single quotes: on Sofia the text lands inside bash -c with single quotes.
#   rb_look_build <src-dir> <target-dir> <jobs>   cwd = the unpacked build inputs of this request; the CALLER holds the lock that guards <src-dir> and <target-dir>.
# <src-dir> is fixed and synced by content (rsync -rc --delete, no -t): an equal file keeps its mtime, a changed one gets the time of the sync, so cargo keeps the compiled
# alpha library when src/ is equal and rebuilds it when a byte differs. <target-dir> serves this source directory ONLY: in a shared target the mtime test would compare
# these files with the build of another tree and could keep the alpha of that tree in the binary. Above RB_LOOK_MAX_MB (2800) the target is dropped first.
rb_look_build() {
  local d="$1" t="$2" j="$3" mb=0
  [ -d "$t" ] && mb=$(du -sm "$t" | cut -f1)
  if [ "$mb" -gt "${RB_LOOK_MAX_MB:-2800}" ]; then echo "rbuild-look: $t is $mb MB, dropped"; rm -rf "$t"; fi
  mkdir -p "$d" && rsync -rc --delete ./ "$d/" || return 1
  ( cd "$d" && cargo build --release --bin alpha-look --target-dir "$t" -j "$j" )
}
