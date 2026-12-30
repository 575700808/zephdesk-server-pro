#!/bin/bash
# 同步 server-pro monorepo 的 api/ 和 admin/ 到发布视图仓库
# 用法: bash scripts/sync-publish.sh
set -e
cd "$(dirname "$0")/.."

echo "== subtree split =="
git subtree split -P api -b api-split -q 2>/dev/null || git subtree split -P api -b api-split
git subtree split -P admin -b admin-split -q 2>/dev/null || git subtree split -P admin -b admin-split

echo "== push to publish repos =="
git push --force ssh://git@github.com/575700808/zephdesk-api.git api-split:main
git push --force ssh://git@github.com/575700808/zephdesk-console.git admin-split:main

echo "== cleanup branches =="
git branch -D api-split admin-split

echo "== done =="
git log --oneline -1
