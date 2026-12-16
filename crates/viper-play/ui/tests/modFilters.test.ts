import assert from "node:assert/strict";
import test from "node:test";
import {
  countModSources,
  countModStatuses,
  hasInstalledModSettingsUi,
  hasInstalledPendingUpdate,
  hasStoreModSettingsUi,
  isModUpdateAvailable,
  isOfficialViperMod,
  matchesModSource,
  matchesModStatus,
  modFramework,
  modSourceBucket,
  partitionPendingUpdates,
  sortInstalledRows,
  sortStoreMods,
  type FilterableStoreMod,
} from "../src/modFilters.ts";

const SAMPLE_MODS: FilterableStoreMod[] = [
  {
    id: "trainer",
    name: "VIper Trainer",
    version: "0.3.0",
    author: { name: "VIper Team" },
    framework: "viper",
    uiUrl: "https://viper-mods.com/mods/trainer/ui.html",
    downloads: 12000,
    installed: "0.3.0",
    compatible: true,
  },
  {
    id: "waypoint",
    name: "Waypoint Teleport",
    version: "0.2.5",
    author: { name: "Anna" },
    framework: "viper",
    uiUrl: "https://viper-mods.com/mods/waypoint/ui.html",
    downloads: 8000,
    installed: "0.2.0", // update available!
    compatible: true,
  },
  {
    id: "vise-hud",
    name: "Better HUD",
    version: "1.4.0",
    author: { name: "ViseDev" },
    framework: "vise",
    downloads: 5000,
    installed: null,
    compatible: true,
  },
  {
    id: "ext-reshade",
    name: "Vice ReShade",
    version: "2.0.0",
    author: { name: "ShaderCraft" },
    framework: "external",
    downloads: 4200,
    installed: null,
    compatible: true,
  },
  {
    id: "alpha-cars",
    name: "Alpha Cars",
    version: "1.1.0",
    author: { name: "VIper Community" },
    downloads: 3000, // default framework -> "viper" (official)
    installed: "1.0.0", // update available!
    compatible: true,
  },
  {
    id: "vise-weather",
    name: "Dynamic Weather",
    version: "0.9.0",
    author: "WeatherMaker",
    framework: "VISE",
    downloads: 1500,
    installed: "0.9.0",
    compatible: true,
    beta: { version: "0.9.1-beta.1" },
  },
  {
    id: "community-drift",
    name: "Drift Tuning",
    version: "0.4.0",
    author: { name: "Bobinson" },
    framework: "viper",
    downloads: 900,
    installed: null,
    compatible: true,
  },
];

test("source buckets form an exact disjoint partition summing to all", () => {
  assert.equal(modFramework(SAMPLE_MODS[0]), "viper");
  assert.equal(modFramework(SAMPLE_MODS[2]), "vise");
  assert.equal(modFramework(SAMPLE_MODS[3]), "external");
  assert.equal(isOfficialViperMod(SAMPLE_MODS[0]), true);
  assert.equal(isOfficialViperMod(SAMPLE_MODS[4]), true);
  assert.equal(isOfficialViperMod(SAMPLE_MODS[1]), false);

  assert.equal(modSourceBucket(SAMPLE_MODS[0]), "viper");
  assert.equal(modSourceBucket(SAMPLE_MODS[4]), "viper");
  assert.equal(modSourceBucket(SAMPLE_MODS[1]), "community");
  assert.equal(modSourceBucket(SAMPLE_MODS[6]), "community");
  assert.equal(modSourceBucket(SAMPLE_MODS[2]), "vise");
  assert.equal(modSourceBucket(SAMPLE_MODS[5]), "vise");
  assert.equal(modSourceBucket(SAMPLE_MODS[3]), "external");

  const counts = countModSources(SAMPLE_MODS);
  assert.deepEqual(counts, {
    all: 7,
    viper: 2,
    community: 2,
    vise: 2,
    external: 1,
  });
  assert.equal(counts.viper + counts.community + counts.vise + counts.external, counts.all);

  const idsFor = (filter: Parameters<typeof matchesModSource>[1]) =>
    SAMPLE_MODS.filter((m) => matchesModSource(m, filter)).map((m) => m.id);
  assert.deepEqual(idsFor("viper"), ["trainer", "alpha-cars"]);
  assert.deepEqual(idsFor("community"), ["waypoint", "community-drift"]);
  assert.deepEqual(idsFor("vise"), ["vise-hud", "vise-weather"]);
  assert.deepEqual(idsFor("external"), ["ext-reshade"]);
});

test("status filters and favorites combine cleanly with source filters", () => {
  const favs = new Set(["trainer", "waypoint", "vise-hud"]);
  assert.deepEqual(countModStatuses(SAMPLE_MODS, favs), {
    all: 7,
    installed: 4,
    not_installed: 3,
    updates: 2,
    favorites: 3,
  });

  const filterCombo = (
    source: Parameters<typeof matchesModSource>[1],
    status: Parameters<typeof matchesModStatus>[1]
  ) =>
    SAMPLE_MODS.filter((m) => matchesModSource(m, source))
      .filter((m) => matchesModStatus(m, status, favs))
      .map((m) => m.id);

  assert.deepEqual(filterCombo("all", "favorites"), ["trainer", "waypoint", "vise-hud"]);
  assert.deepEqual(filterCombo("all", "installed"), ["trainer", "waypoint", "alpha-cars", "vise-weather"]);
  assert.deepEqual(filterCombo("all", "not_installed"), ["vise-hud", "ext-reshade", "community-drift"]);
  assert.deepEqual(filterCombo("all", "updates"), ["waypoint", "alpha-cars"]);
  assert.deepEqual(filterCombo("community", "installed"), ["waypoint"]);
  assert.deepEqual(filterCombo("community", "not_installed"), ["community-drift"]);
  assert.deepEqual(filterCombo("community", "favorites"), ["waypoint"]);
  assert.deepEqual(filterCombo("viper", "updates"), ["alpha-cars"]);
  assert.deepEqual(filterCombo("vise", "favorites"), ["vise-hud"]);
  assert.deepEqual(filterCombo("external", "not_installed"), ["ext-reshade"]);
});

test("beta updates and pinned rollbacks are detected accurately", () => {
  const weather = SAMPLE_MODS[5]; // installed 0.9.0, stable 0.9.0, beta 0.9.1-beta.1
  assert.equal(isModUpdateAvailable(weather, { betaOptIn: false }), false);
  assert.equal(isModUpdateAvailable(weather, { betaOptIn: true }), true);
  assert.equal(isModUpdateAvailable(weather, { betaOptIn: true, pinned: true }), false);

  const waypoint = SAMPLE_MODS[1];
  assert.equal(isModUpdateAvailable(waypoint, { pinned: false }), true);
  assert.equal(isModUpdateAvailable(waypoint, { pinned: true }), false);
});

test("GUI-ready detection checks both catalog uiUrl and installed customUiHtml", () => {
  assert.equal(hasStoreModSettingsUi(SAMPLE_MODS[0]), true);
  assert.equal(hasStoreModSettingsUi(SAMPLE_MODS[4]), false);
  assert.equal(hasStoreModSettingsUi(SAMPLE_MODS[4], { customUiHtml: "<html></html>" }), true);

  assert.equal(hasInstalledModSettingsUi({ customUiHtml: "<html></html>" }, null), true);
  assert.equal(hasInstalledModSettingsUi({ customUiHtml: null }, SAMPLE_MODS[1]), true);
  assert.equal(hasInstalledModSettingsUi({ customUiHtml: null }, SAMPLE_MODS[4]), false);
  assert.equal(hasInstalledModSettingsUi({ customUiHtml: "   " }, { uiUrl: "  " }), false);
});

test("updates-first sorting and partitioning avoid duplication and restore order after update", () => {
  const favs = new Set(["trainer"]);
  const sorted = sortStoreMods(SAMPLE_MODS, { sortBy: "default", favoriteIds: favs });
  assert.deepEqual(
    sorted.map((m) => m.id),
    ["waypoint", "alpha-cars", "trainer", "vise-hud", "ext-reshade", "vise-weather", "community-drift"]
  );

  // Non-duplicating partition
  const { updates, rest } = partitionPendingUpdates(sorted, (m) => isModUpdateAvailable(m));
  assert.deepEqual(
    updates.map((m) => m.id),
    ["waypoint", "alpha-cars"]
  );
  assert.deepEqual(
    rest.map((m) => m.id),
    ["trainer", "vise-hud", "ext-reshade", "vise-weather", "community-drift"]
  );
  const combinedIds = [...updates, ...rest].map((m) => m.id);
  assert.equal(new Set(combinedIds).size, SAMPLE_MODS.length, "zero duplication across updates and rest");

  // Name sort floats updates alphabetically, then rest alphabetically
  const nameSorted = sortStoreMods(SAMPLE_MODS, { sortBy: "name", favoriteIds: favs });
  assert.deepEqual(
    nameSorted.map((m) => m.id),
    ["alpha-cars", "waypoint", "vise-hud", "community-drift", "vise-weather", "ext-reshade", "trainer"]
  );

  // After waypoint updates, it returns to its normal position
  const afterOne = SAMPLE_MODS.map((m) => (m.id === "waypoint" ? { ...m, installed: m.version } : m));
  const afterSorted = sortStoreMods(afterOne, { sortBy: "default", favoriteIds: favs });
  assert.deepEqual(
    afterSorted.map((m) => m.id),
    ["alpha-cars", "trainer", "waypoint", "vise-hud", "ext-reshade", "vise-weather", "community-drift"]
  );
});

test("sortInstalledRows floats hasUpdate and replacedBy mods without duplication", () => {
  const rows = [
    { id: "a_alpha", m: { hasUpdate: false, replacedBy: null } },
    { id: "b_beta", m: { hasUpdate: true, replacedBy: null } },
    { id: "c_gamma", m: { hasUpdate: false, replacedBy: { id: "new" } } },
    { id: "d_delta", m: { hasUpdate: false, replacedBy: null } },
  ];
  const sorted = sortInstalledRows(rows);
  const { updates, rest } = partitionPendingUpdates(sorted, (r) => hasInstalledPendingUpdate(r.m));
  assert.deepEqual(
    updates.map((r) => r.id),
    ["b_beta", "c_gamma"]
  );
  assert.deepEqual(
    rest.map((r) => r.id),
    ["a_alpha", "d_delta"]
  );
  assert.equal(new Set([...updates, ...rest].map((r) => r.id)).size, rows.length);
});
