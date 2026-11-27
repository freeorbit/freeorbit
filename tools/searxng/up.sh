#!/bin/sh
# Starts the test search tool server, and warns instead of failing so pnpm dev still runs.
here=$(dirname "$0")
if ! command -v docker >/dev/null 2>&1; then
  echo "search: not started, Docker is not installed"
  exit 0
fi
echo "search: starting (the first start downloads the images)"
if out=$(docker compose -f "$here/compose.yml" up -d --quiet-pull 2>&1); then
  echo "search: tool server at http://127.0.0.1:3000/mcp"
else
  echo "$out" | tail -n 3
  echo "search: not started, is Docker running?"
fi
