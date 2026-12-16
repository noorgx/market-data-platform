"""Waits until raw.trades holds at least N rows (or 120 s). Usage: python scripts/wait_rows.py 20000"""

import sys
import time

from bq import query

want = int(sys.argv[1])
deadline = time.time() + 120
n = 0
while time.time() < deadline:
    n = int(query("SELECT COUNT(DISTINCT id) AS n FROM raw.trades")[0]["n"])
    if n >= want:
        break
    time.sleep(2)
print(f"raw.trades distinct ids: {n}")
sys.exit(0 if n >= want else 1)
