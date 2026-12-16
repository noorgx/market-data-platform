export type Row = Record<string, string | number | null>;

async function get<T>(path: string): Promise<T> {
  const r = await fetch(path);
  if (!r.ok) throw new Error(await r.text());
  return r.json();
}

export const api = {
  latest: () => get<Row[]>("/api/latest"),
  candles: (symbol: string, minutes = 60) => get<Row[]>(`/api/candles?symbol=${symbol}&minutes=${minutes}`),
  spread: () => get<Row[]>("/api/spread"),
  quality: () => get<Row[]>("/api/quality"),
};

// BigQuery returns TIMESTAMP as seconds since epoch (string, with fraction) and numbers as strings.
export const ts = (v: unknown) => {
  const s = String(v);
  return /^\d+(\.\d+)?(E\d+)?$/i.test(s) ? Number(s) * 1000 : Date.parse(s);
};
export const num = (v: unknown) => Number(v);
