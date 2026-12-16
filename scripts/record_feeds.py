"""Records raw public trade messages from Coinbase and Kraken for N seconds into fixtures/*.jsonl.
These recordings drive the tests and the replay load test. Usage: uv run --with websockets python scripts/record_feeds.py 60"""

import asyncio
import json
import sys
import time

import websockets

SECONDS = int(sys.argv[1]) if len(sys.argv) > 1 else 60


async def coinbase(out):
    async with websockets.connect("wss://ws-feed.exchange.coinbase.com", max_size=2**22) as ws:
        await ws.send(json.dumps({"type": "subscribe", "product_ids": ["BTC-USD", "ETH-USD", "SOL-USD"], "channels": ["matches"]}))
        end = time.time() + SECONDS
        while time.time() < end:
            msg = await asyncio.wait_for(ws.recv(), timeout=30)
            out.write(json.dumps({"venue": "coinbase", "received_ms": int(time.time() * 1000), "raw": json.loads(msg)}) + "\n")


async def kraken(out):
    async with websockets.connect("wss://ws.kraken.com/v2", max_size=2**22) as ws:
        await ws.send(json.dumps({"method": "subscribe", "params": {"channel": "trade", "symbol": ["BTC/USD", "ETH/USD", "SOL/USD"]}}))
        end = time.time() + SECONDS
        while time.time() < end:
            msg = await asyncio.wait_for(ws.recv(), timeout=30)
            out.write(json.dumps({"venue": "kraken", "received_ms": int(time.time() * 1000), "raw": json.loads(msg)}) + "\n")


async def main():
    with open("fixtures/coinbase.jsonl", "w") as c, open("fixtures/kraken.jsonl", "w") as k:
        await asyncio.gather(coinbase(c), kraken(k))


asyncio.run(main())
