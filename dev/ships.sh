#!/bin/sh
# Only crates/ is in a release. Fails when the released program needs something
# from dev/.
set -eu
# On its own line, so a failure of cargo is not hidden.
needed=$(cargo tree --locked -p codling --edges normal,build --prefix none)
used=$(echo "$needed" | grep -F "($PWD/dev/" || true)
if [ -n "$used" ]; then
    echo "These would ship with Codling, but dev/ is only for working on it:" >&2
    echo "$used" >&2
    exit 1
fi
