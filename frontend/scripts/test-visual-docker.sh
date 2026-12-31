#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/../.." && pwd)"
user_id="$(id -u)"
group_id="$(id -g)"

docker run --rm --platform linux/amd64 --ipc=host \
  --user "$user_id:$group_id" \
  --env HOME=/tmp \
  --mount "type=bind,source=$repo_root,target=/workspace" \
  --tmpfs "/workspace/frontend/node_modules:exec,uid=$user_id,gid=$group_id,mode=0755" \
  --workdir /workspace/frontend \
  mcr.microsoft.com/playwright:v1.66.1-noble \
  sh -c 'npm ci && npm run test:visual -- "$@"' sh "$@"
