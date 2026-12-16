import { useMemo, useRef, useState } from "react";

export interface Series {
  name: string;
  color: string; // a CSS var such as var(--series-1)
  points: { t: number; v: number }[];
}

const W = 1100;
const H = 300;
const M = { top: 12, right: 92, bottom: 28, left: 72 };

// Round tick steps (1, 2, 2.5, 5 x 10^n) so the axis reads $44,950, not $44,916.
function ticks(min: number, max: number, n = 4): number[] {
  if (max === min) return [min];
  const raw = (max - min) / n;
  const pow = 10 ** Math.floor(Math.log10(raw));
  const step = [1, 2, 2.5, 5, 10].map((m) => m * pow).find((s) => s >= raw) ?? raw;
  const out = [];
  for (let v = Math.ceil(min / step) * step; v <= max + 1e-9; v += step) out.push(v);
  return out;
}

// End labels at least 14 px apart: push colliding labels up and down from their line ends.
function spread(ys: number[], gap = 14): number[] {
  const order = ys.map((y, i) => ({ y, i })).sort((a, b) => a.y - b.y);
  for (let k = 1; k < order.length; k++) {
    if (order[k].y - order[k - 1].y < gap) order[k].y = order[k - 1].y + gap;
  }
  const out = new Array(ys.length);
  order.forEach(({ y, i }) => (out[i] = y));
  return out;
}

/** One y-axis, 2px lines, recessive grid, direct labels at line ends, crosshair tooltip. */
export function LineChart({ series, format, zero = false, label }: { series: Series[]; format: (v: number) => string; zero?: boolean; label: string }) {
  const ref = useRef<SVGSVGElement>(null);
  const [hover, setHover] = useState<number | null>(null);
  const all = series.flatMap((s) => s.points);
  const { x, y, tMin, tMax, yTicks } = useMemo(() => {
    const ts = all.map((p) => p.t);
    const vs = all.map((p) => p.v);
    const tMin = Math.min(...ts), tMax = Math.max(...ts);
    let vMin = Math.min(...vs), vMax = Math.max(...vs);
    if (zero) { vMin = Math.min(vMin, 0); vMax = Math.max(vMax, 0); }
    const pad = (vMax - vMin) * 0.08 || 1;
    vMin -= pad; vMax += pad;
    const x = (t: number) => M.left + ((t - tMin) / Math.max(1, tMax - tMin)) * (W - M.left - M.right);
    const y = (v: number) => M.top + (1 - (v - vMin) / (vMax - vMin)) * (H - M.top - M.bottom);
    return { x, y, tMin, tMax, yTicks: ticks(vMin, vMax) };
  }, [all, zero]);

  if (all.length === 0) return <p className="py-10 text-center text-sm text-muted-foreground">No data yet.</p>;
  const times = [...new Set(all.map((p) => p.t))].sort((a, b) => a - b);
  const time = (t: number) => new Date(t).toLocaleTimeString("en-US", { hour: "2-digit", minute: "2-digit" });

  const onMove = (e: React.MouseEvent) => {
    const r = ref.current!.getBoundingClientRect();
    const px = ((e.clientX - r.left) / r.width) * W;
    const t = tMin + ((px - M.left) / (W - M.left - M.right)) * (tMax - tMin);
    setHover(times.reduce((a, b) => (Math.abs(b - t) < Math.abs(a - t) ? b : a), times[0]));
  };

  return (
    <div className="viz-root relative">
      {series.length > 1 && (
        <div className="mb-2 flex gap-4 text-xs" style={{ color: "var(--viz-text-2)" }}>
          {series.map((s) => (
            <span key={s.name} className="flex items-center gap-1.5">
              <span className="inline-block h-0.5 w-4 rounded" style={{ background: s.color }} />
              {s.name}
            </span>
          ))}
        </div>
      )}
      <svg ref={ref} viewBox={`0 0 ${W} ${H}`} className="w-full" role="img" aria-label={label} onMouseMove={onMove} onMouseLeave={() => setHover(null)}>
        {yTicks.map((v) => (
          <g key={v}>
            <line x1={M.left} x2={W - M.right} y1={y(v)} y2={y(v)} stroke="var(--viz-grid)" strokeWidth={1} />
            <text x={M.left - 8} y={y(v) + 4} textAnchor="end" fontSize={12} fill="var(--viz-text-2)">{format(v)}</text>
          </g>
        ))}
        {zero && <line x1={M.left} x2={W - M.right} y1={y(0)} y2={y(0)} stroke="var(--viz-text-2)" strokeWidth={1} />}
        {[tMin, (tMin + tMax) / 2, tMax].map((t) => (
          <text key={t} x={x(t)} y={H - 6} textAnchor="middle" fontSize={12} fill="var(--viz-text-2)">{time(t)}</text>
        ))}
        {(() => {
          const sorted = series.map((s) => [...s.points].sort((a, b) => a.t - b.t));
          const labelY = spread(sorted.map((pts) => (pts.length ? y(pts[pts.length - 1].v) : 0)));
          return series.map((s, k) => {
            const pts = sorted[k];
            const last = pts[pts.length - 1];
            return (
              <g key={s.name}>
                <path d={pts.map((p, i) => `${i ? "L" : "M"}${x(p.t)},${y(p.v)}`).join(" ")} fill="none" stroke={s.color} strokeWidth={2} strokeLinejoin="round" strokeLinecap="round" />
                {/* One series needs no name label: the chart title says what it is. */}
                {last && series.length > 1 && (
                  <text x={x(last.t) + 6} y={labelY[k] + 4} fontSize={12} fill="var(--viz-text)">{s.name}</text>
                )}
              </g>
            );
          });
        })()}
        {hover !== null && (
          <g>
            <line x1={x(hover)} x2={x(hover)} y1={M.top} y2={H - M.bottom} stroke="var(--viz-text-2)" strokeWidth={1} strokeDasharray="3 3" />
            {series.map((s) => {
              const p = s.points.find((q) => q.t === hover);
              return p ? <circle key={s.name} cx={x(p.t)} cy={y(p.v)} r={4} fill={s.color} stroke="var(--viz-surface)" strokeWidth={2} /> : null;
            })}
          </g>
        )}
      </svg>
      {hover !== null && (
        <div className="pointer-events-none absolute top-8 rounded-md border bg-background px-3 py-2 text-xs shadow-sm" style={{ left: `${Math.min(70, (x(hover) / W) * 100)}%` }}>
          <div className="mb-1 font-medium">{time(hover)}</div>
          {series.map((s) => {
            const p = s.points.find((q) => q.t === hover);
            return p ? (
              <div key={s.name} className="flex items-center gap-2">
                <span className="inline-block h-2 w-2 rounded-full" style={{ background: s.color }} />
                <span className="text-muted-foreground">{s.name}</span>
                <span className="ml-auto tabular-nums">{format(p.v)}</span>
              </div>
            ) : null;
          })}
        </div>
      )}
    </div>
  );
}
