# 0002. Validator pulls in batches; idempotent from the feed to the marts

Date: 2026-12-16. Status: accepted.

## Decision
- **Pull instead of push.** Push delivers one message per HTTP request, which means one insertAll per trade. Pull takes up to 500 messages, validates them, and makes one insertAll per table.
- **Ack after the insert.** A failed insert nacks the batch. Pub/Sub redelivers, and after 5 attempts the dead-letter topic keeps the message (alert on any dead letter).
- **Duplicates are removed three times:**
  1. an in-memory set of the last 200,000 ids drops repeats before they cost an insert
  2. BigQuery `insertId` is the trade id (best effort)
  3. `stg_trades` keeps the first ingest per id, which is the guarantee
- **Ordering key `venue:symbol`** keeps each market in order, so the price-jump rule compares a trade with that venue's previous one.

## Consequences
- Validation state is per instance. With ordering keys a market goes to one subscriber at a time; scaling out splits markets, not one market's sequence.
