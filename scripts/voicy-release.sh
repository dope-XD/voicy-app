#!/usr/bin/env bash
# Ship the current commit to every installed Voicy:
#   bash scripts/voicy-release.sh            (waits for the build, ~30 min)
#   bash scripts/voicy-release.sh --no-wait  (just starts it)
#
# Copies this commit's files to the public dope-XD/voicy-app repo as one new
# commit (the private history stays here), then starts its "Voicy release"
# workflow. That builds Windows and Mac, publishes the release, and installed
# copies update themselves within a few hours (or at once from the tray's
# "Check for updates").
set -euo pipefail
cd "$(dirname "$0")/.."

PUBLIC=https://github.com/dope-XD/voicy-app.git
REPO=dope-XD/voicy-app

if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  echo "Commit your changes first: only committed files are released." >&2
  exit 1
fi

git fetch -q "$PUBLIC" voicy
parent=$(git rev-parse FETCH_HEAD)
tree=$(git rev-parse 'HEAD^{tree}')
if [ "$(git rev-parse "$parent^{tree}")" = "$tree" ]; then
  echo "voicy-app already has this code; releasing it again."
else
  msg="$(git log -1 --format=%s) ($(git rev-parse --short HEAD))"
  commit=$(GIT_AUTHOR_NAME=dope-XD GIT_AUTHOR_EMAIL=dope-XD@users.noreply.github.com \
    GIT_COMMITTER_NAME=dope-XD GIT_COMMITTER_EMAIL=dope-XD@users.noreply.github.com \
    git commit-tree "$tree" -p "$parent" -m "$msg")
  git push -q "$PUBLIC" "$commit:refs/heads/voicy"
  echo "Pushed $msg to voicy-app."
fi

# A just-added workflow takes GitHub a few seconds to register.
for try in 1 2 3 4 5 6; do
  gh workflow run voicy-release.yml --repo "$REPO" --ref voicy 2>/dev/null && break
  [ "$try" = 6 ] && { echo "Couldn't start the release workflow." >&2; exit 1; }
  sleep 10
done
sleep 5
run=$(gh run list --repo "$REPO" --workflow voicy-release.yml --limit 1 --json databaseId --jq '.[0].databaseId')
echo "https://github.com/$REPO/actions/runs/$run"

# Watch it. GitHub sometimes has no Apple Silicon Mac free and gives up on
# the Mac job ("not acquired"); re-running just that job usually gets one,
# and the release then publishes as normal.
[ "${1:-}" = "--no-wait" ] && exit 0
for attempt in 1 2 3 4; do
  until s=$(gh run view "$run" --repo "$REPO" --json status,conclusion --jq '.status+" "+.conclusion' 2>/dev/null) \
    && [ "${s%% *}" = completed ]; do sleep 60; done
  if [ "$s" = "completed success" ]; then
    echo "Released: $(curl -sSL "https://github.com/$REPO/releases/latest/download/latest.json" | grep -o '"version": *"[^"]*"')"
    exit 0
  fi
  if ! gh run view "$run" --repo "$REPO" | grep -q "not acquired"; then
    echo "The release build failed; see the link above." >&2
    exit 1
  fi
  echo "No Mac runner was free (attempt $attempt); retrying the Mac build."
  gh run rerun "$run" --repo "$REPO" --failed
  sleep 30
done
echo "Still no Mac runner after 4 tries; run: gh run rerun $run --repo $REPO --failed" >&2
exit 1
