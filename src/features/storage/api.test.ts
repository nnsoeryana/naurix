import { expect, test } from "vitest";
import { describeProgress, describeState, formatBytes, type RootStatus } from "./api";

const status = (state: RootStatus["state"]): RootStatus => ({ path: "/x", state, isDefault: false, rootId: null, freeBytes: null });

test("only a usable folder reads as fine; every other state says what to do", () => {
  expect(describeState(status("ready")).tone).toBe("ok");
  expect(describeState(status("uninitialized")).tone).toBe("ok");
  for (const s of ["unavailable", "read_only", "not_naurix", "migrating"] as const) expect(describeState(status(s)).tone).toBe("warn");
  expect(describeState(status("unavailable")).text).toContain("connect the drive");
});

test("sizes and progress read naturally", () => {
  expect(formatBytes(512)).toBe("512 B");
  expect(formatBytes(1536)).toBe("1.5 KB");
  expect(formatBytes(250 * 1024 ** 3)).toBe("250 GB");
  expect(describeProgress({ phase: "copying", done: 3, total: 10 })).toBe("Copying 3 of 10 files…");
  expect(describeProgress({ phase: "switching", done: 0, total: 1 })).toBe("Switching to the new folder…");
});
