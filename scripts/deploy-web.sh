#!/bin/sh
# Builds, checks and deploys turmite.com. Then reports new and changed pages to the search engines.
# Usage: scripts/deploy-web.sh [--no-index]
# `acct NAME CMD` runs CMD with the credentials of NAME. It exists on the maintainer's computer only.
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# The sitemap takes its dates from git, so each change must have a commit.
if [ -n "$(git -C "$ROOT" status --porcelain -- site openapi.yaml deploy/install.sh)" ]; then
  echo "Commit the changes in site/, openapi.yaml and deploy/install.sh first." >&2
  exit 1
fi

curl -fsS --max-time 20 https://turmite.com/sitemap.xml -o "$TMP/before.xml"

cd "$ROOT/site"
pnpm install --frozen-lockfile
pnpm check
pnpm build
pnpm seo
pnpm check:docs
acct cloudflare npx --yes wrangler@4.177.0 deploy

if [ "${1:-}" != "--no-index" ]; then
  acct rapid-indexer node "$ROOT/scripts/notify-indexers.mjs" "$TMP/before.xml" dist/sitemap.xml
fi
