import { useEffect, useState } from "react";
import { useStore } from "../../state/store";
import { usageApi, type Group, type Report } from "./api";
import { formatCost, formatTokens, PRESETS, rangeFor, type Preset } from "./model";

const field = "rounded border border-line bg-surface px-2 py-1 text-xs";
const card = "rounded-lg border border-line bg-surface p-3";
const LABEL: Record<Preset, string> = { "24h": "24 hours", "7d": "7 days", "30d": "30 days", "90d": "90 days", custom: "Custom" };

function Bars({ title, groups }: { title: string; groups: Group[] }) {
  const max = Math.max(1, ...groups.map((g) => g.totals.total ?? 0));
  return (
    <section className={card}>
      <h2 className="mb-2 text-xs text-muted">{title}</h2>
      {groups.slice(0, 8).map((g) => (
        <div key={g.key} className="grid grid-cols-[8rem_1fr_4rem] items-center gap-2 py-0.5 text-xs">
          <span className="truncate" title={g.name}>{g.name}</span>
          <span className="h-2 rounded bg-raised"><span className="block h-full rounded bg-purple" style={{ width: `${((g.totals.total ?? 0) / max) * 100}%` }} /></span>
          <span className="text-right tabular-nums">{formatTokens(g.totals.total)}</span>
        </div>
      ))}
      {groups.length === 0 && <p className="text-xs text-faint">Not reported</p>}
    </section>
  );
}

function Series({ buckets }: { buckets: Group[] }) {
  const max = Math.max(1, ...buckets.map((g) => g.totals.total ?? 0));
  return (
    <section className={card}>
      <h2 className="mb-2 text-xs text-muted">Tokens over time (UTC)</h2>
      <div className="flex h-24 items-end gap-0.5">
        {buckets.map((g) => (
          <div key={g.key} className="min-w-0.5 flex-1 bg-teal" style={{ height: `${((g.totals.total ?? 0) / max) * 100}%` }} title={`${g.name}: ${formatTokens(g.totals.total)}`} />
        ))}
      </div>
      {buckets.length > 0 && (
        <div className="mt-1 flex justify-between text-[10px] text-faint">
          <span>{buckets[0].name}</span>
          <span>peak {formatTokens(max)}</span>
          <span>{buckets[buckets.length - 1].name}</span>
        </div>
      )}
    </section>
  );
}

/** Global usage; choosing a project gives the project view (ADR 0033). */
export function UsageView() {
  const workspaces = useStore((s) => s.workspaces);
  const tick = useStore((s) => s.usageTick);
  const openSession = useStore((s) => s.openUsagePanel);
  const [workspaceId, setWorkspace] = useState("");
  const [agentId, setAgent] = useState("");
  const [model, setModel] = useState("");
  const [preset, setPreset] = useState<Preset>("7d");
  const [custom, setCustom] = useState({ from: "", to: "" });
  const [page, setPage] = useState(0);
  const [report, setReport] = useState<Report | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => setPage(0), [workspaceId, agentId, model, preset, custom]);
  useEffect(() => {
    let gone = false;
    usageApi.report({ workspaceId: workspaceId || null, agentId: agentId || null, model: model || null, ...rangeFor(preset, new Date(), custom) }, page).then(
      (r) => !gone && (setReport(r), setError(null)),
      (e) => !gone && setError(String(e)),
    );
    return () => {
      gone = true;
    };
  }, [workspaceId, agentId, model, preset, custom, page, tick]);

  const select = (label: string, value: string, set: (v: string) => void, all: string, options: [string, string][]) => (
    <select aria-label={label} className={field} value={value} onChange={(e) => set(e.target.value)}>
      <option value="">{all}</option>
      {options.map(([v, n]) => <option key={v} value={v}>{n}</option>)}
    </select>
  );
  const t = report?.totals;

  return (
    <div className="absolute inset-0 overflow-auto bg-midnight p-6" data-usage>
      <div className="mx-auto max-w-6xl space-y-3">
        <div className="flex flex-wrap items-center gap-2">
          <h1 className="mr-auto text-lg font-semibold">Usage</h1>
          {select("Project", workspaceId, setWorkspace, "All projects", workspaces.map((w) => [w.id, w.name]))}
          {select("Agent", agentId, setAgent, "All agents", (report?.agents ?? []).map((a) => [a, a]))}
          {select("Model", model, setModel, "All models", (report?.models ?? []).map((m) => [m, m]))}
          <select aria-label="Time range" className={field} value={preset} onChange={(e) => setPreset(e.target.value as Preset)}>
            {PRESETS.map((p) => <option key={p} value={p}>{LABEL[p]}</option>)}
          </select>
          {preset === "custom" && (["from", "to"] as const).map((k) => (
            <input key={k} type="date" aria-label={k === "from" ? "From date" : "To date"} className={field} value={custom[k]} onChange={(e) => setCustom({ ...custom, [k]: e.target.value })} />
          ))}
        </div>
        {error && <p className="text-sm text-danger">{error}</p>}
        {report && t && (
          <>
            <div className="grid grid-cols-2 gap-2 md:grid-cols-5">
              {([["Input", t.input], ["Output", t.output], ["Cache read", t.cacheRead], ["Cache write", t.cacheWrite], ["Total tokens", t.total]] as const).map(([name, v]) => (
                <div key={name} className={card}>
                  <div className="text-xs text-faint">{name}</div>
                  <div className="text-xl font-semibold tabular-nums" title={v?.toLocaleString()}>{formatTokens(v)}</div>
                </div>
              ))}
            </div>
            <p className="text-xs text-muted">
              {report.sessions} session{report.sessions === 1 ? "" : "s"} · Cost: {formatCost(report.cost)}
              {t.partial && " · some counts were not reported"}
            </p>
            {report.rows.length === 0 ? (
              <p className="text-sm text-muted">No usage reported for these filters. Turn on usage tracking for an agent in Settings, AI Agents.</p>
            ) : (
              <>
                <Series buckets={report.series} />
                <div className="grid gap-2 lg:grid-cols-3">
                  <Bars title="By agent" groups={report.byAgent} />
                  <Bars title="By model" groups={report.byModel} />
                  <Bars title="By project" groups={report.byProject} />
                </div>
                <div className="overflow-x-auto rounded-lg border border-line bg-surface">
                  <table className="w-full text-left text-xs">
                    <thead className="text-faint">
                      <tr>{["Time", "Project", "Session", "Agent", "Model", "Input", "Output", "Cache read", "Cache write", "Total"].map((h) => <th key={h} className="px-2 py-1.5 font-medium">{h}</th>)}</tr>
                    </thead>
                    <tbody>
                      {report.rows.map((r, i) => (
                        <tr key={i} className="border-t border-line">
                          <td className="px-2 py-1.5 whitespace-nowrap">{new Date(r.at).toLocaleString()}</td>
                          <td className="px-2">{r.project}</td>
                          <td className="px-2"><button className="underline decoration-dotted" onClick={() => openSession(r.sessionId)}>{r.session}{r.prompt ? ` · prompt ${r.prompt}` : ""}</button></td>
                          <td className="px-2">{r.agentId}</td>
                          <td className="px-2 font-mono">{r.model ?? "Not reported"}</td>
                          {[r.totals.input, r.totals.output, r.totals.cacheRead, r.totals.cacheWrite, r.totals.total].map((v, j) => <td key={j} className="px-2 text-right tabular-nums">{formatTokens(v)}</td>)}
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
                {(page > 0 || report.more) && (
                  <div className="flex justify-between text-xs">
                    <button disabled={page === 0} className="disabled:opacity-40" onClick={() => setPage(page - 1)}>Newer</button>
                    <button disabled={!report.more} className="disabled:opacity-40" onClick={() => setPage(page + 1)}>Older</button>
                  </div>
                )}
              </>
            )}
          </>
        )}
      </div>
    </div>
  );
}
