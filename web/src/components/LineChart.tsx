import { useMemo, useRef, useState } from "react";

export interface Series {
  name: string;
  color: string; // a CSS var such as var(--series-1)
  points: { t: number; v: number }[];
}

const W = 720;
const H = 240;
const M = { top: 12, right: 92, bottom: 26, left: 64 };

function ticks(min: number, max: number, n = 4): number[] {
  if (max === min) return [min];
  const step = (max - min) / n;
  return Array.from({ length: n + 1 }, (_, i) => min + i * step);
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
            <text x={M.left - 8} y={y(v) + 4} textAnchor="end" fontSize={11} fill="var(--viz-text-2)">{format(v)}</text>
          </g>
        ))}
        {zero && <line x1={M.left} x2={W - M.right} y1={y(0)} y2={y(0)} stroke="var(--viz-text-2)" strokeWidth={1} />}
        {[tMin, (tMin + tMax) / 2, tMax].map((t) => (
          <text key={t} x={x(t)} y={H - 6} textAnchor="middle" fontSize={11} fill="var(--viz-text-2)">{time(t)}</text>
        ))}
        {series.map((s) => {
          const pts = [...s.points].sort((a, b) => a.t - b.t);
          const last = pts[pts.length - 1];
          return (
            <g key={s.name}>
              <path d={pts.map((p, i) => `${i ? "L" : "M"}${x(p.t)},${y(p.v)}`).join(" ")} fill="none" stroke={s.color} strokeWidth={2} strokeLinejoin="round" strokeLinecap="round" />
              {last && (
                <text x={x(last.t) + 6} y={y(last.v) + 4} fontSize={11} fill="var(--viz-text)">{s.name}</text>
              )}
            </g>
          );
        })}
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
