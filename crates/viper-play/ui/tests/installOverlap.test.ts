import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { formatOverlapModList, type ModOverlapEntry } from "../src/App";

describe("install overlap prompt helpers and wiring", () => {
  test("formatOverlapModList formats 0, 1, 2, and 3+ colliding mods cleanly", () => {
    expect(formatOverlapModList([])).toBe("another installed mod");

    const one: ModOverlapEntry[] = [
      { modId: "mod-a", modName: "Mod A", overlappingFiles: ["scripts/shared.luau"] },
    ];
    expect(formatOverlapModList(one)).toBe("Mod A");

    const two: ModOverlapEntry[] = [
      ...one,
      { modId: "mod-b", modName: "Mod B", overlappingFiles: ["mods/car.glb"] },
    ];
    expect(formatOverlapModList(two)).toBe("Mod A and Mod B");

    const three: ModOverlapEntry[] = [
      ...two,
      { modId: "", modName: "Manual / Unmanaged Mod", overlappingFiles: ["mods/foo.dll"] },
    ];
    expect(formatOverlapModList(three)).toBe("Mod A, Mod B, and Manual / Unmanaged Mod");
  });

  test("App.tsx wires overlap modal actions and precedence IPC messages", () => {
    const src = readFileSync(join(import.meta.dir, "../src/App.tsx"), "utf8");
    expect(src).toContain('send({ type: "store_install_cancel_overlap" })');
    expect(src).toContain('send({ type: "store_install", id: overlap.modId, overlapResolution: choice })');
    expect(src).toContain("Keep Existing Mod");
    expect(src).toContain("Install Non-Conflicting Files Only");
    expect(src).toContain("Use New Mod (Overwrite)");
    expect(src).toContain("overlap.canInstallNonConflicting");
  });
});
