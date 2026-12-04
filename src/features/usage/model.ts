import type { Cost, Row } from "./api";

export function formatTokens(n: number | null): string {
  if (n === null) return "Not reported";
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
  return n >= 1000 ? `${(n / 1000).toFixed(1)}k` : String(n);
}

export function formatCost(c: Cost): string {
  if (c.usd === null) return "Not reported";
  return `${c.partial ? "≥ " : ""}$${c.usd.toFixed(2)} (estimated)`;
}

export function formatDuration(secs: number | null): string {
  if (secs === null) return "Not reported";
  const min = Math.floor(secs / 60);
  return min >= 60 ? `${Math.floor(min / 60)} h ${min % 60} min` : min > 0 ? `${min} min` : `${secs} s`;
}

export type Preset = "24h" | "7d" | "30d" | "90d" | "custom";
export const PRESETS: Preset[] = ["24h", "7d", "30d", "90d", "custom"];

const HOURS: Record<Exclude<Preset, "custom">, number> = { "24h": 24, "7d": 168, "30d": 720, "90d": 2160 };

/** Local midnight of a `YYYY-MM-DD` input, `days` later. */
function localDay(value: string, days: number): string | null {
  const [y, m, d] = value.split("-").map(Number);
  return y && m && d ? new Date(y, m - 1, d + days).toISOString() : null;
}

export function rangeFor(preset: Preset, now: Date, custom?: { from: string; to: string }): { since: string | null; until: string | null; hourly: boolean } {
  if (preset !== "custom") return { since: new Date(now.getTime() - HOURS[preset] * 3_600_000).toISOString(), until: null, hourly: preset === "24h" };
  // The end date includes that whole day.
  return { since: localDay(custom?.from ?? "", 0), until: localDay(custom?.to ?? "", 1), hourly: false };
}

/** Rows are newest first and split by model; the latest prompt is all rows sharing the first one's number. */
export function latestPromptTotal(rows: Row[]): number | null {
  const parts = rows.filter((r) => r.prompt === rows[0].prompt).map((r) => r.totals.total).filter((t) => t !== null);
  return parts.length ? parts.reduce((a, b) => a + b, 0) : null;
}
