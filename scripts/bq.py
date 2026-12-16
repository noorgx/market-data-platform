"""Tiny BigQuery REST helper (stdlib only) for local scripts: emulator or real BigQuery with a token."""

import json
import os
import urllib.error
import urllib.request

PROJECT = os.environ.get("PROJECT_ID", "local-project")
HOST = os.environ.get("BIGQUERY_EMULATOR_HOST", "localhost:9050")
BASE = f"http://{HOST}/bigquery/v2/projects/{PROJECT}"


def call(path: str, body: dict | None = None, method: str = "POST") -> dict:
    req = urllib.request.Request(BASE + path, data=json.dumps(body).encode() if body is not None else None, method=method, headers={"content-type": "application/json"})
    try:
        with urllib.request.urlopen(req, timeout=120) as r:
            return json.loads(r.read() or b"{}")
    except urllib.error.HTTPError as e:
        raise RuntimeError(f"{method} {path}: {e.code} {e.read().decode()[:500]}") from None


def query(sql: str) -> list[dict]:
    out = call("/queries", {"query": sql, "useLegacySql": False, "timeoutMs": 120000})
    names = [f["name"] for f in out.get("schema", {}).get("fields", [])]
    return [dict(zip(names, [c["v"] for c in r["f"]], strict=True)) for r in out.get("rows", [])]


def ensure_dataset(name: str) -> None:
    try:
        call("/datasets", {"datasetReference": {"projectId": PROJECT, "datasetId": name}})
    except RuntimeError as e:
        if "409" not in str(e) and "already" not in str(e).lower():
            raise
