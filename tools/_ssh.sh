# Common ssh/scp/rsync parameters from the owner's PC (Cyrillic in HOME: `-i` and `UserKnownHostsFile` are mandatory, AGENTS.md «Machines»).
# Include with: . "$(dirname "${BASH_SOURCE[0]}")/_ssh.sh" (from tools/p42 — `/../_ssh.sh`); the script adds its own parameters after:
#   KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
SSH_ID=(-i /c/Users/Георгий/.ssh/id_rsa -o UserKnownHostsFile=/c/Users/Георгий/.ssh/known_hosts)
