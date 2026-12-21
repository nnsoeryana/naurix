import { useCallback, useEffect, useState } from "react";
import { describeProgress, describeState, formatBytes, storageApi, type MoveOutcome, type Progress, type RootStatus } from "./api";

const outline = "rounded-lg border border-line px-3 py-1 text-xs text-cloud hover:bg-raised disabled:opacity-40";

/** Where Naurix keeps knowledge files (ADR 0034). The database and the app's own folders never move. */
export function StorageSettings() {
  const [status, setStatus] = useState<RootStatus | null>(null);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");

  const refresh = useCallback(() => storageApi.status().then(setStatus, (e) => setMessage(String(e))), []);
  useEffect(() => void refresh(), [refresh]);

  const run = async (action: (p: (x: Progress) => void) => Promise<MoveOutcome>) => {
    setBusy(true);
    setMessage("");
    try {
      const r = await action(setProgress);
      if (r.kind === "moved") setMessage(`Moved ${r.files} files (${formatBytes(r.bytes)}). The old folder is kept at ${r.oldRoot}; delete it yourself once you are sure.`);
      else if (r.kind === "switched") setMessage("Now using the default folder. The files in the previous folder were left as they are.");
    } catch (e) {
      setMessage(String(e));
    } finally {
      setBusy(false);
      setProgress(null);
      void refresh();
    }
  };

  if (!status) return <p className="text-xs text-danger">{message}</p>;
  const state = describeState(status);
  return (
    <div className="space-y-3 py-2">
      <p className="text-sm text-muted">Knowledge files live in their own folder, outside your projects. Choose another folder, for example on an external drive, and Naurix copies everything there, checks each file and only then switches. Nothing is deleted. Your settings, history and the app&apos;s own files stay where they are.</p>
      <div className="rounded-lg border border-line p-3">
        <div className="text-xs text-faint">{status.isDefault ? "Default folder" : "Custom folder"}</div>
        <div className="font-mono text-xs break-all">{status.path}</div>
        <div className={`mt-1 text-xs ${state.tone === "ok" ? "text-teal" : "text-warning"}`} role="status">{state.text}{status.freeBytes !== null && status.state === "ready" ? ` ${formatBytes(status.freeBytes)} free.` : ""}</div>
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <button className={outline} disabled={busy} onClick={() => void run(storageApi.move)}>Move to another folder…</button>
        {!status.isDefault && <button className={outline} disabled={busy} onClick={() => void run(storageApi.useDefault)}>Use the default folder</button>}
        {progress && <span className="text-xs text-muted" role="status">{describeProgress(progress)}</span>}
      </div>
      {message && <p className="text-xs text-muted" role="status">{message}</p>}
    </div>
  );
}
