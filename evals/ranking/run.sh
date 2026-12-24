#!/bin/sh
# Scores the ranking on fixed versions of real repos, so that only changes to
# Codling can change the result. Clones them into the directory given.
set -eu
here=$(dirname "$0")
repos=$1

while read -r url commit; do
  repo="$repos/$(basename "$url")"
  if [ ! -d "$repo" ]; then
    git clone -q "$url" "$repo.new"
    mv "$repo.new" "$repo"
  fi
  git -C "$repo" checkout -q "$commit"
done < "$here/repos.txt"

names=$(sed 's/ .*//; s/.*\///' "$here/repos.txt")
cargo run -q --release -p codling-eval -- $(for name in $names; do echo "$repos/$name"; done)
