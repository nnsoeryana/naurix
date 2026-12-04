import { useEffect, useState } from "react";
import { useStore } from "../../state/store";
import { usageApi } from "./api";
import { formatTokens, latestPromptTotal } from "./model";

/** The latest prompt's total for a running session; opens the session panel. */
export function UsageBadge({ session }: { session: number }) {
  const recordId = useStore((s) => s.usageRecords[session]);
  const tick = useStore((s) => s.usageTick);
  const open = useStore((s) => s.openUsagePanel);
  const [latest, setLatest] = useState<number | null>(null);
  useEffect(() => {
    if (!recordId) return;
    let gone = false;
    usageApi.report({ sessionId: recordId }).then((r) => !gone && setLatest(latestPromptTotal(r.rows)), () => {});
    return () => {
      gone = true;
    };
  }, [recordId, tick]);
  if (!recordId || latest === null) return null;
  return (
    <button className="shrink-0 rounded bg-raised px-1 font-mono text-[10px] hover:bg-line" title="Latest prompt, tokens. Open session usage." aria-label={`Latest prompt ${formatTokens(latest)} tokens, open session usage`} onClick={() => open(recordId)}>
      {formatTokens(latest)}
    </button>
  );
}
