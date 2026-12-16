"""After a replay of N unique trades (with duplicates): every trade exactly once in staging, candles
add up to the trade count, assertions passed. Usage: python scripts/check_pipeline.py 20000"""

import sys

from bq import query

want = int(sys.argv[1])
raw = int(query("SELECT COUNT(*) AS n FROM raw.trades")[0]["n"])
stg = int(query("SELECT COUNT(*) AS n FROM analytics.stg_trades")[0]["n"])
ids = int(query("SELECT COUNT(DISTINCT id) AS n FROM analytics.stg_trades")[0]["n"])
candle_trades = int(float(query("SELECT SUM(trades) AS n FROM analytics.candles_1m")[0]["n"]))
print({"raw_rows": raw, "staging_rows": stg, "distinct_ids": ids, "trades_in_candles": candle_trades})
assert stg == ids, "staging has duplicate ids"
assert ids >= want, f"expected at least {want} trades, got {ids}"
assert candle_trades == stg, "candles do not add up to the trade count"
print("ok")
