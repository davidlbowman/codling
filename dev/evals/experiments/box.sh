#!/bin/bash
# Runs a command that can only write in DIRECTORY, and cannot see the projects,
# keys and services of whoever runs it. The directory is always /srv/app in there,
# so nothing gives away where it is from, and builds stay valid in a copy.
#
#   box.sh DIRECTORY COMMAND...
#   CHECKS=DIRECTORY box.sh ...    also shows this as /srv/checks
set -euo pipefail
directory=$(realpath "$1")
shift
hide=()
for path in "$HOME"/{c0de,.ssh,.aws,.config,.docker,.kube,.gnupg,.cache,.claude/projects} /mnt; do
    [ -d "$path" ] && hide+=(--tmpfs "$path")
done
for socket in /var/run/docker.sock /run/docker.sock; do
    [ -e "$socket" ] && hide+=(--ro-bind /dev/null "$(realpath "$socket")")
done
exec bwrap --die-with-parent --unshare-pid --ro-bind / / --dev /dev --proc /proc \
    --tmpfs /tmp --bind "$HOME/.claude" "$HOME/.claude" --bind "$HOME/.claude.json" "$HOME/.claude.json" \
    --bind "$HOME/.cargo" "$HOME/.cargo" "${hide[@]}" \
    --tmpfs /srv --bind "$directory" /srv/app ${CHECKS:+--ro-bind "$CHECKS" /srv/checks} \
    --chdir /srv/app "$@"
