import { useCallback, useEffect, useState } from "react";
import { LineChart } from "@/components/LineChart";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { api, num, type Row, ts } from "@/lib/api";

const SYMBOLS = ["BTC-USD", "ETH-USD", "SOL-USD"];
const VENUE_COLOR: Record<string, string> = { coinbase: "var(--series-1)", kraken: "var(--series-2)" };
const usd = (v: number) => v.toLocaleString("en-US", { style: "currency", currency: "USD", maximumFractionDigits: v < 1000 ? 2 : 0 });

export default function App() {
  const [symbol, setSymbol] = useState("BTC-USD");
  const [latest, setLatest] = useState<Row[]>([]);
  const [candles, setCandles] = useState<Row[]>([]);
  const [spread, setSpread] = useState<Row[]>([]);
  const [quality, setQuality] = useState<Row[]>([]);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      const [l, c, s, q] = await Promise.all([api.latest(), api.candles(symbol), api.spread(), api.quality()]);
      setLatest(l); setCandles(c); setSpread(s); setQuality(q); setError(null);
    } catch (e) {
      setError((e as Error).message.slice(0, 200));
    }
  }, [symbol]);

  useEffect(() => {
    load();
    const t = setInterval(load, 10_000);
    return () => clearInterval(t);
  }, [load]);

  const venues = [...new Set(candles.map((c) => String(c.venue)))].sort();
  const priceSeries = venues.map((v) => ({
    name: v,
    color: VENUE_COLOR[v] ?? "var(--series-1)",
    points: candles.filter((c) => c.venue === v).map((c) => ({ t: ts(c.minute), v: num(c.close) })),
  }));
  const spreadSeries = [{ name: "Coinbase minus Kraken", color: "var(--series-1)", points: spread.filter((s) => s.symbol === symbol).map((s) => ({ t: ts(s.minute), v: num(s.spread_bps) })) }];

  return (
    <div className="min-h-screen bg-muted/30">
      <header className="border-b bg-background">
        <div className="mx-auto flex max-w-7xl items-center justify-between px-6 py-3">
          <div>
            <p className="text-sm font-semibold">Market data platform</p>
            <p className="text-xs text-muted-foreground">Coinbase and Kraken trades, validated in Rust, modeled in BigQuery with Dataform. Refreshes every 10 s.</p>
          </div>
          <Tabs value={symbol} onValueChange={(v) => setSymbol(String(v))}>
            <TabsList>
              {SYMBOLS.map((s) => <TabsTrigger key={s} value={s}>{s}</TabsTrigger>)}
            </TabsList>
          </Tabs>
        </div>
      </header>
      <main className="mx-auto flex max-w-7xl flex-col gap-6 px-6 py-6">
        {error && <p className="rounded-md border border-red-300 bg-red-50 p-3 text-sm text-red-800">{error}</p>}
        <div className="grid gap-4 sm:grid-cols-3">
          {SYMBOLS.map((s) => {
            const rows = latest.filter((r) => r.symbol === s);
            return (
              <Card key={s} size="sm" className={s === symbol ? "border-primary" : ""}>
                <CardHeader>
                  <CardDescription>{s}, last minute close</CardDescription>
                  <CardTitle className="text-2xl tabular-nums">{rows[0] ? usd(num(rows[0].close)) : "-"}</CardTitle>
                </CardHeader>
                <CardContent className="flex gap-4 text-xs text-muted-foreground">
                  {rows.map((r) => <span key={String(r.venue)}>{r.venue}: <span className="tabular-nums text-foreground">{usd(num(r.close))}</span></span>)}
                </CardContent>
              </Card>
            );
          })}
        </div>
        <Card>
          <CardHeader>
            <CardTitle className="text-sm">{symbol}: one-minute close by venue, last hour</CardTitle>
          </CardHeader>
          <CardContent><LineChart series={priceSeries} format={usd} label={`${symbol} close price by venue`} /></CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle className="text-sm">{symbol}: cross-venue gap (basis points)</CardTitle>
            <CardDescription>Same minute close, Coinbase minus Kraken. Above zero: Coinbase is higher.</CardDescription>
          </CardHeader>
          <CardContent><LineChart series={spreadSeries} format={(v) => `${v.toFixed(1)} bps`} zero label={`${symbol} spread in basis points`} /></CardContent>
        </Card>
        <div>
          <h2 className="mb-2 text-sm font-medium">Data quality by hour</h2>
          <div className="rounded-lg border bg-background">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Hour (UTC)</TableHead><TableHead>Venue</TableHead><TableHead className="text-right">Accepted</TableHead>
                  <TableHead className="text-right">Flagged</TableHead><TableHead className="text-right">Rejected</TableHead>
                  <TableHead className="text-right">Duplicates removed</TableHead><TableHead className="text-right">Delay p50</TableHead><TableHead className="text-right">Delay p95</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {quality.map((q) => (
                  <TableRow key={`${q.hour}-${q.venue}`}>
                    <TableCell>{new Date(ts(q.hour)).toISOString().slice(0, 13).replace("T", " ")}:00</TableCell>
                    <TableCell>{q.venue}</TableCell>
                    <TableCell className="text-right tabular-nums">{num(q.accepted).toLocaleString("en-US")}</TableCell>
                    <TableCell className="text-right tabular-nums">{num(q.flagged).toLocaleString("en-US")}</TableCell>
                    <TableCell className="text-right tabular-nums">{num(q.rejected).toLocaleString("en-US")}</TableCell>
                    <TableCell className="text-right tabular-nums">{num(q.duplicates_removed).toLocaleString("en-US")}</TableCell>
                    <TableCell className="text-right tabular-nums">{num(q.delay_p50_ms).toLocaleString("en-US")} ms</TableCell>
                    <TableCell className="text-right tabular-nums">{num(q.delay_p95_ms).toLocaleString("en-US")} ms</TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </div>
        </div>
      </main>
    </div>
  );
}
