#!/bin/sh
# Scenario: install identity derives from the binary stem, installs coexist
# in one list, and self install reports already_present on re-install.
# In-place reinstall is the same inode even when current_exe is realpath'd
# (/private/var) and --bin-dir is the /var symlink — a no-op, not
# "Text file busy". A different inode at the dest path is still copied.

set -eu
. "$(dirname "$0")/lib.sh"

mkdir -p "$SHOME/outside"
cp "$CARPENTER" "$SHOME/outside/carpenter"
outside="$SHOME/outside/carpenter"

# Fresh install from a copy outside the bin dir — dest does not exist yet.
env=$(must_ok install-fresh "$outside" self install --bin-dir "$SHOME/bin")
assert_has fresh-target '"already_present":false' "$env"

# Same dest path, different inode (the outside copy). Must copy.
env=$(must_ok reinstall-outside "$outside" self install --bin-dir "$SHOME/bin")
assert_has existing-target '"already_present":true' "$env"

# Installed binary: same inode as dest. Path strings differ on macOS.
installed="$SHOME/bin/carpenter"
env=$(must_ok reinstall-inplace "$installed" self install --bin-dir "$SHOME/bin")
assert_has inplace '"already_present":true' "$env"

v=$(tagged_bin validate) # tag carpenter-validate; already at its install dest
env=$(must_ok validate-inplace "$v" self install --bin-dir "$SHOME/bin")
assert_has validate-present '"already_present":true' "$env"

must_ok register "$v" self register

list=$(must_ok list "$v" self list --bin-dir "$SHOME/bin")
assert_has installed-binary '"tag":"carpenter"' "$list"
assert_has validate-tag '"tag":"carpenter-validate"' "$list"

echo "install-identity: ok"
