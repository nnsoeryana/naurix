import { Channel, invoke } from "@tauri-apps/api/core";

/** State of the knowledge folder (ADR 0034). */
export type RootState = "ready" | "uninitialized" | "unavailable" | "read_only" | "not_naurix" | "migrating";

export type RootStatus = { path: string; state: RootState; isDefault: boolean; rootId: string | null; freeBytes: number | null };
export type Progress = { phase: "copying" | "verifying" | "switching"; done: number; total: number };
export type MoveOutcome =
  | { kind: "cancelled" }
  | { kind: "unchanged" }
  | { kind: "switched" }
  | { kind: "moved"; newRoot: string; oldRoot: string; files: number; bytes: number };

export const storageApi = {
  status: () => invoke<RootStatus>("storage_status"),
  /** Opens the folder dialog in the backend; the page never names a folder. */
  move: (onProgress: (p: Progress) => void) => {
    const ch = new Channel<Progress>();
    ch.onmessage = onProgress;
    return invoke<MoveOutcome>("storage_move", { onProgress: ch });
  },
  useDefault: (onProgress: (p: Progress) => void) => {
    const ch = new Channel<Progress>();
    ch.onmessage = onProgress;
    return invoke<MoveOutcome>("storage_use_default", { onProgress: ch });
  },
};

/** What the state means for the user, and what they can do about it. */
export function describeState(s: RootStatus): { tone: "ok" | "warn"; text: string } {
  switch (s.state) {
    case "ready":
      return { tone: "ok", text: "Ready." };
    case "uninitialized":
      return { tone: "ok", text: "Created the first time knowledge is stored." };
    case "migrating":
      return { tone: "warn", text: "Being moved. Knowledge is unavailable until the move finishes." };
    case "unavailable":
      return { tone: "warn", text: "Not available. If it is on an external drive, connect the drive. Terminals and agents keep working." };
    case "read_only":
      return { tone: "warn", text: "Naurix cannot write here. Check the folder's permissions or choose another folder." };
    case "not_naurix":
      return { tone: "warn", text: "This is not the knowledge folder Naurix expects. Connect the right drive or choose another folder." };
  }
}

export function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let v = n / 1024;
  let i = 0;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  return `${v.toFixed(v >= 10 ? 0 : 1)} ${units[i]}`;
}

export function describeProgress(p: Progress): string {
  if (p.phase === "switching") return "Switching to the new folder…";
  const verb = p.phase === "copying" ? "Copying" : "Verifying";
  return `${verb} ${p.done} of ${p.total} files…`;
}
