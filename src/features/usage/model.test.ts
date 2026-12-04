import { expect, test } from "vitest";
import type { Row } from "./api";
import { formatCost, formatDuration, formatTokens, latestPromptTotal, rangeFor } from "./model";

test("missing is not zero", () => {
  expect(formatTokens(null)).toBe("Not reported");
  expect(formatTokens(0)).toBe("0");
  expect(formatTokens(12400)).toBe("12.4k");
  expect(formatTokens(2_500_000)).toBe("2.5M");
  expect(formatCost({ usd: null, partial: false })).toBe("Not reported");
  expect(formatCost({ usd: 1.234, partial: true })).toBe("≥ $1.23 (estimated)");
  expect(formatDuration(null)).toBe("Not reported");
  expect(formatDuration(3725)).toBe("1 h 2 min");
});

test("preset and custom ranges", () => {
  const now = new Date("2026-12-04T12:00:00Z");
  expect(rangeFor("24h", now)).toEqual({ since: "2026-12-03T12:00:00.000Z", until: null, hourly: true });
  expect(rangeFor("7d", now).since).toBe("2026-11-27T12:00:00.000Z");
  const c = rangeFor("custom", now, { from: "2026-12-01", to: "2026-12-02" });
  expect(c.since).toBe(new Date(2026, 11, 1).toISOString());
  expect(c.until).toBe(new Date(2026, 11, 3).toISOString());
  const reversed = rangeFor("custom", now, { from: "2026-12-05", to: "2026-12-01" });
  expect(reversed.since! > reversed.until!).toBe(true);
  expect(rangeFor("custom", now, { from: "", to: "" })).toEqual({ since: null, until: null, hourly: false });
});

test("the latest prompt's total includes every model it used", () => {
  const row = (prompt: number, total: number) => ({ prompt, totals: { total } }) as Row;
  expect(latestPromptTotal([row(2, 5), row(2, 7), row(1, 100)])).toBe(12);
  expect(latestPromptTotal([])).toBeNull();
});
