"""Creates the local datasets and raw tables in the BigQuery emulator; safe to run again (the
emulator ignores IF NOT EXISTS, so existing tables are skipped by name). Topics and subscriptions
are created by the services on start. Usage: python scripts/bootstrap.py"""

import re
from pathlib import Path

from bq import call, ensure_dataset, query

for ds in ("raw", "analytics", "assertions"):
    ensure_dataset(ds)
ddl = Path(__file__).resolve().parent.parent.joinpath("sql/raw_tables.sql").read_text()
created = 0
for s in ddl.split(";"):
    body = "\n".join(line for line in s.splitlines() if not line.strip().startswith("--")).strip()
    if not body:
        continue
    ds, table = re.search(r"EXISTS\s+(\w+)\.(\w+)", body).groups()
    try:
        call(f"/datasets/{ds}/tables/{table}", method="GET")
        continue
    except RuntimeError:
        pass
    query(body)
    created += 1
print(f"datasets raw, analytics, assertions ready; {created} raw tables created")
