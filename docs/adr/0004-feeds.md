# 0004. Feeds: Coinbase and Kraken trades, ECB reference rates

Date: 2026-12-16. Status: accepted.

## Decision
- **Coinbase Exchange `matches` and Kraken v2 `trade`** for BTC, ETH and SOL against USD. Both are public with no key, and two venues allow a cross-venue check.
- **Not Binance:** it blocks US and many cloud IPs (HTTP 451).
- **ECB daily euro reference rates** (29 currencies, working days around 16:00 CET), loaded by a Cloud Run job, convert prices to EUR.
- **Recorded fixtures** (60 s of both venues plus one ECB file) drive the parser tests, the Dataform run and the replay load test, so nothing in CI depends on live markets.
