"""Runs the Dataform project locally against the BigQuery emulator: `dataform compile --json`, then
each action in dependency order. Tables are rebuilt, incremental tables MERGE on their uniqueKey,
assertions must return zero rows. On GCP, Dataform itself runs the same project (Terraform sets up
the repository and the workflow schedule). Usage: python scripts/transform.py [--loop 60]"""

import json
import subprocess
import sys
import time
from graphlib import TopologicalSorter
from pathlib import Path

from bq import call, query

ROOT = Path(__file__).resolve().parent.parent / "dataform"


def compile_graph() -> dict:
    out = subprocess.run("npx --yes @dataform/cli@3.2.1 compile --json", cwd=ROOT, shell=True, capture_output=True, text=True, check=True).stdout
    return json.loads(out[out.index("{") :])


def fq(t: dict) -> str:
    return f"`{t['database']}.{t['schema']}.{t['name']}`"


def table_info(t: dict) -> dict | None:
    """tables.get: None when the table does not exist yet (works on BigQuery and the emulator)."""
    try:
        return call(f"/datasets/{t['schema']}/tables/{t['name']}", method="GET")
    except RuntimeError as e:
        if "404" in str(e) or "not found" in str(e).lower():
            return None
        raise


def run_table(a: dict) -> None:
    target = fq(a["target"])
    info = table_info(a["target"]) if a.get("enumType") == "INCREMENTAL" else None
    if info:
        key = a["uniqueKey"]
        on = " AND ".join(f"T.{k} = S.{k}" for k in key)
        cols = [f["name"] for f in info["schema"]["fields"]]
        sets = ", ".join(f"{c} = S.{c}" for c in cols if c not in key)
        # The new slice lands in a staging table first (the emulator's MERGE takes only a table as source).
        stage = f"`{a['target']['database']}.{a['target']['schema']}._stage_{a['target']['name']}`"
        query(f"DROP TABLE IF EXISTS {stage}")
        query(f"CREATE TABLE {stage} AS {a['incrementalQuery']}")
        query(f"MERGE {target} T USING {stage} S ON {on} WHEN MATCHED THEN UPDATE SET {sets} WHEN NOT MATCHED THEN INSERT ({', '.join(cols)}) VALUES ({', '.join('S.' + c for c in cols)})")
        query(f"DROP TABLE IF EXISTS {stage}")
    else:
        # The emulator has no CREATE OR REPLACE TABLE: drop, then create.
        query(f"DROP TABLE IF EXISTS {target}")
        query(f"CREATE TABLE {target} AS {a['query']}")


def run_once() -> dict:
    g = compile_graph()
    actions = {fq(t["target"]): t for t in g["tables"]}
    order = TopologicalSorter({k: [fq(d) for d in v.get("dependencyTargets", []) if fq(d) in actions] for k, v in actions.items()}).static_order()
    timings = {}
    for name in order:
        started = time.perf_counter()
        run_table(actions[name])
        timings[actions[name]["target"]["name"]] = round(time.perf_counter() - started, 2)
    failed = []
    for a in g["assertions"]:
        rows = query(a["query"])
        if rows:
            failed.append(f"{a['target']['name']}: {len(rows)} rows")
    return {"tables": timings, "assertions": len(g["assertions"]), "failed_assertions": failed}


if __name__ == "__main__":
    every = int(sys.argv[sys.argv.index("--loop") + 1]) if "--loop" in sys.argv else 0
    while True:
        print(json.dumps(run_once()), flush=True)
        if not every:
            break
        time.sleep(every)
