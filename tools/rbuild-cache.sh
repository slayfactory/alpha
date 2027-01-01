# TK-1057: srv build cache. A release binary is stored under a key made of the CONTENT of its build inputs, so the same code is
# never built twice (audit 21.12, lever 7: 30 builds, 219 slot-min, 2 identical binaries built twice). Not run by itself: clients
# (tools/p42/build-srv.sh build, tools/vps-check.sh binrel on srv) paste this text into the runner command file, after
# rbuild-install.sh. No single quotes: the text may land inside bash -c with single quotes.
#   rb_cache_key <tag...>          run in the source root; prints a 32-hex key, rc 1 when the toolchain cannot be read (no cache then).
#                                  Key = sha256 over: path + sha256 of every file of the build inputs (Cargo.toml, Cargo.lock,
#                                  rust-toolchain*, build.rs, .cargo, src, looks, bot: RB_CACHE_INPUTS; the mtime is NOT in the key, docs / kb /
#                                  tools commits do not change it), rustc -vV, the first line of cc --version, the RUSTFLAGS /
#                                  CARGO_PROFILE_* / CARGO_BUILD_* / CARGO_INCREMENTAL environment, and the tags (profile, bin, features, ALPHA_COMMIT).
#   rb_cache_path <key>            rc 0 + prints the path of the cached binary when entry and md5 file agree («cache hit <key>» goes to stderr);
#                                  rc 1 on a miss; a damaged entry (md5 differs) is dropped. A hit touches the md5 file (LRU order).
#   rb_cache_put <key> <file>      stores the binary and its md5 (binary first, md5 second: a half-written entry is a miss), then prunes.
#   rb_cache_prune                 keeps the newest RB_CACHE_MAX entries (default 40), deletes the oldest; drops stale half-written files.
# Directory: RB_CACHE_DIR, default ${RBUILD_DIR:-/opt/rbuild}/cache.
rb_cache_dir() { printf "%s" "${RB_CACHE_DIR:-${RBUILD_DIR:-/opt/rbuild}/cache}"; }
rb_cache_key() {
  local p rv cv k
  rv=$(rustc -vV 2>&1) || return 1
  cv=$( { ${CC:-cc} --version 2>/dev/null || true; } | head -1)
  k=$( {
    for p in ${RB_CACHE_INPUTS:-Cargo.toml Cargo.lock rust-toolchain.toml rust-toolchain build.rs .cargo src looks bot}; do
      [ -e "$p" ] && find "$p" -type f -print0
    done | LC_ALL=C sort -z | xargs -0 -r sha256sum
    echo "tags: $*"
    echo "rustc: $rv" | tr "\n" " "; echo
    echo "cc: $cv"
    env | LC_ALL=C grep -E "^(RUSTFLAGS|RUSTC_|CARGO_ENCODED_RUSTFLAGS|CARGO_INCREMENTAL|CARGO_BUILD_|CARGO_PROFILE_)" | LC_ALL=C sort
    true
  } | sha256sum | cut -c1-32 )
  [ "${#k}" -eq 32 ] || return 1   # the rc does not depend on pipefail or on an empty environment match
  printf "%s\n" "$k"
}
rb_cache_path() {
  local k="$1" c f m
  [ -n "$k" ] || return 1
  c=$(rb_cache_dir); f="$c/$k"
  [ -s "$f" ] && [ -s "$f.md5" ] || return 1
  m=$(md5sum < "$f" | cut -d" " -f1)
  if [ "$m" != "$(cut -d" " -f1 < "$f.md5")" ]; then echo "cache entry $k is damaged, dropped" >&2; rm -f "$f" "$f.md5"; return 1; fi
  touch "$f.md5"
  echo "cache hit $k" >&2
  printf "%s\n" "$f"
}
rb_cache_prune() {
  local c n f
  c=$(rb_cache_dir); n="${RB_CACHE_MAX:-40}"
  find "$c" -maxdepth 1 -type f -name "*.new*" -mmin +60 -delete 2>/dev/null
  # entries = the md5 files, newest first; everything after the first N goes (binary and md5)
  ls -t "$c"/*.md5 2>/dev/null | tail -n +$((n + 1)) | while read -r f; do rm -f "${f%.md5}" "$f"; done
  return 0
}
rb_cache_put() {
  local k="$1" s="$2" c f m
  [ -n "$k" ] && [ -s "$s" ] || return 1
  c=$(rb_cache_dir); f="$c/$k"
  mkdir -p "$c" || return 1
  m=$(md5sum < "$s" | cut -d" " -f1)
  if ! { cp "$s" "$f.new$$" && echo "$m" > "$f.md5.new$$"; }; then rm -f "$f.new$$" "$f.md5.new$$"; return 1; fi
  mv -f "$f.new$$" "$f" && mv -f "$f.md5.new$$" "$f.md5" || return 1
  echo "cache store $k ($m)" >&2
  rb_cache_prune
}
