#!/bin/sh
# End to end on the emulators: fresh state, replay N recorded trades with 10% duplicates through
# feed-ingest -> Pub/Sub -> validator -> BigQuery, then Dataform models and assertions, then checks.
# Usage: sh scripts/e2e_local.sh [N] [RATE]
set -eu
# Git Bash on Windows rewrites /app/... in arguments; keep paths as written.
export MSYS_NO_PATHCONV=1
N=${1:-20000}
RATE=${2:-2000}
cd "$(dirname "$0")/.."
docker compose up -d --force-recreate pubsub bigquery
sleep 5
docker compose run --rm bootstrap
docker compose up -d --force-recreate validator
sleep 3
start=$(date +%s)
docker compose run --rm -e REPLAY_FILE=/app/fixtures/coinbase.jsonl -e REPLAY_RATE="$RATE" -e REPLAY_TOTAL="$N" -e DUP_RATE=0.1 -e REPLAY_EXIT=1 feed-ingest
echo "published in $(( $(date +%s) - start ))s"
cd scripts
python wait_rows.py "$N"
echo "landed in BigQuery $(( $(date +%s) - start ))s after the first publish"
python transform.py
python check_pipeline.py "$N"
curl -s localhost:8083/metrics | grep -E '^validator_(trades|duplicates)_total|^validator_batch_seconds_(count|sum)'
