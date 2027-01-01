#!/bin/bash
# Glue: TK-1125 H-632: the build inputs and the run scripts of this tree to /tmp/tk1125-so/src on srv. usage: push.sh
set -euo pipefail
cd "$(dirname "$0")/../../../.."
. tools/_ssh.sh
git ls-files -z --cached --others --exclude-standard -- Cargo.toml Cargo.lock rust-toolchain.toml rust-toolchain build.rs .cargo src looks bot tools/p42/tk1125/second-order |
  tar --force-local --null -T - -czf - |
  ssh "${SSH_ID[@]}" root@5.231.25.224 'mkdir -p /tmp/tk1125-so/src && tar -xzf - -C /tmp/tk1125-so/src'
