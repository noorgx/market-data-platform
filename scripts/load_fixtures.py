"""Loads the recorded trades into raw.trades (as the validator would) plus the ECB fixture into
raw.fx_rates, so the Dataform models can be run and checked without live feeds.
Usage: python scripts/load_fixtures.py [--shift-to-now]"""

import json
import re
import sys
from datetime import UTC, datetime, timedelta
from pathlib import Path

from bq import call

ROOT = Path(__file__).resolve().parent.parent / "fixtures"


def trades():
    out = []
    for f in ("coinbase.jsonl", "kraken.jsonl"):
        for line in (ROOT / f).read_text().splitlines():
            m = json.loads(line)
            raw, venue = m["raw"], m["venue"]
            rows = []
            if venue == "coinbase" and raw.get("type") in ("match", "last_match"):
                rows = [(raw["product_id"], raw["trade_id"], raw["price"], raw["size"], raw["side"], raw["time"])]
            elif venue == "kraken" and raw.get("channel") == "trade" and raw.get("type") in ("update", "snapshot"):
                rows = [(t["symbol"].replace("/", "-"), t["trade_id"], t["price"], t["qty"], t["side"], t["timestamp"]) for t in raw["data"]]
            for sym, tid, price, size, side, at in rows:
                out.append({"id": f"{venue}:{sym}:{tid}", "venue": venue, "symbol": sym, "trade_id": str(tid), "price": float(price), "size": float(size), "side": side, "traded_at": at, "received_ms": m["received_ms"]})
    return out


def main():
    rows = trades()
    shift = timedelta(0)
    if "--shift-to-now" in sys.argv:
        newest = max(datetime.fromisoformat(r["traded_at"].replace("Z", "+00:00")) for r in rows)
        shift = datetime.now(UTC) - newest
    payload = []
    for r in rows:
        at = datetime.fromisoformat(r.pop("traded_at").replace("Z", "+00:00")) + shift
        rec = datetime.fromtimestamp(r.pop("received_ms") / 1000, UTC) + shift
        payload.append({"insertId": r["id"], "json": {**r, "traded_at": at.isoformat(), "received_at": rec.isoformat(), "ingested_at": (rec + timedelta(milliseconds=180)).isoformat(), "flags": []}})
    for i in range(0, len(payload), 500):
        call("/datasets/raw/tables/trades/insertAll", {"rows": payload[i : i + 500]})
    xml = (ROOT / "eurofxref-daily.xml").read_text()
    date = re.search(r"time=['\"](\d{4}-\d{2}-\d{2})", xml).group(1)
    fx = [{"insertId": f"{date}:{c}", "json": {"rate_date": date, "base": "EUR", "currency": c, "rate": float(r), "source": "ECB"}} for c, r in re.findall(r"currency=['\"]([A-Z]{3})['\"]\s+rate=['\"]([0-9.]+)", xml)]
    call("/datasets/raw/tables/fx_rates/insertAll", {"rows": fx})
    print(f"{len(payload)} trades, {len(fx)} fx rates loaded")


if __name__ == "__main__":
    main()
