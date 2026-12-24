#!/bin/bash
# Runs any codling command on a fresh copy of a repo, and keeps what happened.
#
#   dev/evals/lab/run.sh REPO COMMAND...
#   TEST="cargo test" CHECK="cargo clippy -- -D warnings" dev/evals/lab/run.sh ~/code/app steer
#
# The original repo is only read. These can be set:
#   SETUP  runs first, to install what the repo needs
#   TEST   the tests, which have to pass before and after
#   CHECK  should fail when old code comes back. Tried on some changed files
set -euo pipefail

files_to_try=5
# These reach containers, clusters and accounts outside the copy.
blocked="docker docker-compose podman kubectl helm kind tilt gh ssh scp wrangler aws gcloud"

repo=$(realpath "$1")
shift
codling=$(realpath "${CODLING:-target/telemetry/release/codling}")
name=$(basename "$repo")
run=${CODLING_LAB:-$HOME/.cache/codling-lab}/$(date +%Y%m%d-%H%M%S)-$name-$1-$$
copy=$run/$name
mkdir -p "$run/blocked"
for program in $blocked; do
    printf '#!/bin/sh\necho "%s is blocked in the lab" >&2\nexit 1\n' "$program" >"$run/blocked/$program"
    chmod +x "$run/blocked/$program"
done
export PATH="$run/blocked:$PATH"
unset DOCKER_HOST KUBECONFIG GH_TOKEN GITHUB_TOKEN SSH_AUTH_SOCK

git clone --quiet --no-hardlinks "$repo" "$copy"
cd "$copy"
git remote remove origin
echo "$run"
if [ -n "${SETUP:-}" ]; then
    sh -c "$SETUP" >"$run/setup.txt" 2>&1
fi
if [ -n "${TEST:-}" ]; then
    settings=$(sed '/^test = /d' codling.toml 2>/dev/null || true)
    printf 'test = "%s"\n%s' "$TEST" "${settings:+$settings$'\n'}" >codling.toml
fi
git add --all
git -c user.name=lab -c user.email=lab@localhost commit --quiet --no-verify --allow-empty -m "Set up the lab"

status=0
timeout "${LAB_TIMEOUT:-2400}" "$codling" "$@" >"$run/output.txt" 2>&1 || status=$?
git add --all --intent-to-add
git diff HEAD >"$run/changes.diff"
echo "exit $status, $(git diff HEAD --shortstat)" | tee "$run/result.txt"

# An agent can say that its check works. This finds out.
if [ -n "${CHECK:-}" ] && [ -s "$run/changes.diff" ]; then
    if ! sh -c "$CHECK" >"$run/check.txt" 2>&1; then
        echo "the check fails on the new code, so it cannot be tried on old code"
        exit
    fi
    echo "the check passes on the new code"
    git diff HEAD --name-only --diff-filter=M |
        grep -E '\.(rs|rt|ts|tsx|js|py|cs|go)$' | grep -vE '(^|/)tests?/|\.test\.' | head -n "$files_to_try" |
        while read -r file; do
            cp "$file" "$run/kept"
            git show "HEAD:$file" >"$file"
            sh -c "$CHECK" >"$run/check.txt" 2>&1 && echo "MISSED old $file" || echo "caught old $file"
            cp "$run/kept" "$file"
        done
fi | tee -a "$run/result.txt"
