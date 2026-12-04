import { invoke } from "@tauri-apps/api/core";

/** Token usage (ADR 0033). `null` means the agent did not report it, never zero. */
export type Totals = { input: number | null; output: number | null; cacheRead: number | null; cacheWrite: number | null; total: number | null; partial: boolean };
export type Cost = { usd: number | null; partial: boolean };
export type Group = { key: string; name: string; totals: Totals };
export type Row = { at: string; project: string; sessionId: string; session: string; agentId: string; model: string | null; prompt: number | null; totals: Totals };
export type Report = {
  totals: Totals;
  sessions: number;
  cost: Cost;
  byAgent: Group[];
  byModel: Group[];
  byProject: Group[];
  series: Group[];
  rows: Row[];
  more: boolean;
  agents: string[];
  models: string[];
  durationSecs: number | null;
};
export type Filter = Partial<{ workspaceId: string | null; sessionId: string | null; since: string | null; until: string | null; agentId: string | null; model: string | null; hourly: boolean }>;
export type Price = { model: string; input: number; output: number; cacheRead: number; cacheWrite: number };
export type Prices = { asOf: string; list: Price[] };

export const usageApi = {
  report: (filter: Filter, page = 0) => invoke<Report>("usage_report", { filter, page }),
  prices: () => invoke<Prices>("usage_prices"),
  savePrices: (prices: Prices) => invoke<Prices>("usage_prices_save", { prices }),
};
