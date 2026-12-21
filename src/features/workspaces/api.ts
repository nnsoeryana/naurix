import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

export type Workspace = {
  id: string;
  name: string;
  rootPath: string;
  lastOpenedAt: string | null;
  available: boolean;
};

export type SessionRecord = {
  id: string;
  kind: string;
  title: string;
  lifecycle: string;
  startedAt: string | null;
  endedAt: string | null;
};

export const workspaceApi = {
  list: () => invoke<Workspace[]>("workspace_list"),
  create: (path: string) => invoke<Workspace>("workspace_create", { path }),
  rename: (id: string, name: string) => invoke<Workspace>("workspace_rename", { id, name }),
  open: (id: string) => invoke<void>("workspace_open", { id }),
  remove: (id: string) => invoke<void>("workspace_remove", { id }),
  /** Point a workspace at the folder it was moved to (ADR 0034); the id is kept. */
  relink: (id: string, path: string) => invoke<Workspace>("workspace_relink", { id, path }),
  recentSessions: (workspaceId: string) => invoke<SessionRecord[]>("session_recent", { workspaceId }),
  /** Native folder picker; resolves to null if the user cancels. */
  pickFolder: async (title = "Open project folder"): Promise<string | null> => {
    const r = await open({ directory: true, multiple: false, title });
    return typeof r === "string" ? r : null;
  },
};
