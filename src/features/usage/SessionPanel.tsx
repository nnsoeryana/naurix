import { useEffect, useState } from "react";
import { Modal } from "../../components/Modal";
import { useStore } from "../../state/store";
import { usageApi, type Report } from "./api";
import { formatCost, formatDuration, formatTokens } from "./model";

/** One session's usage and prompt history. The same report as the Usage page, filtered to the session. */
export function SessionPanel() {
  const sessionId = useStore((s) => s.usagePanel);
  const close = useStore((s) => s.openUsagePanel);
  const tick = useStore((s) => s.usageTick);
  const [report, setReport] = useState<Report | null>(null);
  const [page, setPage] = useState(0);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setReport(null);
    setPage(0);
  }, [sessionId]);
  useEffect(() => {
    if (!sessionId) return;
    let gone = false;
    usageApi.report({ sessionId }, page).then(
      (r) => !gone && (setReport(r), setError(null)),
      (e) => !gone && setError(String(e)),
    );
    return () => {
      gone = true;
    };
  }, [sessionId, page, tick]);

  if (!sessionId) return null;
  const t = report?.totals;
  const facts: [string, string][] = report && t
    ? [
        ["Agent", report.rows[0]?.agentId ?? "Not reported"],
        ["Model", [...new Set(report.byModel.map((g) => g.name))].join(", ") || "Not reported"],
        ["Duration", formatDuration(report.durationSecs)],
        ["Input", formatTokens(t.input)],
        ["Output", formatTokens(t.output)],
        ["Cache read", formatTokens(t.cacheRead)],
        ["Cache write", formatTokens(t.cacheWrite)],
        ["Total", formatTokens(t.total)],
        ["Cost", formatCost(report.cost)],
      ]
    : [];

  return (
    <Modal title="Session usage" onClose={() => close(null)}>
      {error && <p className="text-sm text-danger">{error}</p>}
      {report && (
        <div className="space-y-3 text-sm">
          <dl className="grid grid-cols-2 gap-y-1">
            {facts.map(([k, v]) => (
              <div key={k} className="contents">
                <dt className="text-muted">{k}</dt>
                <dd className="text-right tabular-nums">{v}</dd>
              </div>
            ))}
          </dl>
          {t?.partial && <p className="text-xs text-warning">Some counts were not reported, so totals are lower bounds.</p>}
          <h3 className="text-xs font-semibold text-muted">History</h3>
          <ul className="max-h-60 overflow-auto">
            {report.rows.map((r, i) => (
              <li key={i} className="flex justify-between gap-3 border-t border-line py-1 text-xs">
                <span>{r.prompt ? `Prompt ${r.prompt}` : "Prompt not reported"} · {r.model ?? "model not reported"} · {new Date(r.at).toLocaleString()}</span>
                <span className="tabular-nums">{formatTokens(r.totals.total)}</span>
              </li>
            ))}
            {report.rows.length === 0 && <li className="text-xs text-faint">Not reported</li>}
          </ul>
          {(page > 0 || report.more) && (
            <div className="flex justify-between text-xs">
              <button disabled={page === 0} className="disabled:opacity-40" onClick={() => setPage(page - 1)}>Newer</button>
              <button disabled={!report.more} className="disabled:opacity-40" onClick={() => setPage(page + 1)}>Older</button>
            </div>
          )}
        </div>
      )}
      <div className="mt-3 text-right">
        <button autoFocus className="rounded border border-line px-3 py-1 text-xs hover:bg-raised" onClick={() => close(null)}>Close</button>
      </div>
    </Modal>
  );
}
