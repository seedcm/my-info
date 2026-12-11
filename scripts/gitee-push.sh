#!/usr/bin/env bash
set -euo pipefail

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
OWNER=${GITEE_OWNER:-seedcm}
REPO=${GITEE_REPO:-my-info}
TOKEN=${GITEE_TOKEN:-}
PRIVATE=${GITEE_PRIVATE:-false}
API="https://gitee.com/api/v5"
URL="https://gitee.com/$OWNER/$REPO"
SSH_USER="git"
SSH_HOST="gitee.com"
SSH_REMOTE="$SSH_USER@$SSH_HOST:$OWNER/$REPO.git"

die() {
    echo "error: $*" >&2
    exit 1
}

case "$OWNER" in
    ""|*[!A-Za-z0-9._-]*) die "invalid GITEE_OWNER" ;;
esac
case "$REPO" in
    ""|*[!A-Za-z0-9._-]*) die "invalid GITEE_REPO" ;;
esac
case "$PRIVATE" in
    true|false) ;;
    *) die "GITEE_PRIVATE must be true or false" ;;
esac
if [ -n "$TOKEN" ]; then
    case "$TOKEN" in
        *[!A-Za-z0-9_-]*) die "GITEE_TOKEN contains unexpected characters" ;;
    esac
fi

command -v git >/dev/null 2>&1 || die "git is required"
command -v curl >/dev/null 2>&1 || die "curl is required"

cd "$ROOT"

if ! git remote get-url gitee >/dev/null 2>&1; then
    git remote add gitee "$SSH_REMOTE"
fi

if [ -z "$TOKEN" ]; then
    if git ls-remote gitee >/dev/null 2>&1; then
        echo "Pushing to existing Gitee repository ..."
        git push gitee HEAD:main
        echo "Pushed: $URL"
        exit 0
    fi
    cat >&2 <<EOF
error: GITEE_TOKEN is not set and the repository does not exist or is not reachable.

Option A (recommended, no token sharing):
  1. Open https://gitee.com/projects/new and create an empty public repository named "$REPO".
     Do not initialise it with a README or license.
  2. Run this script again, or simply:
       git push gitee main

Option B (personal access token):
  1. Create a Gitee token with repository/projects permission.
  2. Run:
       GITEE_TOKEN=... scripts/gitee-push.sh

Repository URL after creation: $URL
EOF
    exit 1
fi

umask 077
CFG="$(mktemp)"
cleanup() {
    rm -f "$CFG"
}
trap cleanup EXIT
cat > "$CFG" <<EOF
silent
show-error
fail
data-urlencode = "access_token=$TOKEN"
EOF

echo "Checking Gitee repository ..."
if ! curl -K "$CFG" -G "$API/repos/$OWNER/$REPO" >/dev/null 2>&1; then
    echo "Creating Gitee repository ..."
    if ! curl -K "$CFG" -X POST "$API/user/repos" \
        --data-urlencode "name=$REPO" \
        --data-urlencode "private=$PRIVATE" \
        --data-urlencode "description=Cross-platform system and hardware inventory" >/dev/null; then
        die "Gitee refused to create the repository; check that the token has repository permission"
    fi
fi

echo "Pushing ..."
git push gitee HEAD:main
echo "Pushed: $URL"
